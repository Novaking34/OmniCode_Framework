// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Scaffold Rung 2D Contract Parser Bridge | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [REQ] M.0 INDEX ||
// || | - [M.1..M.3] [MIN/REQ] Identity & Lifecycle : Project, file, @id, @group, @layer, bounded @archetype & dates.   | || [M.0] ITEM_1    ||
// || | - [M.4..M.6] [MIN/REQ] Role, Chassis & Seams: System, role, maturity, omnicheck::common::contracts baton.       | || [M.0] ITEM_2    ||
// || | - [M.7]      [MIN/REQ] Triadic V2 Seal      : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96.      | || [M.0] ITEM_3    ||
// || | - [M.8]      [STD]     Tri-Audience Purpose : Everyday Builders + Intermediate Devs + Senior/CPI-SI Agents.     | || [M.0] ITEM_4    ||
// || | - [M.9]      [STD]     @metadata_contract   : Block 1 handoff lock (`METADATA --> OPENING`) & schema tier.      | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | ---[ M.1.1: Project, File, Identity & Lifecycle Coordinates ([MIN/REQ]) ]-------------------------------------- | || [M.1.1] ID_LIFE ||
// || | - - [ Group M.1.1.a: Header Lineage & Bounded Rust Identity Ontology ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.1.1.a   ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          validator/omniscaffold/src/common/contracts.rs                                                   | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omniscaffold.common.contracts                                          | || [M.2] ID        ||
// || | @group         track7.validator.omniscaffold                                                                    | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung 2D - Pipe-Contract & Metadata-Field Extraction Bridge (Batons omnicheck::common)    | || [M.2] LAYER     ||
// || | @archetype     rust_lib | operational | std_only | zero_deps | zero_unsafe | tier_1_working                     | || [M.2] KIND      ||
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
// || | @system        OmniCode Clean-Room Track 7 Template Stamper (`omniscaffold`)                                    | || [M.4] SYSTEM    ||
// || | @role          Parse `@*_contract` & `:*-contract:` Pipe-KV Lines Batoning `omnicheck::common::contracts`       | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-2D Contract Parser Leaf)                     | || [M.4] MATURITY  ||
// || | @chassis       zero-external-deps | Rust 2024 std-only | zero_unsafe | repr_c | omnicheck baton                 | || [M.5] PROFILE   ||
// || | @scale         O(L) linear scan extracting pipe-delimited contract maps & block-tag markers cleanly             | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=1 (kv) | IDEAL=5 (block contracts) | MAX=0x08 leaf baton                    | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         in: omnicheck::common::contracts, error | parent: common/mod.rs | out: blocks, stamp             | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Delegates pipe `k=v|k2=v2` parsing directly to `omnicheck::common::contracts`.                | || [M.6] INVAR 2   ||
// || |                3. Read-only inspection: never mutates `@scripture_seal` or existing third-key lines.            | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Deuteronomy 32:3                                                                               : || [Z:-1] KJV (0)  ||
// ||   :   "Because I will publish the name of the LORD: ascribe ye greatness unto our God." [C23.172[+-0-0]]          : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web 2 Chronicles 34:20                                                                             : || [Z:-1] WEB (+1) ||
// ||   :   "The king commanded Hilkiah... and Shaphan the scribe, and Asaiah the king's servant..." [C49.46[-0+-0]]    : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C23.172[+-0-0]] (Deuteronomy 32:3) | [C49.46[-0+-0]] (2 Chronicles 34:20) dual-witness coords : || [Z:-1] ANCHOR   ||
// ||   : @principle     Parsing contract tags identically to `omnicheck` keeps stamped templates self-consistent       : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:c2a67e3840b8d5d06238e122:e8cc73d3077bd290d6f779039be3bf00e888d9af6204aef9      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Reads `@metadata_contract`, `@intake_posture`, and `@closing_contract` tags cleanly  : || [M.8] HUMAN     ||
// ||   :     so `omniscaffold` knows each template's declared class and width rules automatically.                     : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Bridges `omnicheck::common::contracts::parse_pipe_kv_map` and extracts block   : || [M.8] INTERMED  ||
// ||   :     contract summaries for `blocks` and `stamp`.                                                              : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Rung-2D (`0x08`) parser bridge unifying contract-tag semantics across : || [M.8] ENGINE    ||
// ||   :     `omnicheck` and `omniscaffold` with zero duplicated lexers.                                               : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, bounded Rust ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.      : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Pipe-KV Contract Parser Baton     | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Doc | O.2 Imports | O.3 Pins | O.4 Summary PODs | O.5 Model | O.6 Gate          || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Common-Contracts Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]----------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Rung-2D pipe-KV contract & tag parser batoning `omnicheck::common::contracts`.    | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc       : Closed `/*! ... */` docs tying contract parsing to `omnicheck`.     | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Downward Imports     : `std::collections::BTreeMap` + `omnicheck::common::contracts`.      | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Contract Pins        : Rev 5, leaf baton `0x08`, `COMMON_CONTRACTS_SEALED`.                | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Summary & Proof POD  : `TemplateContractTags` & 16B `ContractsProofSheet`.                 | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Documentation | Z=0 THRESHOLD ]-----------------------------------------------------------------+ || [O.1] MOD_DOC   ||
// || | DOC: WHAT - Documents `@*_contract` and `:*-contract:` pipe-KV parsing via `omnicheck::common::contracts`.      | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero duplicated contract parsers; validator and stamper agree on every `k=v|k2=v2` token.           | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed Option A `/*! ... */` block keeping `cargo doc` clean.                                       | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Option A Common-Contracts Documentation ([MIN/REQ]) ]--------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Inner Common-Contracts Documentation ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/*!
 * Rung 2D pipe-KV contract parser bridge (`0x08`), batoning `omnicheck::common::contracts`
 * directly to extract `@metadata_contract`, `@intake_posture`, `@body_contract`, `@audit_contract`,
 * and `@closing_contract` maps cleanly.
 *
 * # Diagnostic & DAR Codes
 * Read-only contract inspection with zero mutations of `@scripture_seal` lines.
 */                                                                                                                  // | || [O.1] MOD_DOC7  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Strict Downward Import Firewall | Z=0 FIREWALL ]-------------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Imports `BTreeMap`, `omnicheck::common::contracts::parse_pipe_kv_pairs`, and `super::vault` seal.   | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Preserves Rung-2 downward order (`{paths,text} -> vault -> contracts -> mod.rs`).                   | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports inside O.2.1.                                                                | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: `omnicheck::common::contracts` & Lower Imports ([MIN/REQ]) ]--------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Downward Contract Parser Bindings ] - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
use std::collections::BTreeMap;                                                                                      // | || [O.2] USE_MAP   ||
pub use omnicheck::common::contracts::parse_pipe_kv_pairs;                                                           // | || [O.2] USE_OC    ||
use super::vault::COMMON_VAULT_SEALED;                                                                               // | || [O.2] USE_VLT   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Contracts-Bridge Revision & Baton Pins | Z=0 PINS ]------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, leaf baton `0x08`, and O(1) `COMMON_CONTRACTS_SEALED`.                                 | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Completes `COMMON_FULL_LEAF_MASK == 0x0F` inside `common/mod.rs` cleanly.                           | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Checked statically in Block 4 `A.1` const assertions.                                               | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Interface Revision & Leaf Baton Pins ([MIN/REQ]) ]------------------------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Immutable Rung-2D Constants ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/** Common-contracts interface ABI revision pin (`Rev 5`). */                                                        // | || [O.3] DOC_REV   ||
pub const COMMON_CONTRACTS_INTERFACE_REV: u32 = 5;                                                                 // ==| || [PIN] REV=5     ||
/** Leaf baton bit assigned to `common::contracts` (`0x08`). */                                                      // | || [O.3] DOC_BTN   ||
pub const COMMON_CONTRACTS_BATON: u32 = 0x08;                                                                        // | || [PIN] BTN=08    ||
/** Compile-time O(1) sealed flag for `common::contracts` (`1`). */                                                  // | || [O.3] DOC_SL    ||
pub const COMMON_CONTRACTS_SEALED: u32 = if COMMON_VAULT_SEALED == 1 { 1 } else { 0 };                               // | || [PIN] SEALED    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: TemplateContractTags & 16B ProofSheet POD | Z=0 ONTOLOGY ]---------------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `TemplateContractTags` parsed contract inventory & 16-byte `ContractsProofSheet` POD.       | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Gives `stamp` and `cli inspect` instant access to declared class/archetype/tier tags.               | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Ordered `BTreeMap` summary + `#[repr(C)]` 16B Proof Sheet pinned in Block 4 `A.1`.                  | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: `TemplateContractTags` & `ContractsProofSheet` ([STD]) ]------------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: Contract Tag Summary & Proof Sheet Layouts ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
/** Parsed summary of pipe-KV contract tags discovered across a template buffer. */                                  // | || [O.4] DOC_TCT   ||
#[derive(Clone, Debug, Default, Eq, PartialEq)]                                                                      // | || [O.4] TCT_DRV   ||
pub struct TemplateContractTags {                                                                                    // | || [O.4] TCT_DEF   ||
    /** Count of recognized `@*_contract` / `:*-contract:` / `@intake_posture` tag lines. */                         // | || [O.4] TCT_F1    ||
    pub contract_line_count: usize,                                                                                  // | || [O.4] TCT_CNT   ||
    /** Merged key-value attributes parsed via `omnicheck::common::contracts::parse_pipe_kv_map`. */                 // | || [O.4] TCT_F2    ||
    pub attributes: BTreeMap<String, String>,                                                                        // | || [O.4] TCT_MAP   ||
}                                                                                                                    // | || [O.4] TCT_END   ||
/** Fixed 16-byte `#[repr(C)]` Proof Sheet certifying `common::contracts` Block 4 checks. */                         // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Copy, Clone, Debug, Eq, PartialEq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct ContractsProofSheet {                                                                                     // | || [O.4] PS_DEF    ||
    /** Earned leaf baton (`0x0008` or `0`). */                                                                      // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /** Four-bit criteria mask (`0x000F`). */                                                                        // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /** Escalation code (`0` clean). */                                                                              // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /** Section 1 verdict. */                                                                                        // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /** Section 2 verdict. */                                                                                        // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /** Section 3 verdict. */                                                                                        // | || [O.4] PS_F6     ||
    pub sec3_triad: i8,                                                                                              // | || [POD] PS_S3     ||
    /** Section 4 verdict. */                                                                                        // | || [O.4] PS_F7     ||
    pub sec4_emerge: i8,                                                                                             // | || [POD] PS_S4     ||
    /** Structural validity. */                                                                                      // | || [O.4] PS_F8     ||
    pub validity: i8,                                                                                                // | || [POD] PS_VAL    ||
    /** Live soundness. */                                                                                           // | || [O.4] PS_F9     ||
    pub soundness: i8,                                                                                               // | || [POD] PS_SND    ||
    /** Monotone meet T4 verdict. */                                                                                 // | || [O.4] PS_F10    ||
    pub t4_verdict: i8,                                                                                              // | || [POD] PS_T4     ||
    /** Explicit zero alignment tail (`0`). */                                                                       // | || [O.4] PS_F11    ||
    pub reserved: u8,                                                                                                // | || [POD] PS_PAD    ||
}                                                                                                                    // | || [O.4] PS_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Reads each template's contract badges using `omnicheck`'s exact parser.                : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Re-exports `parse_pipe_kv_map` and builds `TemplateContractTags` summaries.      : || [O.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-2D (`0x08`) parser bridge completing `COMMON_FULL_LEAF_MASK=0x0F`. : || [O.5] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Pipe-KV Contract Extractor                | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] KV Extract | [B.2] Class Helper | [B.3] Status Gate | [B.4] WHY & Contract    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAV MAP ]------------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] Contract Parser  : `extract_template_contracts` batoning `parse_pipe_kv_map`.      | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Class Lookup     : `extract_schema_tier` & `extract_contract_class` helpers.       | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Status Gate      : `eval_contracts_verdict` certifying Rung-2D readiness cleanly.  | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate : Zero-I/O Rung-2D leaf batoning `omnicheck::common::contracts`.  | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Pipe-Separated Contract Line Extractor | Z=0 EXTRACTOR ]--------------------------------------+ || [B.1] EXTRACT   ||
// || | DOC: WHAT - Scans rendered buffers for `@*_contract` / `:*-contract:` lines and parses `k=v|k2=v2` pairs.       | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Batons `omnicheck::common::contracts::parse_pipe_kv_map` so contract parsing never diverges.        | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Strips outer rail comments, extracts pipe payload, and merges key/value pairs into `BTreeMap`.      | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: `extract_template_contracts` ([MIN/REQ]) ]--------------------------------------------------------- | || [B.1.1] PARSE   ||
// || | - - [ Group B.1.1.a: `strip_rail_suffix` & `extract_template_contracts` ] - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
const CONTRACT_MARKERS: [&str; 10] = [                                                                               // | || [B.1] MRK_0     ||
    "@metadata_contract", "@intake_posture", "@body_contract",                                                       // | || [B.1] MRK_1A    ||
    "@audit_contract", "@closing_contract",                                                                          // | || [B.1] MRK_1     ||
    ":meta-contract:", ":intake-posture:", ":body-contract:",                                                        // | || [B.1] MRK_2A    ||
    ":audit-contract:", ":closing-contract:",                                                                        // | || [B.1] MRK_2     ||
];                                                                                                                   // | || [B.1] MRK_E     ||
fn strip_contract_payload(line: &str) -> Option<&str> {                                                              // | || [B.1] FN_SCP    ||
    for marker in CONTRACT_MARKERS {                                                                                 // | || [B.1] SCP_LP    ||
        if let Some(pos) = line.find(marker) {                                                                       // | || [B.1] SCP_FND   ||
            let mut rest = &line[pos + marker.len()..];                                                              // | || [B.1] SCP_R0    ||
            if let Some(stripped) = rest.strip_prefix('+') { rest = stripped; }                                      // | || [B.1] SCP_PLS   ||
            for end_tok in [": ||", "| ||", "-->"] {                                                                 // | || [B.1] SCP_EL    ||
                if let Some(epos) = rest.find(end_tok) { rest = &rest[..epos]; }                                     // | || [B.1] SCP_ET    ||
            }                                                                                                        // | || [B.1] SCP_ELE   ||
            return Some(rest.trim());                                                                                // | || [B.1] SCP_HIT   ||
        }                                                                                                            // | || [B.1] SCP_FNDE  ||
    }                                                                                                                // | || [B.1] SCP_LPE   ||
    None                                                                                                           // ==| || [B.1] SCP_RET   ||
}                                                                                                                    // | || [B.1] FN_SCPE   ||
/**
 * Parses pipe-delimited `key=value` pairs into a sorted [`BTreeMap`] via `parse_pipe_kv_pairs`.
 *
 * # Arguments
 * - `raw`: Pipe-delimited contract payload (e.g. `"class=rust_body.lib | zero_deps=true"`).
 *
 * # Returns
 * Sorted [`BTreeMap<String, String>`] collected from `omnicheck` `parse_pipe_kv_pairs`.
 *
 * # Panics & Invariants
 * Never panics; zero disk I/O.
 *
 * # Diagnostic & DAR Codes
 * Batons `omnicheck::common::contracts::parse_pipe_kv_pairs` 1:1.
 */                                                                                                                  // | || [B.1] DOC_PKM   ||
#[must_use]                                                                                                          // | || [B.1] MU_PKM    ||
pub fn parse_pipe_kv_map(raw: &str) -> BTreeMap<String, String> {                                                    // | || [B.1] FN_PKM    ||
    parse_pipe_kv_pairs(raw).into_iter().collect()                                                                 // ==| || [B.1] PKM_RET   ||
}                                                                                                                    // | || [B.1] FN_PKME   ||
/**
 * Extracts pipe-delimited contract attributes across `text` via `parse_pipe_kv_pairs`.
 *
 * # Arguments
 * - `text`: Rendered template or source buffer to inspect read-only.
 *
 * # Returns
 * [`TemplateContractTags`] with count of matched contract lines and merged sorted `BTreeMap`.
 *
 * # Panics & Invariants
 * Never panics; zero disk I/O; reuses `omnicheck::common::contracts::parse_pipe_kv_pairs`.
 *
 * # Diagnostic & DAR Codes
 * Used by `stamp` & 4-tier tests to confirm living templates carry valid contract metadata.
 */                                                                                                                  // | || [B.1] DOC_ETC   ||
#[must_use]                                                                                                          // | || [B.1] MU_ETC    ||
pub fn extract_template_contracts(text: &str) -> TemplateContractTags {                                              // | || [B.1] FN_ETC    ||
    let mut out = TemplateContractTags::default();                                                                   // | || [B.1] ETC_0     ||
    for line in text.lines() {                                                                                       // | || [B.1] ETC_LP    ||
        if let Some(payload) = strip_contract_payload(line) {                                                        // | || [B.1] ETC_HIT   ||
            out.contract_line_count += 1;                                                                            // | || [B.1] ETC_INC   ||
            for (k, v) in parse_pipe_kv_pairs(payload) {                                                             // | || [B.1] ETC_KV    ||
                out.attributes.insert(k, v);                                                                         // | || [B.1] ETC_INS   ||
            }                                                                                                        // | || [B.1] ETC_KVE   ||
        }                                                                                                            // | || [B.1] ETC_HITE  ||
    }                                                                                                                // | || [B.1] ETC_LPE   ||
    out                                                                                                            // ==| || [B.1] ETC_RET   ||
}                                                                                                                    // | || [B.1] FN_ETCE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Contract Class & Schema-Tier Accessors | Z=0 HELPERS ]--------------------------------------+ || [B.2] HELPERS   ||
// || | DOC: WHAT - Exposes `contract_class` and `schema_tier` lookups directly on `TemplateContractTags`.              | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Lets callers inspect template class or tier without repeating map key strings.                      | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Thin `Option<&str>` getters on `impl TemplateContractTags`.                                         | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: `impl TemplateContractTags` ([MIN/REQ]) ]---------------------------------------------------------- | || [B.2.1] IMPL_CT ||
// || | - - [ Group B.2.1.a: `class` & `schema_tier` Getters ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
impl TemplateContractTags {                                                                                          // | || [B.2] IMPL_0    ||
    /**
     * Returns the extracted `class` or `archetype` contract attribute if present.
     *
     * # Returns
     * `Option<&str>` preferring `"class"`, falling back to `"archetype"`.
     *
     * # Panics & Invariants
     * Never panics.
     *
     * # Diagnostic & DAR Codes
     * Surfaces missing contract tags cleanly during verification.
     */                                                                                                              // | || [B.2] DOC_CLS   ||
    #[must_use]                                                                                                      // | || [B.2] MU_CLS    ||
    pub fn class_or_archetype(&self) -> Option<&str> {                                                               // | || [B.2] FN_CLS    ||
        self.attributes.get("class")                                                                                 // | || [B.2] CLS_RET0  ||
            .or_else(|| self.attributes.get("archetype")).map(String::as_str)                                      // ==| || [B.2] CLS_RET   ||
    }                                                                                                                // | || [B.2] FN_CLSE   ||
    /**
     * Returns the extracted `schema_tier` attribute if present.
     *
     * # Returns
     * `Option<&str>` value for `"schema_tier"` (e.g. `"template_schema"` or `"standard"`).
     *
     * # Panics & Invariants
     * Never panics.
     *
     * # Diagnostic & DAR Codes
     * Feeds 3-tier schema telemetry checks.
     */                                                                                                              // | || [B.2] DOC_ST    ||
    #[must_use]                                                                                                      // | || [B.2] MU_ST     ||
    pub fn schema_tier(&self) -> Option<&str> {                                                                      // | || [B.2] FN_ST     ||
        self.attributes.get("schema_tier").map(String::as_str)                                                     // ==| || [B.2] ST_RET    ||
    }                                                                                                                // | || [B.2] FN_STE    ||
}                                                                                                                    // | || [B.2] IMPL_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Contracts-Leaf Readiness Gate | Z=0 GATE ]-----------------------------------------------+ || [B.3] GATE      ||
// || | DOC: WHAT - Evaluates Rung-2D readiness from revision pin, lower seal & self-audit flag.                        | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Grounds Block 4 `contracts_proof_sheet` and Block 5 closing port on one `const fn`.                 | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Zero-heap `const fn eval_contracts_verdict` returning `+1`, `-1`, or `-2`.                          | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: `eval_contracts_verdict` ([MIN/REQ]) ]------------------------------------------------------------- | || [B.3.1] EVAL    ||
// || | - - [ Group B.3.1.a: `eval_contracts_verdict` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
/**
 * Evaluates Rung-2D contracts readiness as a quad-state T4 weight (`+1`, `-1`, `-2`).
 *
 * # Arguments
 * - `rev`: Observed `common::contracts` revision (`5`).
 * - `ready`: `true` when Rung-2D self-audit passed.
 *
 * # Returns
 * `-2` on revision/seal halt, `-1` when `!ready`, or `+1` when ready.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SCAF-0901 | Tryte5 243/0xF3 Halt]`: Returned as `-2`.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub const fn eval_contracts_verdict(rev: u32, ready: bool) -> i8 {                                                   // | || [B.3] FN_EV     ||
    if COMMON_CONTRACTS_SEALED != 1 || rev != COMMON_CONTRACTS_INTERFACE_REV { -2 }                                  // | || [B.3] EV_HL     ||
    else if !ready { -1 } else { 1 }                                                                               // ==| || [B.3] EV_OK     ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] CONTRACT  ||
// ||   : For Everyday Builders: Reads contract stamps inside templates so every generated file stays self-describing.  : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Reuses `omnicheck::common::contracts::parse_pipe_kv_map` cleanly in Rung 2D.     : || [B.4] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-I/O Rung-2D leaf interlocked on `COMMON_VAULT_SEALED == 1`.        : || [B.4] ENGINE    ||
// ||   : @body_contract class=rust_body.lib | subsystems=3 | zero_deps=true | zero_unsafe=true | no_leak=true          : || [B.4] CONTR_1   ||
// ||   : @body_contract+ audience=tri | schema_tier=standard | subsections=3 | groups=3                                : || [B.4] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Rung-2D Contracts QA     | [Z:+1] AUDIT  || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Calipers | [A.2] Self-Audit | [A.3] Triad | [A.4] Tests | [A.5] Proof | [A.6]    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX (class=rust_audit.lib | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 ATRIUM ]-------------------+ || [MIN/REQ] A.0   ||
// || | - [A.1..A.3] [VERIFY]/[VALIDATE]/[ASSERT] : Calipers (`Rev 5`, `0x08`, 16B POD), self-audit & triad gate.       | || [A.0] STEP_1    ||
// || | - [A.4..A.6] [EMERGE]/[PROOF]/[WHY]       : Inline tests, 1x `contracts_proof_sheet` (`0x08`) & contract.       | || [A.0] STEP_2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers) | Z=0 VERIFY ]--------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks Rev 5, `COMMON_CONTRACTS_BATON == 0x08`, `CONTRACT_MARKERS.len() == 10` & 16B POD.            | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents contract-marker table or POD layout drift before runtime.                                  | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Static `const _: () = assert!(...)` assertions verified before runtime.                             | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Pins & POD Size Assertions ([MIN/REQ]) ]---------------------------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Const Calipers & `contracts_static_proof` ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(COMMON_CONTRACTS_INTERFACE_REV == 5 && COMMON_CONTRACTS_SEALED == 1);                          // | || [A.1] CAL_REV   ||
const _: () = assert!(COMMON_CONTRACTS_BATON == 0x08 && CONTRACT_MARKERS.len() == 10);                               // | || [A.1] CAL_MRK   ||
const _: () = assert!(std::mem::size_of::<ContractsProofSheet>() == 16);                                             // | || [A.1] CAL_PS    ||
/** Certifies Rung-2D compile-time contracts invariants cleanly. */                                                  // | || [A.1] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.1] MU_SP     ||
pub const fn contracts_static_proof() -> bool {                                                                      // | || [A.1] FN_SP     ||
    COMMON_CONTRACTS_INTERFACE_REV == 5 && COMMON_CONTRACTS_SEALED == 1                                              // | || [A.1] SP_RET0   ||
        && CONTRACT_MARKERS.len() == 10                                                                            // ==| || [A.1] SP_RET    ||
}                                                                                                                    // | || [A.1] FN_SPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Runtime Self-Audit) | Z=0 VALIDATE ]--------------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies pipe-KV extraction over closed-wall & open-border contract lines via `omnicheck`.          | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves `extract_template_contracts` reads real Option A contract lines accurately.                  | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - `contracts_self_audit` runs synthetic closed and open contract strings in memory.                   | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Runtime Contracts Self-Audit ([MIN/REQ]) ]--------------------------------------------------------- | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: `contracts_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/** Runs zero-I/O self-audit over synthetic closed and open contract lines. */                                       // | || [A.2] DOC_SA    ||
#[must_use]                                                                                                          // | || [A.2] MU_SA     ||
pub fn contracts_self_audit() -> bool {                                                                              // | || [A.2] FN_SA     ||
    let sample = concat!(                                                                                            // | || [A.2] SA_SMP0   ||
        "// || : @body_contract class=rust_body.lib ",                                                               // | || [A.2] SA_SMP1A  ||
        "| schema_tier=standard : || [B.4] C ||\n",                                                                  // | || [A.2] SA_SMP1B  ||
    );                                                                                                               // | || [A.2] SA_SMP    ||
    let parsed = extract_template_contracts(sample);                                                                 // | || [A.2] SA_PRS    ||
    contracts_static_proof() && parsed.contract_line_count == 1                                                      // | || [A.2] SA_1      ||
        && parsed.class_or_archetype() == Some("rust_body.lib")                                                      // | || [A.2] SA_2      ||
        && parsed.schema_tier() == Some("standard")                                                                // ==| || [A.2] SA_3      ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Triad Gate | Z=0 TRIAD ]------------------------------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Grades Rung-2D readiness via `eval_contracts_verdict`.                                              | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Feeds Block 4 `A.5` `contracts_proof_sheet` cleanly.                                                | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - `const fn contracts_triad_gate`.                                                                    | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: `contracts_triad_gate` ([MIN/REQ]) ]--------------------------------------------------------------- | || [A.3.1] GATE    ||
// || | - - [ Group A.3.1.a: `contracts_triad_gate` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
/** Grades Rung-2D contracts readiness as `+1`, `-1`, or `-2`. */                                                    // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub const fn contracts_triad_gate(audit_ok: bool) -> i8 {                                                            // | || [A.3] FN_TG     ||
    eval_contracts_verdict(COMMON_CONTRACTS_INTERFACE_REV, audit_ok)                                               // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Rung-2D Contracts Leaf Signal Semantics             | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_0x08@R20 | A.2=contracts_self_audit@R10 | A.3=contracts_triad@R15 | A.4=contracts_tests@R5   | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Always Pass/Never Fail/Assertions/Emergence Suite | Z=0 UNIT ]--------------------+ || [A.4] UNIT      ||
// || | DOC: WHAT - Exercises pipe-KV extraction and Proof Sheet synthesis under `#[cfg(test)]`.                        | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Catches any regression inside `common::contracts` locally during `cargo test --lib`.                | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Targeted unit check inside `mod tests`.                                                             | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Inline Verification Suite ([STD]) ]---------------------------------------------------------------- | || [A.4.1] TESTS   ||
// || | - - [ Group A.4.1.a: `common::contracts::tests` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_T     ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] ALLOW_IT  ||
mod tests {                                                                                                          // | || [A.4] MOD_T     ||
    use super::*;                                                                                                    // | || [A.4] USE_S     ||
    #[test]                                                                                                          // | || [A.4] T1_AT     ||
    fn sec1_to_sec4_contracts_extract_and_proof_sheet() {                                                            // | || [A.4] T1_FN     ||
        let sheet = contracts_proof_sheet();                                                                         // | || [A.4] T1_SH     ||
        assert_eq!(sheet.earned_baton, COMMON_CONTRACTS_BATON);                                                      // | || [A.4] T1_A1     ||
        assert_eq!(sheet.t4_verdict, 1);                                                                             // | || [A.4] T1_A2     ||
    }                                                                                                                // | || [A.4] T1_END    ||
}                                                                                                                    // | || [A.4] MOD_TE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 16B Proof Sheet Synthesizer | Z=0 PROOF ]-------------------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16-byte `ContractsProofSheet` certifying Rung-2D (`0x08`) in 1x pass.                   | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Consumed directly by `common/mod.rs` to earn bit `0x08` in `0x0F`.                                  | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates static proof, self-audit & triad gate once into C-ABI `16B` POD.                          | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: `contracts_proof_sheet` ([MIN/REQ]) ]-------------------------------------------------------------- | || [A.5.1] SYNTH   ||
// || | - - [ Group A.5.1.a: `contracts_proof_sheet` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
/** Synthesizes [`ContractsProofSheet`] certifying Rung-2D (`earned_baton == 0x08` when clean). */                   // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn contracts_proof_sheet() -> ContractsProofSheet {                                                              // | || [A.5] FN_PS     ||
    let s1 = if contracts_static_proof() { 1 } else { -2 };                                                          // | || [A.5] PS_S1     ||
    let sa = contracts_self_audit();                                                                                 // | || [A.5] PS_SA     ||
    let s2 = if sa { 1 } else { -2 };                                                                                // | || [A.5] PS_S2     ||
    let s3 = contracts_triad_gate(sa);                                                                               // | || [A.5] PS_S3     ||
    let s4 = s3;                                                                                                     // | || [A.5] PS_S4     ||
    let t4 = s1.min(s2).min(s3).min(s4);                                                                             // | || [A.5] PS_T4     ||
    let ok = s1 > 0 && t4 > 0;                                                                                       // | || [A.5] PS_OK     ||
    ContractsProofSheet {                                                                                            // | || [A.5] PS_R0     ||
        earned_baton: if ok { COMMON_CONTRACTS_BATON } else { 0 },                                                   // | || [A.5] PS_BTN    ||
        criteria_mask: if ok { 0x000F } else { 0 },                                                                  // | || [A.5] PS_MSK    ||
        escalation_code: if ok { 0 } else { 901 },                                                                   // | || [A.5] PS_ESC    ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_SECS   ||
        validity: if s1 > 0 && s2 > 0 { 1 } else { -2 }, soundness: s3, t4_verdict: t4, reserved: 0,                 // | || [A.5] PS_TAIL   ||
    }                                                                                                              // ==| || [A.5] PS_END    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Confirms template contract tags parse identically to `omnicheck`.                      : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Synthesizes 16B `ContractsProofSheet` releasing bit `0x08` into `common/mod.rs`. : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-I/O `rust_audit.lib` batoning `omnicheck::common::contracts`.      : || [A.6] ENGINE    ||
// ||   : @audit_contract class=rust_audit.lib | four_sections=true | proof_sheet=true | zero_deps=true | no_leak=true  : || [A.6] CONTR_1   ||
// ||   : @audit_contract+ audience=tri | schema_tier=standard | subsections=5 | groups=5                               : || [A.6] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=rust_closing.lib | role=library_module | AUDIT --> CLOSING) | Z=0 T4 PORT ]-------+ || [C.0] INDEX     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & Readiness : `contracts_ready_sheet`, `is_contracts_ready` & status.          | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors   : `project_contracts_rail_label`, `project_contracts_tryte5`.      | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Module Seal      : `CONTRACTS_MODULE_ID`, `CONTRACTS_CLOSING_SEALED` & proof ref.   | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate      : `can_commit_contracts`, `commit_contracts_baton` & contract.     | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rdKey: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.      | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Readiness & Baton Probe | Z=0 EXEC ]-------------------------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `contracts_proof_sheet` once and exposes `is_contracts_ready` and `contracts_status`.  | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees pipe-KV extraction works cleanly before `common/mod.rs` collects bit `0x08`.             | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Stack-only probes delegating strictly to Block 4 `A.5` `contracts_proof_sheet`.                     | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Readiness Handshake ([MIN/REQ]) ]------------------------------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: `contracts_ready_sheet`, `is_contracts_ready` & `contracts_status` ] - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/** Returns the synthesized 16-byte [`ContractsProofSheet`] certifying Rung-2D contracts (`1x`). */                  // | || [C.1] DOC_SH    ||
#[must_use]                                                                                                          // | || [C.1] MU_SH     ||
pub fn contracts_ready_sheet() -> ContractsProofSheet { contracts_proof_sheet() }                                    // | || [C.1] FN_SH     ||
/** Returns 16B [`ContractsProofSheet`] Flight Card alias for Rung 2D (`1x`). */                                     // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn contracts_flight_card() -> ContractsProofSheet { contracts_proof_sheet() }                                  // ==| || [C.1] FN_FC     ||
/** Returns `true` when Rung-2D `common::contracts` earns its `0x08` baton cleanly. */                               // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_contracts_ready() -> bool {                                                                                // | || [C.1] FN_RDY0   ||
    contracts_proof_sheet().earned_baton == COMMON_CONTRACTS_BATON                                                   // | || [C.1] FN_RDY1   ||
}                                                                                                                    // | || [C.1] FN_RDY    ||
/** Returns `"READY"` or `"UNAVAILABLE"` for lightweight Rung-2D diagnostics. */                                     // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn contracts_status() -> &'static str {                                                                          // | || [C.1] FN_STS0   ||
    if is_contracts_ready() { "READY" } else { "UNAVAILABLE" }                                                       // | || [C.1] FN_STS1   ||
}                                                                                                                    // | || [C.1] FN_STS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `ContractsProofSheet` onto Double-Rail posture strings and Tryte5 sentinel octets.         | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps contract-tag extraction faults from masking as PROCEED.                                       | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - `const fn` projectors `project_contracts_rail_label` & `project_contracts_tryte5`.                  | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Quad-State Exits & Tryte5 Projectors ([MIN/REQ]) ]------------------------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: `project_contracts_rail_label` & `project_contracts_tryte5` ] - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Pipe-KV parsing verified via `omnicheck`; bit `0x08` released )                     | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Pure in-memory contract extraction resting cleanly )                                | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Closing <-- Audit <-- Body: missing or malformed contract line surfaced )           | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Broken marker table or lower seal mismatch locks Rung-2D closed )                   | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/** Projects [`ContractsProofSheet`] onto its Double-Rail posture label. */                                          // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_contracts_rail_label(sheet: &ContractsProofSheet) -> &'static str {                             // | || [C.2] FN_PRL    ||
    if sheet.validity <= 0 || sheet.t4_verdict <= -2 { "TRIP:HALT" }                                                 // | || [C.2] PRL_H     ||
    else if sheet.t4_verdict == -1 { "THROW:ROLLBACK" }                                                              // | || [C.2] PRL_R     ||
    else if sheet.t4_verdict == 0 { "CLEAR:AWAIT" } else { "CLEAR:PROCEED" }                                       // ==| || [C.2] PRL_P     ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/** Projects [`ContractsProofSheet`] onto its Track 0 Tryte5 sentinel byte (`243..=251`). */                         // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_contracts_tryte5(sheet: &ContractsProofSheet) -> u8 {                                           // | || [C.2] FN_PT5    ||
    if sheet.validity <= 0 || sheet.t4_verdict <= -2 { 243 } else if sheet.t4_verdict == -1 { 251 }                  // | || [C.2] PT5_HR    ||
    else if sheet.t4_verdict == 0 { 245 } else { 246 }                                                             // ==| || [C.2] PT5_AP    ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Module Seal & Proof Card Reference | Z=0 RECORD ]-----------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `CONTRACTS_MODULE_ID` matching Block 1 `@id` & `CONTRACTS_CLOSING_SEALED`.                | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Anchors Rung-2D O(1) seal verification cleanly for `common/mod.rs`.                                 | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Static constants reconciling Block 4 `A.5` with Block 1 metadata.                                   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Identity & Closing Seal ([MIN/REQ]) ]------------------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: `CONTRACTS_MODULE_ID` & `CONTRACTS_CLOSING_SEALED` ] - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/** Canonical dot-separated module identity constant matching Block 1 `@id`. */                                      // | || [C.3] DOC_ID    ||
pub const CONTRACTS_MODULE_ID: &str = "omnicode.track7.validator.omniscaffold.common.contracts";                     // | || [C.3] SEAL_ID   ||
/** Earned compile-time closing baton mirroring `COMMON_CONTRACTS_SEALED` (`1`). */                                  // | || [C.3] DOC_SLD   ||
pub const CONTRACTS_CLOSING_SEALED: u32 = COMMON_CONTRACTS_SEALED;                                                 // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Gate & @closing_contract | Z=0 COMMIT ]-----------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law via `can_commit_contracts` & `commit_contracts_baton` + `@closing_contract`.    | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Releases bit `0x08` ONLY when `ContractsProofSheet` clears `+1:PROCEED`.                            | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Zero-heap `const fn` predicates verified cleanly by `common/mod.rs`.                                | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Baton Emitter ([STD]) ]----------------------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: `can_commit_contracts` & `commit_contracts_baton` ] - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/** Pure `const` Commit Law predicate checking `COMMON_CONTRACTS_BATON` release. */                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_contracts(sheet: &ContractsProofSheet) -> bool {                                             // | || [C.4] FN_CAN    ||
    CONTRACTS_CLOSING_SEALED == 1 && !CONTRACTS_MODULE_ID.is_empty()                                                 // | || [C.4] CAN_1     ||
        && sheet.earned_baton == COMMON_CONTRACTS_BATON && sheet.escalation_code == 0                                // | || [C.4] CAN_2     ||
        && sheet.validity > 0 && sheet.t4_verdict > 0 && sheet.reserved == 0                                       // ==| || [C.4] CAN_3     ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/** Atomically releases Rung-2D baton `0x08` when [`can_commit_contracts`] holds. */                                 // | || [C.4] DOC_CMT   ||
pub const fn commit_contracts_baton(sheet: &ContractsProofSheet) -> Result<u32, i8> {                                // | || [C.4] FN_CMT    ||
    if can_commit_contracts(sheet) { Ok(sheet.earned_baton) } else { Err(sheet.t4_verdict) }                       // ==| || [C.4] CMT_RET   ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL back to Block 1 ruler.      | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.lib | archetype=rust_closing_port | role=library_module                    | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=fn_exec | flight_card=true | readiness_probe=true | module_id=true                 | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ zero_heap=true | no_leak=true | audience=tri | schema_tier=standard                          | || [C.4] CONTR_5   ||
// || | @closing_contract+ subsections=4 | groups=4                                                                     | || [C.4] CONTR_6   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Confirms template contract tags match `omnicheck`'s exact parser.                      : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes `contracts_ready_sheet`, Tryte5 projectors & atomic bit `0x08` commit. : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-I/O Rung-2D closing port batoning `omnicheck::common::contracts`.  : || [C.5] ENGINE    ||
// ||   : - witness_proceed  (+1:PROCEED)  : Pipe-KV extraction clears cleanly; bit `0x08` commits.                     : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Read-only contract inspection rests calmly with zero side effects.         : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Malformed contract line surfaces deterministically without panics.         : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken marker count or lower seal mismatch locks Rung-2D closed.           : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Luke 3:6 (open:WEB) [C103.10[--0-0]]                                                     : || [C.5] 3RD_KEY   ||
// ||   :   "All flesh will see God's salvation."                                                                       : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
