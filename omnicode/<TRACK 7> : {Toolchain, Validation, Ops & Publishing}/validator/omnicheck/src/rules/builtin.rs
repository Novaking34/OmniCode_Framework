// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 7 Rung 4B Builtin Rev-5 Ruleset   | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/rules/builtin.rs                                                         | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.rules.builtin                                                | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung 4B - Compiled Offline Rev-5 Fallback RuleSet Constants                              | || [M.2] LAYER     ||
// || | @archetype     rust_lib | operational | std_only | zero_deps | zero_unsafe | tier_1_working                     | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ rust_vault_module ] | Option A 143+1 LF = 144 B | Rust 2024                           | || [M.2] ONTOLOGY  ||
// || | - - [ Group M.1.1.b: Version, Coordinate & Provenance ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.b   ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-24                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-25                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Rust Seams ([MIN/REQ]) ]------------------------------------ | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Clean-Room Track 7 Validator (`omnicheck`)                                              | || [M.4] SYSTEM    ||
// || | @role          Provide Offline Compiled Rev-5 Fallback RuleSet Matching All 7 Disk Rule Pairs                   | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-4B Builtin Leaf)                             | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(1) offline compiled constructor + O(1) taxonomy quota verification                             | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=7 rule pairs | IDEAL=36 domains | MAX=143 cols                              | || [EXT] ENVELOPE  ||
// || | @tags          domain:rules class:rust_metadata.lib schema_tier:standard                                        | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: rules/mod.rs | below: error (0x0002), schema (0x01) | consumers: toml/tablet/parity      | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Compiled `builtin_rev5()` matches all 7 disk `validator/rules/*/*.{toml,tablet}` pairs 1:1.   | || [M.6] INVAR 2   ||
// || |                3. Every fallback drift maps to `E-RULE-0201..0204` Tryte5 codes and withholds `0` baton.        | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Numbers 35:29                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "So these things shall be for a statute of judgment unto you throughout your generations in all your        : || [Z:-1] KJV_TXT  ||
// ||   :    dwellings."                                                                                                : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web Hebrews 3:5                                                                                    : || [Z:-1] WEB (+1) ||
// ||   :   "Moses indeed was faithful in all his house as a servant, for a testimony of those things which were        : || [Z:-1] WEB_TXT  ||
// ||   :    afterward to be spoken,"                                                                                   : || [Z:-1] WEB_TXT+ ||
// ||   :   Coordinates: [C20.14[--00+]] (Numbers 35:29) | [C123.122[0000+]] (Hebrews 3:5) dual-witness coordinates     : || [Z:-1] ANCHOR   ||
// ||   : @principle     Compiled fallback statutes hold every dwelling faithful even when disk rules are unreachable   : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:32100521fab7e5eb61c33d9e:005c1e5a528c03a993ce40e3a19306ad667b80b642332872      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Guarantees `omnicheck` still checks files faithfully even when invoked from a        : || [M.8] HUMAN     ||
// ||   :     standalone directory outside the full workspace where `validator/rules/` is not on disk.                  : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Isolates `owned_str_vec`, `RuleSet::builtin_rev5()`, `Default for RuleSet`,    : || [M.8] INTERMED  ||
// ||   :     and full Rev-5 taxonomy count assertions cleanly away from disk loaders and `rules/mod.rs`.               : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Zero-dep Rung-4B (`0x02`) leaf interlocking on sealed `SCHEMA_SEALED` : || [M.8] ENGINE    ||
// ||   :     (`0x01`), releasing `20B` `BuiltinFlightCard`, `16B` `BuiltinProofSheet` & `E-RULE-0201..0204` codes.     : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, bounded Rust ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.      : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Builtin Rev-5 Defaults Ontology   | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Mod Doc | O.2 Firewall | O.3 Pins | O.4 Types & PODs | O.5 Model | O.6 Gate     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Rung-4B Builtin Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-----------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Zero-dep Rung-4B compiled offline Rev-5 fallback ruleset ontology (`O.1..O.6`).   | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc       : Multi-line `/*! ... */` docs mapping `E-RULE-0201..0204` codes.     | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Downward Firewall    : Strictly Rung-1 `crate::error` and Rung-4A `super::schema`.         | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Builtin Pins & Codes : Rev 5, baton `0x02`, quota pins & `DIAG_RULE_BUILTIN_*` presets.    | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Status & Proof PODs  : `BuiltinStatus`, 20B `BuiltinFlightCard` & 16B `BuiltinProofSheet`. | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Documentation & Rung-4B Diagnostic Charter | Z=0 THRESHOLD ]------------------------------------+ || [O.1] CRATE_DOC ||
// || | DOC: WHAT - Documents `owned_str_vec`, `RuleSet::builtin_rev5()`, `Default` & `E-RULE-0201..0204` codes.        | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps compiled Rev-5 reference tables auditable and isolated from disk TOML/.tablet parsers.        | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Uses Option A multi-line docstring window (`/*!` .. ` */` on rail) keeping `cargo doc` clean.       | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Option A Module Rustdoc ([MIN/REQ]) ]------------------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Inner Module Documentation & Rung-4B Diagnostic Map ] - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Rung `4B` (`0x02`) offline compiled Rev-5 builtin ruleset leaf for `omnicheck::rules`.
 *
 * ### For Everyday Builders & Non-Programmers
 * Supplies the complete compiled fallback rulebook matching every `validator/rules/` pair so
 * `omnicheck` works identically whether invoked inside the repository or standalone.
 *
 * ### For Systems Programmers & CPI-SI DAR Agents
 * Stands at Rung `4B` (`0x02`) strictly above sealed Rung `4A` (`rules::schema`, `0x01`) and
 * Rung `1` (`error`, `0x0002`), proving all Rev-5 ruler widths and bounded taxonomy counts.
 *
 * ### Module Diagnostic & DAR Codes
 * - `[E-RULE-0201 | Tryte5 249/0xF9 TrapBounds    | -1:ROLLBACK]`: Builtin ruler width drift.
 * - `[E-RULE-0202 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Bounded taxonomy count drift.
 * - `[E-RULE-0203 | Tryte5 255/0xFF NullSentinel  | -1:ROLLBACK]`: Empty mandatory rule list.
 * - `[E-RULE-0204 | Tryte5 243/0xF3 Halt          | NULL:HALT]`: Revision pin or self-audit trip.
 */                                                                                                                  // | || [O.1] MOD_DOC   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Strict Downward-Only Import Firewall | Z=0 FIREWALL ]--------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits strictly Rung-1 `crate::error` and Rung-4A `super::schema` bindings.                         | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Preserves strict intra-folder DAG (`schema 0x01 -> builtin 0x02`) with zero upward edges.           | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports confined strictly to `O.2.1` with zero leakage into later blocks.            | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Sealed Downward Bindings ([MIN/REQ]) ]------------------------------------------------------------- | || [O.2.1] CORE_FW ||
// || | - - [ Group O.2.1.a: Rung-1 Diagnostic Codes & Rung-4A Schema Bindings ] - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
use super::schema::{RuleSet, SCHEMA_SEALED, SchemaStatus, eval_schema_status};                                       // | || [O.2] USE_SCH   ||
use crate::error::{ERROR_SEALED, OmniDiagCode, Tryte5Trunk};                                                       // ==| || [O.2] USE_ERR   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Builtin Revision, Baton Bit & Diagnostic Code Pins | Z=0 PINS ]------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, baton `0x02`, key taxonomy quotas & `DIAG_RULE_BUILTIN_*` (`E-RULE-0201..0204`).       | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Pins exact Rev-5 fallback quotas centrally so `builtin_rev5()` never drifts from disk rule pairs.   | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Verified compile-time in Block 4 `A.1` alongside `ERROR_SEALED == 1` and `SCHEMA_SEALED == 1`.      | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Revision, Baton Bit & Builtin Diagnostic Code Constants ([MIN/REQ]) ]------------------------------ | || [O.3.1] ABI_PIN ||
// || | - - [ Group O.3.1.a: Rev 5, Baton 0x02, Domain Quota & E-RULE-0201..0204 Presets ] - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * Builtin Rev-5 defaults revision pin (`Rev 5`).
 *
 * # Value & Invariants
 * - Fixed at `5` (`u32`), checked compile-time in Block 4 `A.1` and runtime in commit gates.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0204 | Tryte5 243/0xF3 Halt | NULL:HALT]`: revision mismatch halts Rung 4B.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const BUILTIN_RULES_REV: u32 = 5;                                                                              // ==| || [PIN] REV=5     ||
/**
 * Earned child baton bit assigned to Rung-4B `rules::builtin` inside `src/rules/mod.rs` (`0x02`).
 *
 * # Value & Invariants
 * - Fixed at `0x02` (`u32`), bitwise-disjoint from sibling Rung-4 leaves (`0x01`, `0x04..0x20`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0204 | Tryte5 243/0xF3 Halt | NULL:HALT]`: withheld to `0` on preflight fault.
 */                                                                                                                  // | || [O.3] DOC_BTN   ||
pub const BUILTIN_BATON_BIT: u32 = 0x02;                                                                           // ==| || [PIN] BATON=02  ||
/**
 * Expected count of canonical `audit_domain_tags` in `RuleSet::builtin_rev5()` (`36`).
 *
 * # Value & Invariants
 * - Fixed at `36` (`usize`), verified in `eval_builtin_status` against `audit_domain_tags.len()`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0202 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: taxonomy count drift.
 */                                                                                                                  // | || [O.3] DOC_DOM   ||
pub const BUILTIN_EXPECTED_DOMAIN_TAGS: usize = 36;                                                                  // | || [PIN] DOMS=36   ||
/**
 * Re-exports the 4 canonical Rung-4B `rules::builtin` diagnostic codes from `crate::error`.
 *
 * # Diagnostic & DAR Codes
 * - `DIAG_RULE_BUILTIN_RULER_DRIFT`: `[E-RULE-0201 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`
 * - `DIAG_RULE_BUILTIN_TAXONOMY_DRIFT`: `[E-RULE-0202 | Tryte5 251/0xFB TrapParityCrc]`
 * - `DIAG_RULE_BUILTIN_EMPTY_LIST`: `[E-RULE-0203 | Tryte5 255/0xFF NullSentinel | -1:ROLLBACK]`
 * - `DIAG_RULE_BUILTIN_SELF_AUDIT`: `[E-RULE-0204 | Tryte5 243/0xF3 Halt | NULL:HALT]`
 */                                                                                                                  // | || [O.3] DOC_D1    ||
pub use crate::error::{                                                                                              // | || [O.3] D1_DEF    ||
    DIAG_RULE_BUILTIN_EMPTY_LIST, DIAG_RULE_BUILTIN_RULER_DRIFT, DIAG_RULE_BUILTIN_SELF_AUDIT,                       // | || [O.3] D2_DEF    ||
    DIAG_RULE_BUILTIN_TAXONOMY_DRIFT,                                                                                // | || [O.3] D3_DEF    ||
};                                                                                                                 // ==| || [PIN] E_0204    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Quad-State Status, 20B Flight Card & 16B Proof Sheet PODs | Z=0 ONTOLOGY ]-----------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `BuiltinStatus`, 20B `BuiltinFlightCard` & 16B `BuiltinProofSheet` POD records.             | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Gives `rules/mod.rs` and Tier-1/2 tests deterministic zero-padding POD verification records.        | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Both `#[repr(C)]` PODs are statically pinned to `20` and `16` bytes in Block 4 `A.1`.               | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Builtin T4 Enum, 20B Flight Card & 16B Proof Sheet ([STD]) ]--------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: BuiltinStatus, BuiltinFlightCard (20B) & BuiltinProofSheet (16B) ] - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
/**
 * Quad-state T4 outcome for Rung-4B `rules::builtin` validation (`+1/0/-1/-2`).
 *
 * # Variants
 * - `Proceed (+1)`: all compiled Rev-5 rulers and taxonomy quotas verified.
 * - `Await (0)`: compiled fallback standing by calmly.
 * - `Rollback (-1)`: compiled ruler width, taxonomy count, or mandatory list drifted.
 * - `Halt (-2)`: revision pin or downward seal self-audit tripped fail-closed.
 *
 * # ABI & Memory Layout
 * `#[repr(i8)]` signed 1-byte POD matching Track 0 T4 weights (`+1`, `0`, `-1`, `-2`).
 *
 * # Invariants
 * - Discriminants are pinned compile-time in Block 4 `A.1` static assertions.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0201..0203 | Tryte5 249/251/255]` (`Rollback`), `[E-RULE-0204 | Tryte5 243]`.
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum BuiltinStatus {                                                                                             // | || [O.4] ST_DEF    ||
    /**
     * All compiled Rev-5 rulers and bounded taxonomy counts verified (`+1:PROCEED`).
     */                                                                                                              // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /**
     * Fallback standing by calmly (`0:AWAIT`).
     */                                                                                                              // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /**
     * Compiled fallback ruler, taxonomy, or list drifted (`-1:ROLLBACK`).
     */                                                                                                              // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /**
     * Revision pin or self-audit tripped fail-closed (`NULL:HALT`).
     */                                                                                                              // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/**
 * Fixed 20-byte `#[repr(C)]` zero-padding Builtin Flight Card POD.
 *
 * # Fields
 * - `interface_rev`, `baton_bit`: ABI rev (`5`) and earned Rung-4B baton (`0x02` or `0`).
 * - `domain_tag_count`, `audit_key_count`: observed `audit_domain_tags` and `audit_contract_keys`.
 * - `macro_cpi`, `micro_si`, `tryte5_trunk`, `reserved`: dual-rail T4, sentinel byte, zero pad.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact `20` bytes, alignment `4`, zero hidden padding (`4*4 + 4*1 = 20B`).
 *
 * # Invariants
 * - `baton_bit == BUILTIN_BATON_BIT` iff preflight passed; `reserved == 0` unconditionally.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0201..0204 | Tryte5 243..255]`: mapped via [`project_builtin_diag_tag`].
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct BuiltinFlightCard {                                                                                       // | || [O.4] FC_DEF    ||
    /**
     * Interface revision pin (`BUILTIN_RULES_REV = 5`).
     */                                                                                                              // | || [O.4] FC_F1     ||
    pub interface_rev: u32,                                                                                          // | || [POD] REV       ||
    /**
     * Earned Rung-4B baton bit (`BUILTIN_BATON_BIT = 0x02`, or `0` on failure).
     */                                                                                                              // | || [O.4] FC_F2     ||
    pub baton_bit: u32,                                                                                              // | || [POD] BATON     ||
    /**
     * Observed count of `audit_domain_tags` (`36` nominal).
     */                                                                                                              // | || [O.4] FC_F3     ||
    pub domain_tag_count: u32,                                                                                       // | || [POD] DOMS      ||
    /**
     * Observed count of `audit_contract_keys` (`32` nominal).
     */                                                                                                              // | || [O.4] FC_F4     ||
    pub audit_key_count: u32,                                                                                        // | || [POD] AKEYS     ||
    /**
     * Macro CPI- ground clarity (`+1` clear, `-2` trip).
     */                                                                                                              // | || [O.4] FC_F5     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /**
     * Micro -SI builtin verdict (`+1/0/-1/-2`).
     */                                                                                                              // | || [O.4] FC_F6     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /**
     * Projected Tryte5 sentinel byte (`243..=255`).
     */                                                                                                              // | || [O.4] FC_F7     ||
    pub tryte5_trunk: u8,                                                                                            // | || [POD] TRUNK     ||
    /**
     * Explicit zero alignment tail locking exact 20-byte ABI size (`0`).
     */                                                                                                              // | || [O.4] FC_F8     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Builtin Proof Sheet POD synthesized in Block 4 `A.5`.
 *
 * # Fields
 * - `earned_baton`, `criteria_mask`, `escalation_code`: baton word, 4-bit mask, DAR subcode.
 * - `sec1_verify..sec4_emerge`: individual Block 4 section verdicts (`+1/0/-1/-2`).
 * - `validity`, `soundness`, `t4_verdict`, `reserved`: monotone summary and zero alignment pad.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact `16` bytes, alignment `4`, zero hidden padding (`4 + 2 + 2 + 8*1 = 16B`).
 *
 * # Invariants
 * - `earned_baton == 0` whenever `validity <= 0` or `t4_verdict < 0`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0201..0204 | Tryte5 243..255]`: surfaced in `escalation_code` on fault.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct BuiltinProofSheet {                                                                                       // | || [O.4] PS_DEF    ||
    /**
     * Earned Rung-4B baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
     */                                                                                                              // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /**
     * Four-bit pass mask across Sec 1..Sec 4 (`0x000F` when all 4 sections hold).
     */                                                                                                              // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /**
     * Zero when clean, else Rung-4B DAR subcode (`201..=204`).
     */                                                                                                              // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /**
     * Section 1 static calipers & downward seal verdict (`+1` or `-2`).
     */                                                                                                              // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /**
     * Section 2 self-audit verdict (`+1` or `-2`).
     */                                                                                                              // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /**
     * Section 3 compiled baseline triad verdict (`+1`, `0`, `-1`, or `-2`).
     */                                                                                                              // | || [O.4] PS_F6     ||
    pub sec3_triad: i8,                                                                                              // | || [POD] PS_S3     ||
    /**
     * Section 4 emergent Default parity verdict (`+1`, `0`, `-1`, or `-2`).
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
     * Explicit zero alignment tail locking exact 16-byte ABI size (`0`).
     */                                                                                                              // | || [O.4] PS_F11    ||
    pub reserved: u8,                                                                                                // | || [POD] PS_PAD    ||
}                                                                                                                  // ==| || [POD] END_PS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Keeps the compiled offline rulebook ready so `omnicheck` never fails without disk rules: || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Locks Rev 5, `0x02` baton, `E-RULE-0201..0204` codes, and PODs before Block 3    : || [O.5] INTERMED  ||
// ||   :   constructs `RuleSet::builtin_rev5()` and validates all 5-block taxonomy counts deterministically.           : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-4B (`0x02`) downward-DAG leaf interlocking on `SCHEMA_SEALED`      : || [O.5] ENGINE    ||
// ||   :   (`0x01`) and `ERROR_SEALED` (`0x0002`), proving complete 1:1 baseline alignment against all 7 rule pairs.   : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true                      : || [O.6] POSTURE   ||
// ||   : @intake_posture+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Compiled Rev-5 Defaults & Taxonomy Guard  | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] owned_str_vec | [B.2] builtin_rev5 | [B.3] Evaluator | [B.4] WHY & Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION ]---------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] owned_str_vec     : Allocates owned `Vec<String>` cleanly from static slices.      | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] builtin_rev5      : Complete offline compiled Rev-5 `RuleSet` + `Default` impl.    | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     eval_builtin      : Verifies all Rev-5 ruler widths and bounded taxonomy quotas.   | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate  : Pure Y-Space compiled defaults with zero disk I/O.             | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Static Slice-to-Owned Vector Helper | Z=0 HELPER ]--------------------------------------------+ || [B.1] HELPER    ||
// || | DOC: WHAT - Converts a static `&[&str]` slice into an owned `Vec<String>` for `RuleSet` & `TrackPolicy`.        | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates repetitive `.to_string()` boilerplate across compiled rule and policy tables.            | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Single-pass iterator allocation preserving exact element order.                                     | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Owned String Vector Builder ([MIN/REQ]) ]---------------------------------------------------------- | || [B.1.1] VEC_BLD ||
// || | - - [ Group B.1.1.a: Slice Conversion Utility ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
/**
 * Converts a static string slice list into an owned `Vec<String>`.
 *
 * # Arguments
 * - `items`: Slice of static `&str` tokens copied into owned `String` elements.
 *
 * # Returns
 * Owned `Vec<String>` preserving the exact length and element order of `items`.
 *
 * # Panics & Invariants
 * - Never panics; pure single-pass allocation helper shared by `builtin` and `track_policy`.
 *
 * # Diagnostic & DAR Codes
 * - None emitted directly; constructs baseline string tables for [`RuleSet::builtin_rev5`].
 */                                                                                                                  // | || [B.1] DOC_VEC   ||
#[must_use]                                                                                                          // | || [B.1] MU_VEC    ||
pub fn owned_str_vec(items: &[&str]) -> Vec<String> {                                                                // | || [B.1] FN_VEC    ||
    items.iter().map(|s| (*s).to_string()).collect()                                                               // ==| || [B.1] VEC_RET   ||
}                                                                                                                    // | || [B.1] FN_VECE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Complete Offline Rev-5 RuleSet Constructor & Default | Z=0 CONSTRUCTOR ]--------------------+ || [B.2] BUILDER   ||
// || | DOC: WHAT - Constructs `RuleSet::builtin_rev5()` and `Default for RuleSet` matching all 7 disk rule pairs.      | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Anchors bootstrap verification before reading `validator/rules/*/*.{toml,tablet}` from disk.        | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Pure deterministic in-memory construction with zero filesystem or network access.                   | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Compiled RuleSet::builtin_rev5 & Default Impl ([MIN/REQ]) ]---------------------------------------- | || [B.2.1] REV5    ||
// || | - - [ Group B.2.1.a: Complete 7-Contract Compiled Baseline ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
impl RuleSet {                                                                                                       // | || [B.2] IMPL_RS   ||
    /**
     * Returns the compiled offline Rev 5 reference ruleset matching all disk rule capsules.
     *
     * # Arguments
     * - None; constructs the deterministic Rev-5 baseline directly from compiled tables.
     *
     * # Returns
     * Complete owned [`RuleSet`] mirroring all 7 `validator/rules/<cap>/<stem>.{toml,tablet}`
     * defaults (`24` standard metadata tags, `36` audit domains, `32` audit contract keys).
     *
     * # Panics & Invariants
     * - Never panics; zero disk or network I/O; guaranteed to pass [`eval_builtin_status`].
     *
     * # Diagnostic & DAR Codes
     * - None emitted directly; audited for regressions under `[E-RULE-0201..0204]`.
     */                                                                                                              // | || [B.2] DOC_B5    ||
    #[must_use]                                                                                                      // | || [B.2] MU_B5     ||
    pub fn builtin_rev5() -> Self {                                                                                  // | || [B.2] FN_B5     ||
        Self {                                                                                                       // | || [B.2] LIT_0     ||
            banner_cols: 80,                                                                                         // | || [B.2] F_001     ||
            max_line_cols: 100,                                                                                      // | || [B.2] F_002     ||
            tablet_vault_cols: 100,                                                                                  // | || [B.2] F_003     ||
            tablet_pillar_col: 77,                                                                                   // | || [B.2] F_004     ||
            tablet_room_left_col: 3,                                                                                 // | || [B.2] F_005     ||
            tablet_room_right_col: 75,                                                                               // | || [B.2] F_006     ||
            vault_cols: 143,                                                                                         // | || [B.2] F_007     ||
            vault_inner_cols: 123,                                                                                   // | || [B.2] F_008     ||
            vault_gutter_cols: 20,                                                                                   // | || [B.2] F_009     ||
            vault_center_col: 72,                                                                                    // | || [B.2] F_010     ||
            lucas_inner_cols: 121,                                                                                   // | || [B.2] F_011     ||
            require_5block: true,                                                                                    // | || [B.2] F_012     ||
            ascii_only: true,                                                                                        // | || [B.2] F_013     ||
            required_blocks: owned_str_vec(&[                                                                        // | || [B.2] F_014A    ||
                "BLOCK 1:", "BLOCK 2:", "BLOCK 3:", "BLOCK 4:", "BLOCK 5:",                                          // | || [B.2] F_014B    ||
            ]),                                                                                                      // | || [B.2] F_014E    ||
            wx_markers: owned_str_vec(&["wx_safe", "pure_data"]),                                                    // | || [B.2] F_015     ||
            scaffold_heads: owned_str_vec(&["PLAY", "PROJECT", "RECORD", "COMMIT"]),                                 // | || [B.2] F_016     ||
            verdict_proceed: "+1:PROCEED".to_string(),                                                               // | || [B.2] F_017     ||
            verdict_await: "0:AWAIT".to_string(),                                                                    // | || [B.2] F_018     ||
            verdict_rollback: "-1:ROLLBACK".to_string(),                                                             // | || [B.2] F_019     ||
            verdict_halt: "NULL:HALT".to_string(),                                                                   // | || [B.2] F_020     ||
            c_standards: owned_str_vec(&["c99", "c11", "c17", "c23"]),                                               // | || [B.2] F_021     ||
            cpp_standards: owned_str_vec(&["c++17", "c++20", "c++23"]),                                              // | || [B.2] F_022     ||
            polyglot_cpp_standards: owned_str_vec(&["c++11", "c++14", "c++17", "c++20", "c++23"]),                   // | || [B.2] F_023     ||
            zero_heap_layers: owned_str_vec(&["bedrock"]),                                                           // | || [B.2] F_024     ||
            test_exempt_dirs: owned_str_vec(&["tests"]),                                                             // | || [B.2] F_025     ||
            forbidden_includes: owned_str_vec(&["<stdio.h>", "<stdlib.h>", "<string.h>"]),                           // | || [B.2] F_026     ||
            forbidden_allocs: owned_str_vec(&["malloc", "calloc", "realloc", "free"]),                               // | || [B.2] F_027     ||
            c_doc_markers: owned_str_vec(&[                                                                          // | || [B.2] F_028A    ||
                "/**", "/**<", "///", "@role", "PURPOSE & ARCHITECTURAL ROLE:",                                      // | || [B.2] F_028B    ||
            ]),                                                                                                      // | || [B.2] F_028E    ||
            c_ast_doc_markers: owned_str_vec(&["/**", "/*!", "/**<"]),                                               // | || [B.2] F_029     ||
            c_forbid_framed_line_doc: true,                                                                          // | || [B.2] F_030     ||
            tape_spine: owned_str_vec(&["METADATA", "HEAD", "BODY", "AUDIT", "REEL"]),                               // | || [B.2] F_031     ||
            flow_operators: owned_str_vec(&["-->", "<--", ":=", "<=>", "v--"]),                                      // | || [B.2] F_032     ||
            forbid_shebang: true,                                                                                    // | || [B.2] F_033     ||
            rust_doc_prefixes: owned_str_vec(&["//!", "///", "/*!", "/**"]),                                         // | || [B.2] F_034     ||
            max_external_deps: 0,                                                                                    // | || [B.2] F_035     ||
            go_min_version: "1.26".to_string(),                                                                      // | || [B.2] F_036     ||
            go_doc_prefixes: owned_str_vec(&["//"]),                                                                 // | || [B.2] F_037     ||
            go_max_external_deps: 0,                                                                                 // | || [B.2] F_038     ||
            go_forbid_cgo: true,                                                                                     // | || [B.2] F_039     ||
            frame_beam_cols: 80,                                                                                     // | || [B.2] F_040     ||
            slate_trim_cols: 80,                                                                                     // | || [B.2] F_041     ||
            config_binding_ops: owned_str_vec(&[":=", "=>"]),                                                        // | || [B.2] F_042     ||
            data_schema_keys: owned_str_vec(&[                                                                       // | || [B.2] F_043A    ||
                "id", "name", "version", "interface_rev", "passivity", "tablet_pair",                                // | || [B.2] F_043B    ||
            ]),                                                                                                      // | || [B.2] F_043E    ||
            require_data_audit_closing: true,                                                                        // | || [B.2] F_044     ||
            enforce_room_block_alignment: true,                                                                      // | || [B.2] F_045     ||
            enforce_pair_identity_parity: true,                                                                      // | || [B.2] F_046     ||
            toml_block1_comment_only: true,                                                                          // | || [B.2] F_047     ||
            toml_enforce_x_hemisphere_parity: true,                                                                  // | || [B.2] F_048     ||
            toml_schema_parity_keys: owned_str_vec(&[                                                                // | || [B.2] F_049A    ||
                "id", "version", "coordinate", "interface_rev",                                                      // | || [B.2] F_049B    ||
            ]),                                                                                                      // | || [B.2] F_049E    ||
            toml_track_parity_keys: owned_str_vec(&["version", "coordinate", "interface_rev"]),                      // | || [B.2] F_050     ||
            toml_cargo_version_prefix_match: true,                                                                   // | || [B.2] F_051     ||
            makefile_forbid_tabs: true,                                                                              // | || [B.2] F_052     ||
            makefile_forbid_backslashes: true,                                                                       // | || [B.2] F_053     ||
            makefile_forbid_python: true,                                                                            // | || [B.2] F_054     ||
            makefile_require_recipeprefix: true,                                                                     // | || [B.2] F_055     ||
            makefile_require_oneshell: true,                                                                         // | || [B.2] F_056     ||
            open_makefile_classes: owned_str_vec(&[                                                                  // | || [B.2] F_057A    ||
                "makefile_opening", "gnu_makefile", "gnu_makefile_forwarder",                                        // | || [B.2] F_057B    ||
            ]),                                                                                                      // | || [B.2] F_057E    ||
            body_makefile_classes: owned_str_vec(&[                                                                  // | || [B.2] F_058A    ||
                "makefile_body", "gnu_makefile", "gnu_makefile_forwarder",                                           // | || [B.2] F_058B    ||
            ]),                                                                                                      // | || [B.2] F_058E    ||
            audit_makefile_classes: owned_str_vec(&[                                                                 // | || [B.2] F_059A    ||
                "makefile_audit", "gnu_makefile", "gnu_makefile_forwarder",                                          // | || [B.2] F_059B    ||
            ]),                                                                                                      // | || [B.2] F_059E    ||
            closing_makefile_classes: owned_str_vec(&[                                                               // | || [B.2] F_060A    ||
                "makefile_closing", "gnu_makefile", "gnu_makefile_forwarder",                                        // | || [B.2] F_060B    ||
            ]),                                                                                                      // | || [B.2] F_060E    ||
            makefile_subclasses: owned_str_vec(&["hub", "forwarder"]),                                               // | || [B.2] F_061     ||
            asm_dialects: owned_str_vec(&["nasm", "gas"]),                                                           // | || [B.2] F_061A    ||
            asm_require_wx_stack: true,                                                                              // | || [B.2] F_061B    ||
            asm_zero_heap: true,                                                                                     // | || [B.2] F_061C    ||
            ld_require_entry: true,                                                                                  // | || [B.2] F_061D    ||
            ld_forbid_rwx_phdr: true,                                                                                // | || [B.2] F_061E    ||
            ld_require_sections: true,                                                                               // | || [B.2] F_061F    ||
            systemd_forbid_inline_hash: true,                                                                        // | || [B.2] F_061G    ||
            systemd_require_unit_section: true,                                                                      // | || [B.2] F_061H    ||
            systemd_require_install_section: true,                                                                   // | || [B.2] F_061I    ||
            yaml_forbid_tabs: true,                                                                                  // | || [B.2] F_061J    ||
            yaml_max_line_cols: 100,                                                                                 // | || [B.2] F_061K    ||
            yaml_border_style: "hash_open".to_string(),                                                              // | || [B.2] F_061L    ||
            modelfile_require_from: true,                                                                            // | || [B.2] F_061M    ||
            modelfile_max_line_cols: 100,                                                                            // | || [B.2] F_061N    ||
            modelfile_border_style: "hash_open".to_string(),                                                         // | || [B.2] F_061O    ||
            adoc_max_line_cols: 100,                                                                                 // | || [B.2] F_062     ||
            adoc_border_style: "open".to_string(),                                                                   // | || [B.2] F_063     ||
            adoc_ceiling_cols: 100,                                                                                  // | || [B.2] F_064     ||
            adoc_allow_closed_legacy: true,                                                                          // | || [B.2] F_065     ||
            md_max_line_cols: 100,                                                                                   // | || [B.2] F_066     ||
            md_border_style: "html_comment_open".to_string(),                                                        // | || [B.2] F_067     ||
            md_ceiling_cols: 100,                                                                                    // | || [B.2] F_068     ||
            md_allow_80_col_legacy: true,                                                                            // | || [B.2] F_069     ||
            meta_tier_failed: "NULL:ERROR".to_string(),                                                              // | || [B.2] F_070     ||
            meta_tier_outdated: "-1:OUTDATED".to_string(),                                                           // | || [B.2] F_071     ||
            meta_tier_minimal: "0:MINIMAL".to_string(),                                                              // | || [B.2] F_072     ||
            meta_tier_standard: "+1:STANDARD".to_string(),                                                           // | || [B.2] F_073     ||
            meta_seal_prefix: "OMNI-SEAL-V2".to_string(),                                                            // | || [B.2] F_074     ||
            meta_legacy_seal_prefix: "OMNI-SEAL-V1".to_string(),                                                     // | || [B.2] F_075     ||
            meta_require_block1_5: true,                                                                             // | || [B.2] F_076     ||
            meta_pass_min_identity: true,                                                                            // | || [B.2] F_077     ||
            meta_allow_minimal_skeleton: true,                                                                       // | || [B.2] F_078     ||
            meta_minimal_max_tags: 6,                                                                                // | || [B.2] F_079     ||
            meta_require_vault_140: true,                                                                            // | || [B.2] F_080     ||
            meta_require_dual_witness: true,                                                                         // | || [B.2] F_081     ||
            meta_require_block5_web_echo: true,                                                                      // | || [B.2] F_082     ||
            meta_require_index_m0: true,                                                                             // | || [B.2] F_083     ||
            meta_require_flow_arrow: true,                                                                           // | || [B.2] F_084     ||
            meta_require_metadata_contract: true,                                                                    // | || [B.2] F_085     ||
            meta_reject_bare_date: true,                                                                             // | || [B.2] F_086     ||
            meta_standard_modules: owned_str_vec(&[                                                                  // | || [B.2] F_087A    ||
                "M.1", "M.2", "M.3", "M.4", "M.5", "M.6", "M.7", "M.8",                                              // | || [B.2] F_087B    ||
            ]),                                                                                                      // | || [B.2] F_087E    ||
            meta_z_markers: owned_str_vec(&["Z=+1", "Z=0", "Z=-1"]),                                                 // | || [B.2] F_088     ||
            meta_m1_id_tags: owned_str_vec(&["project", "file"]),                                                    // | || [B.2] F_089     ||
            meta_m2_ver_tags: owned_str_vec(&["id", "group", "layer", "archetype"]),                                 // | || [B.2] F_090     ||
            meta_m3_time_tags: owned_str_vec(&[                                                                      // | || [B.2] F_091A    ||
                "version", "coordinate", "interface_rev", "created",                                                 // | || [B.2] F_091B1   ||
                "updated", "author", "repository",                                                                   // | || [B.2] F_091B2   ||
            ]),                                                                                                      // | || [B.2] F_091E    ||
            meta_m4_sys_tags: owned_str_vec(&["system", "role", "maturity"]),                                        // | || [B.2] F_092     ||
            meta_m5_seam_tags: owned_str_vec(&["chassis", "scale"]),                                                 // | || [B.2] F_093     ||
            meta_m6_kjv_tags: owned_str_vec(&["seams", "invariants"]),                                               // | || [B.2] F_094     ||
            meta_m7_seal_tags: owned_str_vec(&[                                                                      // | || [B.2] F_095A    ||
                "scripture_kjv", "scripture_web", "principle", "scripture_seal",                                     // | || [B.2] F_095B    ||
            ]),                                                                                                      // | || [B.2] F_095E    ||
            meta_c_archetypes: owned_str_vec(&[                                                                      // | || [B.2] F_096A    ||
                "c_metadata", "cpp_metadata", "bedrock_base", "bedrock_header",                                      // | || [B.2] F_096B    ||
                "bedrock_sub_orchestrator", "bedrock_orchestrator",                                                  // | || [B.2] F_096C1   ||
                "bedrock_reader", "bedrock_abi",                                                                     // | || [B.2] F_096C2   ||
                "c_base", "c_header", "c_sub_orchestrator", "c_orchestrator",                                        // | || [B.2] F_096D    ||
                "c_reader", "c_abi", "c_unit", "c_entry", "c_probe",                                                 // | || [B.2] F_096E    ||
                "cpp_base", "cpp_header", "cpp_sub_orchestrator", "cpp_orchestrator",                                // | || [B.2] F_096F    ||
                "cpp_reader", "cpp_abi", "cpp_unit", "cpp_entry", "cpp_probe",                                       // | || [B.2] F_096G    ||
            ]),                                                                                                      // | || [B.2] F_096H    ||
            meta_c_qualifiers: owned_str_vec(&[                                                                      // | || [B.2] F_097A    ||
                "wx_safe", "freestanding", "hosted_probe",                                                           // | || [B.2] F_097B    ||
                "tier_0_bedrock", "tier_1_working", "tier_2_quarantine",                                             // | || [B.2] F_097C    ||
            ]),                                                                                                      // | || [B.2] F_097E    ||
            meta_rust_archetypes: owned_str_vec(&[                                                                   // | || [B.2] F_098A    ||
                "rust_metadata", "bedrock_base", "bedrock_lib", "bedrock_module", "bedrock_abi",                     // | || [B.2] F_098B    ||
                "rust_base", "rust_lib", "rust_mod_hub", "rust_module", "rust_auditor",                              // | || [B.2] F_098C    ||
                "rust_abi", "rust_bin", "rust_unit_test", "rust_probe",                                              // | || [B.2] F_098D    ||
            ]),                                                                                                      // | || [B.2] F_098E    ||
            meta_rust_qualifiers: owned_str_vec(&[                                                                   // | || [B.2] F_099A    ||
                "wx_safe", "no_std", "std_only", "zero_deps", "zero_unsafe", "operational",                          // | || [B.2] F_099B    ||
                "tier_0_bedrock", "tier_1_working", "tier_2_quarantine",                                             // | || [B.2] F_099C    ||
            ]),                                                                                                      // | || [B.2] F_099E    ||
            meta_go_archetypes: owned_str_vec(&[                                                                     // | || [B.2] F_100A    ||
                "go_metadata", "go_mod_manifest", "go_base", "go_pkg",                                               // | || [B.2] F_100B    ||
                "go_cmd", "go_bridge", "go_unit_test", "go_probe",                                                   // | || [B.2] F_100C    ||
            ]),                                                                                                      // | || [B.2] F_100E    ||
            meta_go_qualifiers: owned_str_vec(&[                                                                     // | || [B.2] F_101A    ||
                "wx_safe", "std_only", "zero_deps", "cgo_disabled", "operational",                                   // | || [B.2] F_101B    ||
                "tier_0_bedrock", "tier_1_working", "tier_2_quarantine",                                             // | || [B.2] F_101C    ||
            ]),                                                                                                      // | || [B.2] F_101E    ||
            open_tier_failed: "NULL:ERROR".to_string(),                                                              // | || [B.2] F_102     ||
            open_tier_outdated: "-1:OUTDATED".to_string(),                                                           // | || [B.2] F_103     ||
            open_tier_minimal: "0:MINIMAL".to_string(),                                                              // | || [B.2] F_104     ||
            open_tier_standard: "+1:STANDARD".to_string(),                                                           // | || [B.2] F_105     ||
            open_require_block2: true,                                                                               // | || [B.2] F_106     ||
            open_require_vestibule_140: true,                                                                        // | || [B.2] F_107     ||
            open_forbid_orphan_preamble: true,                                                                       // | || [B.2] F_108     ||
            open_allow_minimal_skeleton: true,                                                                       // | || [B.2] F_109     ||
            open_require_index_o0: true,                                                                             // | || [B.2] F_110     ||
            open_require_flow_gate: true,                                                                            // | || [B.2] F_111     ||
            open_require_dual_audience: true,                                                                        // | || [B.2] F_112     ||
            open_require_intake_posture: true,                                                                       // | || [B.2] F_113     ||
            open_require_posture_honesty: true,                                                                      // | || [B.2] F_114     ||
            open_require_room_doc: true,                                                                             // | || [B.2] F_115     ||
            open_allow_subrooms: true,                                                                               // | || [B.2] F_116     ||
            open_standard_chambers: owned_str_vec(&["O.1", "O.2", "O.3", "O.4", "O.5", "O.6"]),                      // | || [B.2] F_117     ||
            open_vestibule_markers: owned_str_vec(&["V-SPACE", "OPENING", "BODY"]),                                  // | || [B.2] F_118     ||
            open_posture_keys: owned_str_vec(&[                                                                      // | || [B.2] F_119A    ||
                "wx_safe", "zero_deps", "zero_heap", "read_only", "egress", "python",                                // | || [B.2] F_119B    ||
                "strict_warnings", "freestanding", "extern_c", "asm_safe", "no_std", "no_std_crate",                 // | || [B.2] F_119C    ||
                "repr_c", "zero_unsafe", "cgo", "no_leak", "audience", "schema_tier",                                // | || [B.2] F_119D    ||
                "subsections", "groups", "zero_tab", "zero_backslash", "recipeprefix", "oneshell",                   // | || [B.2] F_119E    ||
            ]),                                                                                                      // | || [B.2] F_119F    ||
            open_toml_classes: owned_str_vec(&["toml_opening", "cargo_opening"]),                                    // | || [B.2] F_120     ||
            open_toml_subclasses: owned_str_vec(&[                                                                   // | || [B.2] F_121A    ||
                "data", "config", "rule", "track", "registry", "ledger",                                             // | || [B.2] F_121B    ||
            ]),                                                                                                      // | || [B.2] F_121E    ||
            open_cargo_subclasses: owned_str_vec(&["manifest", "config"]),                                           // | || [B.2] F_122     ||
            open_slate_classes: owned_str_vec(&["slate_opening"]),                                                   // | || [B.2] F_123     ||
            open_slate_subclasses: owned_str_vec(&["cargo_manifest", "cargo_config", "cmake"]),                      // | || [B.2] F_124     ||
            open_cmake_classes: owned_str_vec(&[                                                                     // | || [B.2] F_125A    ||
                "cmake_opening", "cmake_orchestrator", "cmake_module",                                               // | || [B.2] F_125B    ||
            ]),                                                                                                      // | || [B.2] F_125E    ||
            open_c_classes: owned_str_vec(&[                                                                         // | || [B.2] F_126A    ||
                "c_opening", "c_header", "c_sub_orchestrator", "c_unit", "c_probe",                                  // | || [B.2] F_126B    ||
                "cpp_opening", "cpp_header", "cpp_sub_orchestrator", "cpp_unit", "cpp_probe",                        // | || [B.2] F_126C    ||
            ]),                                                                                                      // | || [B.2] F_126E    ||
            c_subclasses: owned_str_vec(&[                                                                           // | || [B.2] F_127A    ||
                "base", "header", "sub_orchestrator", "orchestrator", "reader",                                      // | || [B.2] F_127B    ||
                "abi", "unit", "entry", "probe",                                                                     // | || [B.2] F_127C    ||
            ]),                                                                                                      // | || [B.2] F_127E    ||
            open_rust_classes: owned_str_vec(&[                                                                      // | || [B.2] F_128A    ||
                "rust_opening", "rust_lib", "rust_mod_hub", "rust_module",                                           // | || [B.2] F_128B    ||
                "rust_bin", "rust_unit_test", "rust_probe",                                                          // | || [B.2] F_128C    ||
            ]),                                                                                                      // | || [B.2] F_128E    ||
            rust_subclasses: owned_str_vec(&[                                                                        // | || [B.2] F_129A    ||
                "base", "lib", "mod_hub", "module", "auditor", "abi", "bin", "unit_test", "probe",                   // | || [B.2] F_129B    ||
            ]),                                                                                                      // | || [B.2] F_129E    ||
            open_go_classes: owned_str_vec(&[                                                                        // | || [B.2] F_130A    ||
                "go_opening", "go_mod", "go_pkg", "go_cmd", "go_unit_test", "go_probe",                              // | || [B.2] F_130B    ||
            ]),                                                                                                      // | || [B.2] F_130E    ||
            go_subclasses: owned_str_vec(&[                                                                          // | || [B.2] F_131A    ||
                "gomod", "base", "pkg", "cmd", "bridge", "unit_test", "probe",                                       // | || [B.2] F_131B    ||
            ]),                                                                                                      // | || [B.2] F_131E    ||
            body_tier_failed: "NULL:ERROR".to_string(),                                                              // | || [B.2] F_132     ||
            body_tier_outdated: "-1:OUTDATED".to_string(),                                                           // | || [B.2] F_133     ||
            body_tier_minimal: "0:MINIMAL".to_string(),                                                              // | || [B.2] F_134     ||
            body_tier_standard: "+1:STANDARD".to_string(),                                                           // | || [B.2] F_135     ||
            body_require_block3: true,                                                                               // | || [B.2] F_136     ||
            body_require_frame_140: true,                                                                            // | || [B.2] F_137     ||
            body_require_org_chart: true,                                                                            // | || [B.2] F_138     ||
            body_require_non_empty: true,                                                                            // | || [B.2] F_139     ||
            body_allow_minimal_skeleton: true,                                                                       // | || [B.2] F_140     ||
            body_require_flow_gate: true,                                                                            // | || [B.2] F_141     ||
            body_require_dual_audience: true,                                                                        // | || [B.2] F_142     ||
            body_require_colocated_doc: true,                                                                        // | || [B.2] F_143     ||
            body_require_subsections: true,                                                                          // | || [B.2] F_144     ||
            body_require_contract: true,                                                                             // | || [B.2] F_145     ||
            body_require_contract_honesty: true,                                                                     // | || [B.2] F_146     ||
            body_forbid_block_leakage: true,                                                                         // | || [B.2] F_147     ||
            body_archetypes: owned_str_vec(&[                                                                        // | || [B.2] F_148A    ||
                "operational", "pure_types", "protocol_prelude", "common_foundation",                                // | || [B.2] F_148B    ||
                "facade_umbrella", "split_orchestrator", "capstone_orchestrator", "schema_reader",                   // | || [B.2] F_148C    ||
                "abi_contract", "verification_probe", "quarantined_fallback",                                        // | || [B.2] F_148D    ||
                "documentation", "data_contract",                                                                    // | || [B.2] F_148E    ||
            ]),                                                                                                      // | || [B.2] F_148F    ||
            body_flow_markers: owned_str_vec(&["PROTO", "BODY", "AUDIT"]),                                           // | || [B.2] F_149     ||
            body_toml_classes: owned_str_vec(&["toml_body", "cargo_body"]),                                          // | || [B.2] F_150     ||
            body_toml_subclasses: owned_str_vec(&[                                                                   // | || [B.2] F_151A    ||
                "data", "config", "rule", "track", "registry", "ledger",                                             // | || [B.2] F_151B    ||
            ]),                                                                                                      // | || [B.2] F_151E    ||
            body_cargo_subclasses: owned_str_vec(&["manifest", "config"]),                                           // | || [B.2] F_152     ||
            body_slate_classes: owned_str_vec(&["slate_body"]),                                                      // | || [B.2] F_153     ||
            body_slate_subclasses: owned_str_vec(&["cargo_manifest", "cargo_config", "cmake"]),                      // | || [B.2] F_154     ||
            body_cmake_classes: owned_str_vec(&[                                                                     // | || [B.2] F_155A    ||
                "cmake_body", "cmake_orchestrator", "cmake_module",                                                  // | || [B.2] F_155B    ||
            ]),                                                                                                      // | || [B.2] F_155E    ||
            body_c_classes: owned_str_vec(&[                                                                         // | || [B.2] F_156A    ||
                "c_body", "c_header", "c_sub_orchestrator", "c_unit", "c_probe",                                     // | || [B.2] F_156B    ||
                "cpp_body", "cpp_header", "cpp_sub_orchestrator", "cpp_unit", "cpp_probe",                           // | || [B.2] F_156C    ||
            ]),                                                                                                      // | || [B.2] F_156E    ||
            body_rust_classes: owned_str_vec(&[                                                                      // | || [B.2] F_157A    ||
                "rust_body", "rust_lib", "rust_mod_hub", "rust_module",                                              // | || [B.2] F_157B    ||
                "rust_bin", "rust_unit_test", "rust_probe",                                                          // | || [B.2] F_157C    ||
            ]),                                                                                                      // | || [B.2] F_157E    ||
            body_go_classes: owned_str_vec(&[                                                                        // | || [B.2] F_158A    ||
                "go_body", "go_mod", "go_pkg", "go_cmd", "go_unit_test", "go_probe",                                 // | || [B.2] F_158B    ||
            ]),                                                                                                      // | || [B.2] F_158E    ||
            body_contract_keys: owned_str_vec(&[                                                                     // | || [B.2] F_159A    ||
                "class", "archetype", "acyclic_dag", "no_leak", "strict_lints", "strict_link",                       // | || [B.2] F_159B    ||
                "layers", "surfaces", "lib", "tests", "bins", "records", "tiers", "subsystems",                      // | || [B.2] F_159C    ||
                "factory", "zero_heap", "no_inline", "omni_null", "no_std", "zero_unsafe",                           // | || [B.2] F_159D    ||
                "cgo", "zero_deps", "portable_aliases", "audience", "schema_tier",                                   // | || [B.2] F_159E    ||
                "subsections", "groups", "zero_tab", "zero_backslash", "phony_parity",                               // | || [B.2] F_159F    ||
            ]),                                                                                                      // | || [B.2] F_159G    ||
            audit_tier_failed: "NULL:ERROR".to_string(),                                                             // | || [B.2] F_160     ||
            audit_tier_outdated: "-1:OUTDATED".to_string(),                                                          // | || [B.2] F_161     ||
            audit_tier_minimal: "0:MINIMAL".to_string(),                                                             // | || [B.2] F_162     ||
            audit_tier_standard: "+1:STANDARD".to_string(),                                                          // | || [B.2] F_163     ||
            audit_require_block4: true,                                                                              // | || [B.2] F_164     ||
            audit_require_frame_140: true,                                                                           // | || [B.2] F_165     ||
            audit_require_qa_map: true,                                                                              // | || [B.2] F_166     ||
            audit_require_non_empty: true,                                                                           // | || [B.2] F_167     ||
            audit_allow_minimal_skeleton: true,                                                                      // | || [B.2] F_168     ||
            audit_require_flow_gate: true,                                                                           // | || [B.2] F_169     ||
            audit_require_dual_audience: true,                                                                       // | || [B.2] F_170     ||
            audit_require_contract: true,                                                                            // | || [B.2] F_171     ||
            audit_require_contract_honesty: true,                                                                    // | || [B.2] F_172     ||
            audit_forbid_block_leakage: true,                                                                        // | || [B.2] F_173     ||
            audit_require_non_destructive: true,                                                                     // | || [B.2] F_174     ||
            audit_room_classes: owned_str_vec(&[                                                                     // | || [B.2] F_175A    ||
                "VERIFY", "VALIDATE", "ASSERT", "TRIAD", "EMERGE", "PROOF", "WHY",                                   // | || [B.2] F_175B    ||
            ]),                                                                                                      // | || [B.2] F_175E    ||
            audit_flow_markers: owned_str_vec(&["AUDIT", "CLOSING", "T4"]),                                          // | || [B.2] F_176     ||
            audit_toml_classes: owned_str_vec(&["toml_audit", "cargo_audit"]),                                       // | || [B.2] F_177     ||
            audit_toml_subclasses: owned_str_vec(&[                                                                  // | || [B.2] F_178A    ||
                "data", "config", "rule", "track", "registry", "ledger",                                             // | || [B.2] F_178B    ||
            ]),                                                                                                      // | || [B.2] F_178E    ||
            audit_cargo_subclasses: owned_str_vec(&["manifest", "config"]),                                          // | || [B.2] F_179     ||
            audit_slate_classes: owned_str_vec(&["slate_audit"]),                                                    // | || [B.2] F_180     ||
            audit_slate_subclasses: owned_str_vec(&["cargo_manifest", "cargo_config", "cmake"]),                     // | || [B.2] F_181     ||
            audit_cmake_classes: owned_str_vec(&[                                                                    // | || [B.2] F_182A    ||
                "cmake_audit", "cmake_orchestrator", "cmake_module",                                                 // | || [B.2] F_182B    ||
            ]),                                                                                                      // | || [B.2] F_182E    ||
            audit_c_classes: owned_str_vec(&[                                                                        // | || [B.2] F_183A    ||
                "c_audit", "c_header", "c_sub_orchestrator", "c_unit", "c_probe",                                    // | || [B.2] F_183B    ||
                "cpp_audit", "cpp_header", "cpp_sub_orchestrator", "cpp_unit", "cpp_probe",                          // | || [B.2] F_183C    ||
            ]),                                                                                                      // | || [B.2] F_183E    ||
            audit_c_archetypes: owned_str_vec(&[                                                                     // | || [B.2] F_184A    ||
                "c_base_abi", "c_header_abi", "c_sub_orchestrator_qa", "c_orchestrator_qa",                          // | || [B.2] F_184B    ||
                "c_reader_qa", "c_unit_qa", "c_test_driver", "cpp_base_abi", "cpp_header_abi",                       // | || [B.2] F_184C    ||
                "cpp_sub_orchestrator_qa", "cpp_orchestrator_qa", "cpp_reader_qa",                                   // | || [B.2] F_184D    ||
                "cpp_unit_qa", "cpp_test_driver", "facade_umbrella",                                                 // | || [B.2] F_184E    ||
            ]),                                                                                                      // | || [B.2] F_184F    ||
            audit_rust_classes: owned_str_vec(&[                                                                     // | || [B.2] F_185A    ||
                "rust_audit", "rust_lib", "rust_mod", "rust_mod_hub",                                                // | || [B.2] F_185B    ||
                "rust_module", "rust_bin", "rust_unit_test", "rust_probe",                                           // | || [B.2] F_185C    ||
            ]),                                                                                                      // | || [B.2] F_185E    ||
            audit_rust_archetypes: owned_str_vec(&[                                                                  // | || [B.2] F_186A    ||
                "rust_base_qa", "rust_lib_qa", "rust_mod_hub_qa", "rust_module_qa",                                  // | || [B.2] F_186B    ||
                "rust_auditor_qa", "rust_abi_qa", "rust_bin_qa", "rust_unit_suite",                                  // | || [B.2] F_186C    ||
                "rust_test_driver", "facade_umbrella",                                                               // | || [B.2] F_186D    ||
            ]),                                                                                                      // | || [B.2] F_186E    ||
            audit_go_classes: owned_str_vec(&[                                                                       // | || [B.2] F_187A    ||
                "go_audit", "go_mod", "go_pkg", "go_main", "go_cmd", "go_unit_test", "go_probe",                     // | || [B.2] F_187B    ||
            ]),                                                                                                      // | || [B.2] F_187E    ||
            audit_go_archetypes: owned_str_vec(&[                                                                    // | || [B.2] F_188A    ||
                "go_mod_qa", "go_base_qa", "go_pkg_qa", "go_cmd_qa",                                                 // | || [B.2] F_188B    ||
                "go_bridge_qa", "go_unit_suite", "go_test_driver", "go_qa_bench",                                    // | || [B.2] F_188C    ||
            ]),                                                                                                      // | || [B.2] F_188E    ||
            audit_domain_tags: owned_str_vec(&[                                                                      // | || [B.2] F_189A    ||
                "prelude", "chassis", "sentinels", "scan", "trit", "integrity", "time", "std",                       // | || [B.2] F_189B    ||
                "registers", "vault", "isa", "fs", "capabilities", "landmarks", "embodiment",                        // | || [B.2] F_189C    ||
                "sabbath", "quarantine", "readers", "bedrock", "config", "data", "hal", "boot",                      // | || [B.2] F_189D    ||
                "verify", "tests", "cartridge", "rules", "toolchain", "ledger", "docs", "build",                     // | || [B.2] F_189E    ||
                "workspace", "bridge", "substrate", "cli", "formatter",                                              // | || [B.2] F_189F    ||
            ]),                                                                                                      // | || [B.2] F_189G    ||
            audit_proof_sections: owned_str_vec(&[                                                                   // | || [B.2] F_190A    ||
                "always_pass", "never_fail", "assertions", "emergence",                                              // | || [B.2] F_190B    ||
            ]),                                                                                                      // | || [B.2] F_190E    ||
            audit_signal_states: owned_str_vec(&[                                                                    // | || [B.2] F_191A    ||
                "CLEAR:+1", "CATCH:0", "THROW:-1", "TRIPWIRE:NULL",                                                  // | || [B.2] F_191B    ||
            ]),                                                                                                      // | || [B.2] F_191E    ||
            audit_contract_keys: owned_str_vec(&[                                                                    // | || [B.2] F_192A    ||
                "class", "archetype", "verify", "validate", "t4_tripwires", "dev_deps_empty",                        // | || [B.2] F_192B    ||
                "ctest_targets", "non_destructive", "no_leak", "bounds_checked", "dar_cell",                         // | || [B.2] F_192C    ||
                "dar_table", "four_sections", "live_assertions", "proof_sheet", "static_asserts",                    // | || [B.2] F_192D    ||
                "self_audit", "unit_tests", "signal_triad", "zero_heap", "omni_null", "domain",                      // | || [B.2] F_192E    ||
                "subsystems", "t4_conditions", "signal_quad", "audience", "schema_tier",                             // | || [B.2] F_192F    ||
                "subsections", "groups", "zero_tab", "zero_backslash", "live_target",                                // | || [B.2] F_192G    ||
            ]),                                                                                                      // | || [B.2] F_192H    ||
            closing_tier_failed: "NULL:ERROR".to_string(),                                                           // | || [B.2] F_193     ||
            closing_tier_outdated: "-1:OUTDATED".to_string(),                                                        // | || [B.2] F_194     ||
            closing_tier_minimal: "0:MINIMAL".to_string(),                                                           // | || [B.2] F_195     ||
            closing_tier_standard: "+1:STANDARD".to_string(),                                                        // | || [B.2] F_196     ||
            closing_require_block5: true,                                                                            // | || [B.2] F_197     ||
            closing_require_frame_140: true,                                                                         // | || [B.2] F_198     ||
            closing_require_closing_map: true,                                                                       // | || [B.2] F_199     ||
            closing_require_non_empty: true,                                                                         // | || [B.2] F_200     ||
            closing_allow_minimal_skeleton: true,                                                                    // | || [B.2] F_201     ||
            closing_require_flow_gate: true,                                                                         // | || [B.2] F_202     ||
            closing_require_dual_audience: true,                                                                     // | || [B.2] F_203     ||
            closing_require_contract: true,                                                                          // | || [B.2] F_204     ||
            closing_require_contract_honesty: true,                                                                  // | || [B.2] F_205     ||
            closing_forbid_block_leakage: true,                                                                      // | || [B.2] F_206     ||
            closing_require_t4_positions: true,                                                                      // | || [B.2] F_207     ||
            closing_flow_markers: owned_str_vec(&["AUDIT", "CLOSING", "T4"]),                                        // | || [B.2] F_208     ||
            closing_contract_keys: owned_str_vec(&[                                                                  // | || [B.2] F_209A    ||
                "class", "archetype", "role", "profiles", "baton_consumers", "t4_state",                             // | || [B.2] F_209B    ||
                "t4_positions", "double_rail", "triple_rail", "proof_bound", "lifecycle",                            // | || [B.2] F_209C    ||
                "commit_mode", "witness_states", "third_key", "seal_macro", "guard_close",                           // | || [B.2] F_209D    ||
                "extern_c_close", "namespace_close", "zero_heap", "omni_null", "readiness_probe",                    // | || [B.2] F_209E    ||
                "module_id", "flight_card", "no_leak", "audience", "schema_tier",                                    // | || [B.2] F_209F    ||
                "subsections", "groups", "zero_tab", "zero_backslash",                                               // | || [B.2] F_209G    ||
            ]),                                                                                                      // | || [B.2] F_209H    ||
            closing_toml_classes: owned_str_vec(&["toml_closing", "cargo_closing"]),                                 // | || [B.2] F_210     ||
            closing_toml_subclasses: owned_str_vec(&[                                                                // | || [B.2] F_211A    ||
                "data", "config", "rule", "track", "registry", "ledger",                                             // | || [B.2] F_211B    ||
            ]),                                                                                                      // | || [B.2] F_211E    ||
            closing_cargo_subclasses: owned_str_vec(&["manifest", "config"]),                                        // | || [B.2] F_212     ||
            closing_slate_classes: owned_str_vec(&["slate_closing"]),                                                // | || [B.2] F_213     ||
            closing_slate_subclasses: owned_str_vec(&["cargo_manifest", "cargo_config", "cmake"]),                   // | || [B.2] F_214     ||
            closing_cmake_classes: owned_str_vec(&[                                                                  // | || [B.2] F_215A    ||
                "cmake_closing", "cmake_orchestrator", "cmake_module",                                               // | || [B.2] F_215B    ||
            ]),                                                                                                      // | || [B.2] F_215E    ||
            closing_c_classes: owned_str_vec(&[                                                                      // | || [B.2] F_216A    ||
                "c_closing", "c_header", "c_sub_orchestrator", "c_unit", "c_probe",                                  // | || [B.2] F_216B    ||
                "cpp_closing", "cpp_header", "cpp_sub_orchestrator", "cpp_unit", "cpp_probe",                        // | || [B.2] F_216C    ||
            ]),                                                                                                      // | || [B.2] F_216E    ||
            closing_c_archetypes: owned_str_vec(&[                                                                   // | || [B.2] F_217A    ||
                "c_closing_port", "cpp_closing_port", "split_orchestrator", "capstone_orchestrator",                 // | || [B.2] F_217B    ||
                "facade_umbrella", "operational", "c_test_driver", "cpp_test_driver",                                // | || [B.2] F_217C    ||
            ]),                                                                                                      // | || [B.2] F_217E    ||
            closing_c_roles: owned_str_vec(&[                                                                        // | || [B.2] F_218A    ||
                "common_base", "header_abi", "cpp_header_abi", "sub_orchestrator",                                   // | || [B.2] F_218B    ||
                "floor_orchestrator", "bedrock_capstone", "schema_reader", "abi_boundary",                           // | || [B.2] F_218C    ||
                "translation_unit", "cpp_translation_unit", "entry_point", "test_driver",                            // | || [B.2] F_218D    ||
            ]),                                                                                                      // | || [B.2] F_218E    ||
            closing_c_lifecycles: owned_str_vec(&[                                                                   // | || [B.2] F_219A    ||
                "inline_exec", "constexpr_exec", "macro_epilogue",                                                   // | || [B.2] F_219B    ||
                "tu_exec", "entry_exec", "probe_exec",                                                               // | || [B.2] F_219C    ||
            ]),                                                                                                      // | || [B.2] F_219E    ||
            closing_rust_classes: owned_str_vec(&[                                                                   // | || [B.2] F_220A    ||
                "rust_closing", "rust_lib", "rust_mod", "rust_mod_hub",                                              // | || [B.2] F_220B    ||
                "rust_module", "rust_bin", "rust_unit_test", "rust_probe",                                           // | || [B.2] F_220C    ||
            ]),                                                                                                      // | || [B.2] F_220E    ||
            closing_rust_archetypes: owned_str_vec(&[                                                                // | || [B.2] F_221A    ||
                "rust_closing_port", "rust_closing", "split_orchestrator", "capstone_orchestrator",                  // | || [B.2] F_221B    ||
                "facade_umbrella", "operational", "rust_bin_entry", "rust_test_suite",                               // | || [B.2] F_221C    ||
            ]),                                                                                                      // | || [B.2] F_221E    ||
            closing_rust_roles: owned_str_vec(&[                                                                     // | || [B.2] F_222A    ||
                "common_base", "crate_root", "mod_orchestrator", "library_module",                                   // | || [B.2] F_222B    ||
                "auditor_module", "abi_boundary", "cli_entrypoint",                                                  // | || [B.2] F_222C    ||
                "unit_test_suite", "verification_probe",                                                             // | || [B.2] F_222D    ||
            ]),                                                                                                      // | || [B.2] F_222E    ||
            closing_rust_lifecycles: owned_str_vec(&[                                                                // | || [B.2] F_223A    ||
                "const_exec", "fn_exec", "bin_main", "test_harness", "stateless_reexport",                           // | || [B.2] F_223B    ||
            ]),                                                                                                      // | || [B.2] F_223E    ||
            closing_go_classes: owned_str_vec(&[                                                                     // | || [B.2] F_224A    ||
                "go_closing", "go_mod", "go_pkg", "go_cmd", "go_unit_test", "go_probe",                              // | || [B.2] F_224B    ||
            ]),                                                                                                      // | || [B.2] F_224E    ||
            closing_go_archetypes: owned_str_vec(&[                                                                  // | || [B.2] F_225A    ||
                "go_closing_port", "go_closing", "go_mod_manifest",                                                  // | || [B.2] F_225B    ||
                "operational", "go_cli_entry", "go_test_suite",                                                      // | || [B.2] F_225C    ||
            ]),                                                                                                      // | || [B.2] F_225E    ||
            closing_go_roles: owned_str_vec(&[                                                                       // | || [B.2] F_226A    ||
                "module_manifest", "common_base", "library_package", "cli_entrypoint",                               // | || [B.2] F_226B    ||
                "bridge_conductor", "unit_test_suite", "verification_probe",                                         // | || [B.2] F_226C    ||
            ]),                                                                                                      // | || [B.2] F_226E    ||
            closing_go_lifecycles: owned_str_vec(&[                                                                  // | || [B.2] F_227A    ||
                "pkg_exec", "cmd_main", "test_runner", "manifest_static",                                            // | || [B.2] F_227B    ||
            ]),                                                                                                      // | || [B.2] F_227E    ||
        }                                                                                                            // | || [B.2] LIT_END   ||
    }                                                                                                                // | || [B.2] FN_B5E    ||
}                                                                                                                    // | || [B.2] IMPL_END  ||
impl Default for RuleSet {                                                                                           // | || [B.2] DEF_IMPL  ||
    fn default() -> Self {                                                                                           // | || [B.2] DEF_FN    ||
        Self::builtin_rev5()                                                                                       // ==| || [B.2] DEF_RET   ||
    }                                                                                                                // | || [B.2] DEF_FNE   ||
}                                                                                                                    // | || [B.2] DEF_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Builtin Ruler & Bounded Taxonomy Quota Evaluator | Z=0 EVALUATOR ]----------------------------+ || [B.3] EVALUATOR ||
// || | DOC: WHAT - Verifies all compiled Rev-5 ruler dimensions and bounded 5-block taxonomy counts deterministically. | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Moves heavy taxonomy checks out of `rules/mod.rs` so the hub stays pure zero-heap (`0x3F`).         | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Evaluates schema baseline, required non-empty lists, and exact Rev-5 counts -> `E-RULE-0201..0203`. | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Builtin Taxonomy & Ruler Evaluator ([STD]) ]------------------------------------------------------- | || [B.3.1] EVAL_FN ||
// || | - - [ Group B.3.1.a: Ruler Widths, Non-Empty Lists & 5-Block Taxonomy Quotas ] - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/**
 * Evaluates a [`RuleSet`] against the complete Rev-5 compiled baseline rulers and taxonomy counts.
 *
 * # Arguments
 * - `base`: Borrowed [`RuleSet`] verified against Rev-5 geometry, mandatory lists, and quotas.
 *
 * # Returns
 * Tuple `(BuiltinStatus, Option<OmniDiagCode>)` pairing quad-state verdict with any DAR code.
 *
 * # Panics & Invariants
 * - Never panics; checks downward `eval_schema_status`, ruler pins, lists, and all 68 quotas.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0201 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: schema or ruler geometry drift.
 * - `[E-RULE-0202 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: 5-block taxonomy count drift.
 * - `[E-RULE-0203 | Tryte5 255/0xFF NullSentinel | -1:ROLLBACK]`: empty mandatory baseline list.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub fn eval_builtin_status(base: &RuleSet) -> (BuiltinStatus, Option<OmniDiagCode>) {                                // | || [B.3] FN_EV     ||
    if !matches!(eval_schema_status(base).0, SchemaStatus::Proceed)                                                  // | || [B.3] EV_R0     ||
        || base.tablet_vault_cols != 100                                                                             // | || [B.3] EV_R1     ||
        || base.tablet_pillar_col != 77                                                                              // | || [B.3] EV_R2     ||
        || base.vault_inner_cols != 123                                                                              // | || [B.3] EV_R3     ||
        || base.vault_gutter_cols != 20                                                                              // | || [B.3] EV_R4     ||
        || base.vault_center_col != 72                                                                               // | || [B.3] EV_R5     ||
        || base.lucas_inner_cols != 121                                                                              // | || [B.3] EV_R6     ||
        || base.adoc_max_line_cols != 100                                                                            // | || [B.3] EV_R7     ||
        || base.adoc_border_style != "open"                                                                          // | || [B.3] EV_R8     ||
        || base.adoc_ceiling_cols != 100                                                                             // | || [B.3] EV_R9     ||
        || !base.adoc_allow_closed_legacy                                                                            // | || [B.3] EV_R10    ||
        || base.md_max_line_cols != 100                                                                              // | || [B.3] EV_R11    ||
        || base.md_border_style != "html_comment_open"                                                               // | || [B.3] EV_R12    ||
        || base.md_ceiling_cols != 100                                                                               // | || [B.3] EV_R13    ||
        || !base.md_allow_80_col_legacy                                                                              // | || [B.3] EV_R14    ||
    {                                                                                                                // | || [B.3] EV_RB     ||
        return (BuiltinStatus::Rollback, Some(DIAG_RULE_BUILTIN_RULER_DRIFT));                                       // | || [B.3] EV_RR     ||
    }                                                                                                                // | || [B.3] EV_RE     ||
    if base.c_standards.is_empty()                                                                                   // | || [B.3] EV_E0     ||
        || base.rust_doc_prefixes.is_empty()                                                                         // | || [B.3] EV_E1     ||
        || base.tape_spine.is_empty()                                                                                // | || [B.3] EV_E2     ||
        || base.audit_room_classes.is_empty()                                                                        // | || [B.3] EV_E3     ||
    {                                                                                                                // | || [B.3] EV_EB     ||
        return (BuiltinStatus::Rollback, Some(DIAG_RULE_BUILTIN_EMPTY_LIST));                                        // | || [B.3] EV_ER     ||
    }                                                                                                                // | || [B.3] EV_EE     ||
    let tax_ok = base.cpp_standards.len() == 3                                                                       // | || [B.3] EV_T01    ||
        && base.polyglot_cpp_standards.len() == 5                                                                    // | || [B.3] EV_T02    ||
        && base.c_ast_doc_markers.len() == 3                                                                         // | || [B.3] EV_T03    ||
        && base.c_forbid_framed_line_doc                                                                             // | || [B.3] EV_T04    ||
        && base.open_require_room_doc                                                                                // | || [B.3] EV_T05    ||
        && base.open_allow_subrooms                                                                                  // | || [B.3] EV_T06    ||
        && base.open_posture_keys.len() == 24                                                                        // | || [B.3] EV_T07    ||
        && base.open_toml_subclasses.len() == 6                                                                      // | || [B.3] EV_T08    ||
        && base.open_cargo_subclasses.len() == 2                                                                     // | || [B.3] EV_T09    ||
        && base.open_slate_classes.len() == 1                                                                        // | || [B.3] EV_T10    ||
        && base.open_slate_subclasses.len() == 3                                                                     // | || [B.3] EV_T11    ||
        && base.open_cmake_classes.len() == 3                                                                        // | || [B.3] EV_T12    ||
        && base.meta_c_archetypes.len() == 26                                                                        // | || [B.3] EV_T13    ||
        && base.meta_c_qualifiers.len() == 6                                                                         // | || [B.3] EV_T14    ||
        && base.meta_rust_archetypes.len() == 14                                                                     // | || [B.3] EV_T15    ||
        && base.meta_rust_qualifiers.len() == 9                                                                      // | || [B.3] EV_T16    ||
        && base.meta_go_archetypes.len() == 8                                                                        // | || [B.3] EV_T17    ||
        && base.meta_go_qualifiers.len() == 8                                                                        // | || [B.3] EV_T18    ||
        && base.open_c_classes.len() == 10                                                                           // | || [B.3] EV_T19    ||
        && base.c_subclasses.len() == 9                                                                              // | || [B.3] EV_T20    ||
        && base.open_rust_classes.len() == 7                                                                         // | || [B.3] EV_T21    ||
        && base.rust_subclasses.len() == 9                                                                           // | || [B.3] EV_T22    ||
        && base.open_go_classes.len() == 6                                                                           // | || [B.3] EV_T23    ||
        && base.go_subclasses.len() == 7                                                                             // | || [B.3] EV_T24    ||
        && base.body_archetypes.len() == 13                                                                          // | || [B.3] EV_T25    ||
        && base.audit_c_archetypes.len() == 15                                                                       // | || [B.3] EV_T26    ||
        && base.audit_rust_classes.len() == 8                                                                        // | || [B.3] EV_T27    ||
        && base.audit_rust_archetypes.len() == 10                                                                    // | || [B.3] EV_T28    ||
        && base.audit_go_classes.len() == 7                                                                          // | || [B.3] EV_T29    ||
        && base.audit_go_archetypes.len() == 8                                                                       // | || [B.3] EV_T30    ||
        && base.audit_domain_tags.len() == BUILTIN_EXPECTED_DOMAIN_TAGS                                              // | || [B.3] EV_T31    ||
        && base.closing_c_archetypes.len() == 8                                                                      // | || [B.3] EV_T32    ||
        && base.closing_c_roles.len() == 12                                                                          // | || [B.3] EV_T33    ||
        && base.closing_c_lifecycles.len() == 6                                                                      // | || [B.3] EV_T34    ||
        && base.closing_rust_classes.len() == 8                                                                      // | || [B.3] EV_T35    ||
        && base.closing_rust_archetypes.len() == 8                                                                   // | || [B.3] EV_T36    ||
        && base.closing_rust_roles.len() == 9                                                                        // | || [B.3] EV_T37    ||
        && base.closing_rust_lifecycles.len() == 5                                                                   // | || [B.3] EV_T38    ||
        && base.closing_go_classes.len() == 6                                                                        // | || [B.3] EV_T39    ||
        && base.closing_go_archetypes.len() == 6                                                                     // | || [B.3] EV_T40    ||
        && base.closing_go_roles.len() == 7                                                                          // | || [B.3] EV_T41    ||
        && base.closing_go_lifecycles.len() == 4                                                                     // | || [B.3] EV_T42    ||
        && base.open_makefile_classes.len() == 3                                                                     // | || [B.3] EV_T43    ||
        && base.makefile_subclasses.len() == 2                                                                       // | || [B.3] EV_T44    ||
        && base.body_toml_subclasses.len() == 6                                                                      // | || [B.3] EV_T45    ||
        && base.body_cargo_subclasses.len() == 2                                                                     // | || [B.3] EV_T46    ||
        && base.body_slate_classes.len() == 1                                                                        // | || [B.3] EV_T47    ||
        && base.body_slate_subclasses.len() == 3                                                                     // | || [B.3] EV_T48    ||
        && base.body_cmake_classes.len() == 3                                                                        // | || [B.3] EV_T49    ||
        && base.body_c_classes.len() == 10                                                                           // | || [B.3] EV_T50    ||
        && base.body_rust_classes.len() == 7                                                                         // | || [B.3] EV_T51    ||
        && base.body_go_classes.len() == 6                                                                           // | || [B.3] EV_T52    ||
        && base.body_makefile_classes.len() == 3                                                                     // | || [B.3] EV_T53    ||
        && base.body_contract_keys.len() == 30                                                                       // | || [B.3] EV_T54    ||
        && base.audit_toml_subclasses.len() == 6                                                                     // | || [B.3] EV_T55    ||
        && base.audit_cargo_subclasses.len() == 2                                                                    // | || [B.3] EV_T56    ||
        && base.audit_slate_classes.len() == 1                                                                       // | || [B.3] EV_T57    ||
        && base.audit_slate_subclasses.len() == 3                                                                    // | || [B.3] EV_T58    ||
        && base.audit_c_classes.len() == 10                                                                          // | || [B.3] EV_T59    ||
        && base.audit_makefile_classes.len() == 3                                                                    // | || [B.3] EV_T60    ||
        && base.audit_contract_keys.len() == 32                                                                      // | || [B.3] EV_T61    ||
        && base.closing_toml_subclasses.len() == 6                                                                   // | || [B.3] EV_T62    ||
        && base.closing_cargo_subclasses.len() == 2                                                                  // | || [B.3] EV_T63    ||
        && base.closing_slate_classes.len() == 1                                                                     // | || [B.3] EV_T64    ||
        && base.closing_slate_subclasses.len() == 3                                                                  // | || [B.3] EV_T65    ||
        && base.closing_c_classes.len() == 10                                                                        // | || [B.3] EV_T66    ||
        && base.closing_makefile_classes.len() == 3                                                                  // | || [B.3] EV_T67    ||
        && base.closing_contract_keys.len() == 30;                                                                   // | || [B.3] EV_T68    ||
    if !tax_ok {                                                                                                     // | || [B.3] EV_TB     ||
        return (BuiltinStatus::Rollback, Some(DIAG_RULE_BUILTIN_TAXONOMY_DRIFT));                                    // | || [B.3] EV_TR     ||
    }                                                                                                                // | || [B.3] EV_TE     ||
    (BuiltinStatus::Proceed, None)                                                                                 // ==| || [B.3] EV_OK     ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Keeps offline fallback rules exact so `omnicheck` stays reliable anywhere.             : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Hosts `owned_str_vec`, `RuleSet::builtin_rev5`, `Default`, and                   : || [B.4] INTERMED  ||
// ||   :   `eval_builtin_status` verifying all 5-block bounded taxonomy quotas cleanly inside Rung 4B.                 : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-4B (`0x02`) downward-DAG leaf keeping `rules/mod.rs` zero-heap     : || [B.4] ENGINE    ||
// ||   :   by owning compiled table verification and mapping any quota regression to `E-RULE-0201..0204`.              : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | archetype=operational | subsystems=3 | zero_deps=true                    : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri | schema_tier=standard                         : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ subsections=3 | groups=3                                                                      : || [B.4] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [Z:+1] 4x4 FRACTAL QA | AUDIT --> CLOSING | Rung-4B Builtin QA   | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Calipers | [A.2] Self-Audit | [A.3] Triad | [A.4] Tests | [A.5] Proof | [A.6]    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: Audit Index & Rung-4B Builtin QA Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 INDEX ]---------------+ || [A.0] QA MAP    ||
// || | - [A.1]   [VERIFY]   Calipers    : 7 compile-time assertions (Rev 5, `0x02`, `ERROR/SCHEMA_SEALED`, 20B & 16B). | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Self-Audit  : Non-destructive `builtin_self_audit` proving Rev-5 defaults & taxonomy.      | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `builtin_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP` pointers.      | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Unit Suite  : 4-section inline `#[cfg(test)]` suite verifying defaults, faults & PODs.     | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `builtin_proof_sheet` (16B POD, 1x eval, `0x02` baton relay).     | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & verified `@audit_contract` (`AUDIT --> CLOSING`).         | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Compile-Time Calipers & Downward Seal Locks | Z=0 STATIC ASSERTS ]----------------+ || [A.1] CALIPERS  ||
// || | DOC: WHAT - Locks Rev 5, baton `0x02`, `ERROR_SEALED`, `SCHEMA_SEALED`, `36` domains, 20B Card & 16B Sheet.     | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Any ABI shift or missing Rung-4A schema seal fails compilation before tests execute.                | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Seven compile-time `const _: () = assert!(...)` calipers + `builtin_static_proof`.                  | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static ABI, Baton & Downward Seal Calipers ([MIN/REQ]) ]------------------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Seven Compile-Time Layout & Seal Locks ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(BUILTIN_RULES_REV == 5);                                                                       // | || [A.1] SA_REV    ||
const _: () = assert!(BUILTIN_BATON_BIT == 0x02);                                                                    // | || [A.1] SA_BTN    ||
const _: () = assert!(ERROR_SEALED == 1);                                                                            // | || [A.1] SA_R1     ||
const _: () = assert!(SCHEMA_SEALED == 1);                                                                           // | || [A.1] SA_4A     ||
const _: () = assert!(BUILTIN_EXPECTED_DOMAIN_TAGS == 36);                                                           // | || [A.1] SA_DOM    ||
const _: () = assert!(core::mem::size_of::<BuiltinFlightCard>() == 20);                                              // | || [A.1] SA_FC20   ||
const _: () = assert!(core::mem::size_of::<BuiltinProofSheet>() == 16);                                            // ==| || [A.1] SA_PS16   ||
/**
 * Compile-time proof gate returning `true` when all static calipers for `rules::builtin` hold.
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `true` when `BUILTIN_RULES_REV == 5`, `BUILTIN_BATON_BIT == 0x02`, `ERROR_SEALED == 1`, and
 * `SCHEMA_SEALED == 1`; otherwise `false`.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics. Mirrors the seven Block 4 `[A.1]` compile-time `assert!` locks.
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0200 | Tryte5 Proceed (246)]`: `true` confirms Rung-4B static pins & downward seals.
 * - `[E-RULE-0204 | Tryte5 Halt (243)]`: `false` triggers fail-closed self-audit halt.
 */                                                                                                                  // | || [A.1] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.1] MU_SP     ||
pub const fn builtin_static_proof() -> bool {                                                                        // | || [A.1] FN_SP     ||
    BUILTIN_RULES_REV == 5 && BUILTIN_BATON_BIT == 0x02 && ERROR_SEALED == 1 && SCHEMA_SEALED == 1                 // ==| || [A.1] SP_RET    ||
}                                                                                                                    // | || [A.1] FN_SPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Non-Destructive Builtin Self-Audit | Z=0 SELF_AUDIT ]---------------------------+ || [A.2] SELF_AUD  ||
// || | DOC: WHAT - Verifies `owned_str_vec`, `RuleSet::builtin_rev5()`, `Default` parity & `eval_builtin_status`.      | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Confirms offline defaults stay exact before disk loaders and `rules/mod.rs` rely on them.           | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Pure in-memory probe with zero filesystem I/O and zero global mutation.                             | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive In-Memory Builtin Self-Audit ([MIN/REQ]) ]----------------------------------------- | || [A.2.1] PROBES  ||
// || | - - [ Group A.2.1.a: Helper, Default & Taxonomy Quota Probe ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * Verifies helper, default constructor, and bounded taxonomy invariants for `rules::builtin`.
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `Ok(())` when static pins, `owned_str_vec`, `RuleSet::default() == RuleSet::builtin_rev5()`,
 * and `eval_builtin_status(&base)` all clear `+1:PROCEED`.
 *
 * # Errors
 * Returns `Err(&'static str)` carrying `E-RULE-0204` if helper output or compiled Rev-5 defaults
 * drift from expected ruler widths or taxonomy quotas.
 *
 * # Panics & Invariants
 * Never panics. Pure in-memory probe performing zero filesystem I/O and zero global mutation.
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0200 | Tryte5 Proceed (246)]`: `Ok(())` when all compiled Rev-5 defaults hold true.
 * - `[E-RULE-0204 | Tryte5 Halt (243)]`: Returned on any static pin, helper, or default drift.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn builtin_self_audit() -> Result<(), &'static str> {                                                            // | || [A.2] FN_SA     ||
    let base = RuleSet::builtin_rev5();                                                                              // | || [A.2] SA_BASE   ||
    if !builtin_static_proof()                                                                                       // | || [A.2] SA_C0     ||
        || owned_str_vec(&["a", "b"]) != vec!["a".to_string(), "b".to_string()]                                      // | || [A.2] SA_C1     ||
        || RuleSet::default() != base                                                                                // | || [A.2] SA_C2     ||
        || !matches!(eval_builtin_status(&base).0, BuiltinStatus::Proceed)                                           // | || [A.2] SA_C3     ||
    {                                                                                                                // | || [A.2] SA_CB     ||
        return Err("rules::builtin self-audit failed: builtin defaults drifted (E-RULE-0204)");                      // | || [A.2] SA_ERR    ||
    }                                                                                                                // | || [A.2] SA_CE     ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Signal Triad Gate & DAR Map | AUDIT --> CLOSING ]-----------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `builtin_triad_gate` over `Option<&RuleSet>` and pins 4-Signal Quad + O(1) `DAR_MAP`.          | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) when compiled defaults break before releasing baton `0x02`.                   | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `builtin_self_audit()` then evaluates `rules` or returns `Proceed` on `None`.                 | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Builtin Signal Triad Gate & DAR Map ([STD]) ]------------------------------------------------------ | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: Triad Interlock & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/**
 * Runs the `rules::builtin` Signal Triad gate over an optional [`RuleSet`].
 *
 * # Arguments
 * - `rules`: Optional [`RuleSet`] evaluated against ruler and taxonomy invariants (`None` uses
 *   the self-audited baseline).
 *
 * # Returns
 * A [`BuiltinStatus`] quad-state verdict (`Proceed`, `Await`, `Rollback`, or `Halt`).
 *
 * # Panics & Invariants
 * Never panics. Fails closed to `BuiltinStatus::Halt` whenever [`builtin_self_audit`] fails.
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0200 | Tryte5 Proceed (246)]`: Self-audit and optional ruleset both clear cleanly.
 * - `[E-RULE-0201 | Tryte5 TrapBounds (249)]`: `Rollback` on ruler column width drift.
 * - `[E-RULE-0202 | Tryte5 TrapParityCrc (251)]`: `Rollback` on bounded taxonomy quota drift.
 * - `[E-RULE-0203 | Tryte5 NullSentinel (255)]`: `Rollback` on empty required policy list.
 * - `[E-RULE-0204 | Tryte5 Halt (243)]`: `Halt` when [`builtin_self_audit`] fails closed.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn builtin_triad_gate(rules: Option<&RuleSet>) -> BuiltinStatus {                                                // | || [A.3] FN_TG     ||
    if builtin_self_audit().is_err() {                                                                               // | || [A.3] TG_SA     ||
        return BuiltinStatus::Halt;                                                                                  // | || [A.3] TG_HALT   ||
    }                                                                                                                // | || [A.3] TG_SAE    ||
    match rules {                                                                                                    // | || [A.3] TG_M      ||
        Some(r) => eval_builtin_status(r).0,                                                                         // | || [A.3] TG_SOME   ||
        None => BuiltinStatus::Proceed,                                                                              // | || [A.3] TG_NONE   ||
    }                                                                                                              // ==| || [A.3] TG_ME     ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Rung-4B Builtin Signal Semantics                    | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=20B_16B_seals@R20 | A.2=builtin_self_audit@R10 | A.3=triad_gate@R15 | A.4=unit_suite@R5          | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Four-Section Inline Builtin Unit Suite | Z=0 UNIT_TESTS ]-------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Runs 4 inline tests covering defaults, drift detection, taxonomy quotas & Proof Sheet PODs.         | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms `E-RULE-0201..0204` trigger accurately on tampered rulesets and release `0x02` cleanly.    | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]`; zero disk I/O and zero upward imports.                      | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Inline Builtin Unit Tests ([STD]) ]--------------------------------------------------- | || [A.4.1] UNIT_MOD||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] CLIPPY    ||
mod tests {                                                                                                          // | || [A.4] MOD_OPEN  ||
    use super::*;                                                                                                    // | || [A.4] USE_SUPER ||
    /**
     * Sec 1 (`Always Pass`): verifies `RuleSet::builtin_rev5()`, `Default` parity, and helpers.
     *
     * Traceability: Block 3 `[B.1]` `owned_str_vec`, `[B.2]` `RuleSet::builtin_rev5`, `[B.3]`
     * `eval_builtin_status`.
     *
     * # Arguments
     * None.
     *
     * # Returns
     * `()` after asserting `Default` equality, helper conversion, and `BuiltinStatus::Proceed`.
     *
     * # Panics & Invariants
     * Panics only on test assertion failure if compiled Rev-5 defaults or helper vectors drift.
     *
     * # Diagnostic & DAR Codes
     * - `[T-RULE-0200 | Tryte5 Proceed (246)]`: Verified baseline returns `(Proceed, None)`.
     */                                                                                                              // | || [A.4] T1_DOC    ||
    #[test]                                                                                                          // | || [A.4] T1_ATTR   ||
    fn test_builtin_sec1_always_pass_defaults_and_helper() {                                                         // | || [A.4] SEC1_PASS ||
        let base = RuleSet::builtin_rev5();                                                                          // | || [A.4] T1_BASE   ||
        assert_eq!(base, RuleSet::default());                                                                        // | || [A.4] T1_DEF    ||
        assert_eq!(owned_str_vec(&["c11", "c23"]), vec!["c11", "c23"]);                                              // | || [A.4] T1_VEC    ||
        assert_eq!(eval_builtin_status(&base), (BuiltinStatus::Proceed, None));                                      // | || [A.4] T1_EVAL   ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Sec 2 (`Never Fail`): verifies ruler, empty-list, and taxonomy drift trigger DAR codes.
     *
     * Traceability: Block 3 `[B.3]` `eval_builtin_status` and Block 4 `[A.5]` proof sheet.
     *
     * # Arguments
     * None.
     *
     * # Returns
     * `()` after asserting `Rollback` with `E-RULE-0201..0203` and withheld baton `0`.
     *
     * # Panics & Invariants
     * Panics only on test assertion failure if tampered rulesets pass or return wrong subcodes.
     *
     * # Diagnostic & DAR Codes
     * - `[E-RULE-0201 | Tryte5 TrapBounds (249)]`: Verified on mutated `tablet_pillar_col`.
     * - `[E-RULE-0202 | Tryte5 TrapParityCrc (251)]`: Verified on popped `audit_domain_tags`.
     * - `[E-RULE-0203 | Tryte5 NullSentinel (255)]`: Verified on cleared `c_standards` list.
     */                                                                                                              // | || [A.4] T2_DOC    ||
    #[test]                                                                                                          // | || [A.4] T2_ATTR   ||
    fn test_builtin_sec2_never_fail_rejects_ruler_list_and_taxonomy_drift() {                                        // | || [A.4] SEC2_FAIL ||
        let mut bad_r = RuleSet::builtin_rev5();                                                                     // | || [A.4] T2_R0     ||
        bad_r.tablet_pillar_col = 70;                                                                                // | || [A.4] T2_R1     ||
        let exp_r = (BuiltinStatus::Rollback, Some(DIAG_RULE_BUILTIN_RULER_DRIFT));                                  // | || [A.4] T2_R2A    ||
        assert_eq!(eval_builtin_status(&bad_r), exp_r);                                                              // | || [A.4] T2_R2     ||
        let mut bad_e = RuleSet::builtin_rev5();                                                                     // | || [A.4] T2_E0     ||
        bad_e.c_standards.clear();                                                                                   // | || [A.4] T2_E1     ||
        let exp_e = (BuiltinStatus::Rollback, Some(DIAG_RULE_BUILTIN_EMPTY_LIST));                                   // | || [A.4] T2_E2A    ||
        assert_eq!(eval_builtin_status(&bad_e), exp_e);                                                              // | || [A.4] T2_E2     ||
        let mut bad_t = RuleSet::builtin_rev5();                                                                     // | || [A.4] T2_T0     ||
        bad_t.audit_domain_tags.pop();                                                                               // | || [A.4] T2_T1     ||
        let exp_t = (BuiltinStatus::Rollback, Some(DIAG_RULE_BUILTIN_TAXONOMY_DRIFT));                               // | || [A.4] T2_T2A    ||
        assert_eq!(eval_builtin_status(&bad_t), exp_t);                                                              // | || [A.4] T2_T2     ||
        let ps_bad = builtin_proof_sheet(Some(&bad_t));                                                              // | || [A.4] T2_PSB    ||
        assert_eq!(ps_bad.earned_baton, 0);                                                                          // | || [A.4] T2_PS0    ||
        assert_eq!(ps_bad.escalation_code, 202);                                                                     // | || [A.4] T2_PSC    ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Sec 3 (`Invariants`): verifies exact Rev-5 bounded taxonomy counts across all 5 registries.
     *
     * Traceability: Block 2 `[O.3]` quota constants and Block 3 `[B.2]` `RuleSet::builtin_rev5`.
     *
     * # Arguments
     * None.
     *
     * # Returns
     * `()` after asserting `36` domains, `32` audit keys, `30` body/closing keys, `24` open keys.
     *
     * # Panics & Invariants
     * Panics only on test assertion failure if any Rev-5 contract key registry count shifts.
     *
     * # Diagnostic & DAR Codes
     * - `[T-RULE-0200 | Tryte5 Proceed (246)]`: Exact taxonomy lengths uphold Rev-5 baseline.
     * - `[E-RULE-0202 | Tryte5 TrapParityCrc (251)]`: Guards against silent taxonomy drift.
     */                                                                                                              // | || [A.4] T3_DOC    ||
    #[test]                                                                                                          // | || [A.4] T3_ATTR   ||
    fn test_builtin_sec3_invariants_all_bounded_counts() {                                                           // | || [A.4] SEC3_INV  ||
        let b = RuleSet::builtin_rev5();                                                                             // | || [A.4] T3_BASE   ||
        assert_eq!(b.audit_domain_tags.len(), 36);                                                                   // | || [A.4] T3_DOM    ||
        assert_eq!(b.audit_contract_keys.len(), 32);                                                                 // | || [A.4] T3_AKEY   ||
        assert_eq!(b.body_contract_keys.len(), 30);                                                                  // | || [A.4] T3_BKEY   ||
        assert_eq!(b.closing_contract_keys.len(), 30);                                                               // | || [A.4] T3_CKEY   ||
        assert_eq!(b.open_posture_keys.len(), 24);                                                                   // | || [A.4] T3_PKEY   ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Sec 4 (`Emergence`): verifies end-to-end Proof Sheet, Flight Card, projectors, and commit.
     *
     * Traceability: Block 4 `[A.2]`/`[A.5]` and Block 5 `[C.1]`/`[C.2]`/`[C.4]` closing ports.
     *
     * # Arguments
     * None.
     *
     * # Returns
     * `()` after asserting `"READY"`, `validity == 1`, `0x02` baton relay, and `Ok(0x02)` commit.
     *
     * # Panics & Invariants
     * Panics only on test assertion failure if end-to-end Rung-4B baton synthesis regresses.
     *
     * # Diagnostic & DAR Codes
     * - `[T-RULE-0200 | Tryte5 Proceed (246)]`: Verified full `CLEAR:PROCEED` and `0x02` commit.
     */                                                                                                              // | || [A.4] T4_DOC    ||
    #[test]                                                                                                          // | || [A.4] T4_ATTR   ||
    fn test_builtin_sec4_emergence_proof_sheet_and_commit_gate() {                                                   // | || [A.4] SEC4_EMER ||
        let base = RuleSet::builtin_rev5();                                                                          // | || [A.4] T4_BASE   ||
        let card = builtin_flight_card(Some(&base));                                                                 // | || [A.4] T4_CARD   ||
        let ps = builtin_proof_sheet(Some(&base));                                                                   // | || [A.4] T4_PS     ||
        assert!(builtin_self_audit().is_ok());                                                                       // | || [A.4] T4_SA     ||
        assert!(is_builtin_ready() && builtin_status() == "READY");                                                  // | || [A.4] T4_RDY    ||
        assert_eq!(ps.validity, 1);                                                                                  // | || [A.4] T4_VAL    ||
        assert_eq!(ps.earned_baton >> 16, BUILTIN_BATON_BIT);                                                        // | || [A.4] T4_BTN    ||
        assert_eq!(project_builtin_rail_label(&card), "CLEAR:PROCEED");                                              // | || [A.4] T4_RAIL   ||
        assert!(can_commit_builtin_card(&card));                                                                     // | || [A.4] T4_CAN    ||
        assert_eq!(commit_builtin_ruleset(&base), Ok(BUILTIN_BATON_BIT));                                            // | || [A.4] T4_CMT    ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Builtin Proof Sheet Synthesizer (1x Evaluation) | Z=0 PROOF SYNTHESIS ]-------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `BuiltinProofSheet` once (`1x`), interlocking on `ERROR_SEALED` & `SCHEMA_SEALED`.  | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Releases `BUILTIN_BATON_BIT = 0x02` upward to `src/rules/mod.rs` strictly on verified baselines.    | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates Sec 1..4 in one pass; withholds `earned_baton == 0` with `201..=204` on any drift.        | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Builtin Proof Sheet Synthesizer ([STD]) ]-------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: Section Verdicts, Executable `builtin_proof_sheet` & 0x02 Relay ] - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates all four proof sections once (`1x`) and synthesizes [`BuiltinProofSheet`].
 *
 * # Arguments
 * - `rules`: Optional [`RuleSet`] evaluated against ruler and taxonomy invariants (`None` relies
 *   on [`builtin_self_audit`] over the compiled Rev-5 baseline).
 *
 * # Returns
 * A fixed 16-byte `#[repr(C)]` [`BuiltinProofSheet`] carrying `earned_baton` (`0x02 << 16 | ...`
 * strictly when `validity > 0` and `t4_verdict >= 0`), `criteria_mask`, `escalation_code`, and
 * per-section verdicts.
 *
 * # Panics & Invariants
 * Never panics. Interlocks downward on `ERROR_SEALED == 1` and `SCHEMA_SEALED == 1` via Sec 1;
 * withholds `earned_baton = 0` on any drift or self-audit failure.
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0200 | Tryte5 Proceed (246)]`: `escalation_code == 0` with `0x02` baton earned.
 * - `[E-RULE-0201 | Tryte5 TrapBounds (249)]`: `escalation_code == 201` on ruler width drift.
 * - `[E-RULE-0202 | Tryte5 TrapParityCrc (251)]`: `escalation_code == 202` on taxonomy drift.
 * - `[E-RULE-0203 | Tryte5 NullSentinel (255)]`: `escalation_code == 203` on empty list.
 * - `[E-RULE-0204 | Tryte5 Halt (243)]`: `escalation_code == 204` on self-audit or pin trip.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn builtin_proof_sheet(rules: Option<&RuleSet>) -> BuiltinProofSheet {                                           // | || [A.5] FN_PS     ||
    let sec1: i8 = if builtin_static_proof() { 1 } else { -2 };                                                      // | || [A.5] PS_S1     ||
    let sec2: i8 = if builtin_self_audit().is_ok() { 1 } else { -2 };                                                // | || [A.5] PS_S2     ||
    let (s3_stat, diag) = match rules {                                                                              // | || [A.5] PS_S3A    ||
        Some(r) if sec1 > 0 && sec2 > 0 => eval_builtin_status(r),                                                   // | || [A.5] PS_S3B    ||
        None if sec1 > 0 && sec2 > 0 => (BuiltinStatus::Proceed, None),                                              // | || [A.5] PS_S3C    ||
        _ => (BuiltinStatus::Halt, Some(DIAG_RULE_BUILTIN_SELF_AUDIT)),                                              // | || [A.5] PS_S3D    ||
    };                                                                                                               // | || [A.5] PS_S3E    ||
    let sec3: i8 = s3_stat as i8;                                                                                    // | || [A.5] PS_S3V    ||
    let sec4: i8 = if sec1 > 0 && sec2 > 0 && sec3 >= 0 { 1 } else { sec3 };                                         // | || [A.5] PS_S4     ||
    let mut mask: u16 = 0;                                                                                           // | || [A.5] PS_M0     ||
    if sec1 >= 0 { mask |= 0x0001; }                                                                                 // | || [A.5] PS_M1     ||
    if sec2 >= 0 { mask |= 0x0002; }                                                                                 // | || [A.5] PS_M2     ||
    if sec3 >= 0 { mask |= 0x0004; }                                                                                 // | || [A.5] PS_M3     ||
    if sec4 >= 0 { mask |= 0x0008; }                                                                                 // | || [A.5] PS_M4     ||
    let mut t4 = sec1;                                                                                               // | || [A.5] PS_T0     ||
    if sec2 < t4 { t4 = sec2; }                                                                                      // | || [A.5] PS_T1     ||
    if sec3 < t4 { t4 = sec3; }                                                                                      // | || [A.5] PS_T2     ||
    if sec4 < t4 { t4 = sec4; }                                                                                      // | || [A.5] PS_T3     ||
    let validity: i8 = if mask == 0x000F && t4 >= 0 {                                                                // | || [A.5] PS_V1     ||
        1                                                                                                            // | || [A.5] PS_V2     ||
    } else if mask == 0x000F {                                                                                       // | || [A.5] PS_V3     ||
        -2                                                                                                           // | || [A.5] PS_V4     ||
    } else {                                                                                                         // | || [A.5] PS_V5     ||
        -1                                                                                                           // | || [A.5] PS_V6     ||
    };                                                                                                               // | || [A.5] PS_VE     ||
    let soundness: i8 = if validity == 1 && t4 == 1 {                                                                // | || [A.5] PS_N1     ||
        1                                                                                                            // | || [A.5] PS_N2     ||
    } else if validity == 1 && t4 == 0 {                                                                             // | || [A.5] PS_N3     ||
        0                                                                                                            // | || [A.5] PS_N4     ||
    } else {                                                                                                         // | || [A.5] PS_N5     ||
        -1                                                                                                           // | || [A.5] PS_N6     ||
    };                                                                                                               // | || [A.5] PS_NE     ||
    let escalation_code: u16 = if validity > 0 && t4 >= 0 {                                                          // | || [A.5] PS_E0     ||
        0                                                                                                            // | || [A.5] PS_E1     ||
    } else if let Some(code) = diag {                                                                                // | || [A.5] PS_E2     ||
        code.subcode                                                                                                 // | || [A.5] PS_E3     ||
    } else {                                                                                                         // | || [A.5] PS_E4     ||
        DIAG_RULE_BUILTIN_SELF_AUDIT.subcode                                                                         // | || [A.5] PS_E5     ||
    };                                                                                                               // | || [A.5] PS_EE     ||
    let earned_baton: u32 = if validity > 0 && t4 >= 0 {                                                             // | || [A.5] PS_B0     ||
        (BUILTIN_BATON_BIT << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                                    // ==| || [A.5] PS_B1     ||
    } else {                                                                                                         // | || [A.5] PS_B2     ||
        0                                                                                                            // | || [A.5] PS_B3     ||
    };                                                                                                               // | || [A.5] PS_BE     ||
    BuiltinProofSheet {                                                                                              // | || [A.5] PS_LIT    ||
        earned_baton,                                                                                                // | || [A.5] PS_LB     ||
        criteria_mask: mask,                                                                                         // | || [A.5] PS_LM     ||
        escalation_code,                                                                                             // | || [A.5] PS_LE     ||
        sec1_verify: sec1,                                                                                           // | || [A.5] PS_L1     ||
        sec2_validate: sec2,                                                                                         // | || [A.5] PS_L2     ||
        sec3_triad: sec3,                                                                                            // | || [A.5] PS_L3     ||
        sec4_emerge: sec4,                                                                                           // | || [A.5] PS_L4     ||
        validity,                                                                                                    // | || [A.5] PS_LV     ||
        soundness,                                                                                                   // | || [A.5] PS_LS     ||
        t4_verdict: t4,                                                                                              // | || [A.5] PS_LT     ||
        reserved: 0,                                                                                                 // | || [A.5] PS_LP0    ||
    }                                                                                                                // | || [A.5] PS_END    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Proves the compiled offline fallback rulebook has zero missing domains or bad rulers.  : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs 7 compile-time calipers, `builtin_self_audit`, Signal Triad, DAR_MAP,      : || [A.6] INTERMED  ||
// ||   :   4-section inline tests, and `builtin_proof_sheet` checking every Rev-5 bounded taxonomy quota in one pass.  : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-4B (`0x02`) DAR bench interlocking on `SCHEMA_SEALED` (`0x01`),    : || [A.6] ENGINE    ||
// ||   :   releasing `BUILTIN_BATON_BIT` upward to `rules/mod.rs` strictly when `validity > 0` and `t4_verdict >= 0`.  : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=rust_audit.lib | archetype=rust_lib_qa | domain=rules | subsystems=3                    : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=7 | self_audit=true             : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ unit_tests=4 | four_sections=true | live_assertions=true | proof_sheet=true | dar_table=true : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ dar_cell=true | signal_triad=true | t4_tripwires=true | bounds_checked=true                  : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ non_destructive=true | no_leak=true | audience=tri | schema_tier=standard                    : || [A.6] CONTR_5   ||
// ||   : @audit_contract+ subsections=5 | groups=5                                                                     : || [A.6] CONTR_6   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=rust_closing.lib | role=library_module | AUDIT --> CLOSING) | Z=0 OUTPUT PORT ]---+ || [C.0] INDEX     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Builtin Card  : Sandwich `builtin_flight_card`, `is_builtin_ready` & status.        | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] Projectors    : Double-Rail, Tryte5 & DiagTag projectors + 4 safe-stop exits.       | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Module Seal   : `BUILTIN_MODULE_ID`, `BUILTIN_SEALED` baton & A.5 Proof ref.        | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate   : `can_commit_builtin_card`, `commit_builtin_ruleset` & contract.     | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rd: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.         | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Builtin Flight Card & Readiness Probes | Z=0 EXEC ]----------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `builtin_proof_sheet` once (`1x`), populates 20B `BuiltinFlightCard` & readiness.      | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Exposes one O(1) readiness handshake for sibling loaders and `src/rules/mod.rs`.                    | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `builtin_flight_card`, `is_builtin_ready`, and `builtin_status` delegate cleanly to Block 4.        | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Builtin Flight Card & Non-Panicking Readiness Port ([MIN/REQ]) ]----------------------------------- | || [C.1.1] EXEC    ||
// || | - - [ Group C.1.1.a: 20B Flight Card Synthesis & Readiness Probes ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Populates a 20-byte stack [`BuiltinFlightCard`] by running [`builtin_proof_sheet`] once (`1x`).
 *
 * # Arguments
 * - `rules`: Optional [`RuleSet`] reference evaluated once to capture domain and audit key counts.
 *
 * # Returns
 * A fixed 20-byte `#[repr(C)]` [`BuiltinFlightCard`] carrying Rev 5, `BUILTIN_BATON_BIT` (`0x02`)
 * when earned, taxonomy counts, rails, and projected Tryte5 sentinel trunk.
 *
 * # Panics & Invariants
 * Never panics. Delegates evaluation strictly once (`1x`) to Block 4 [`builtin_proof_sheet`].
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0200 | Tryte5 Proceed (246)]`: Compiled Rev-5 baseline clear (`0x02` earned).
 * - `[I-RULE-0200 | Tryte5 Await (245)]`: Offline fallback standby held calmly (`0x02` held).
 * - `[E-RULE-0201 | Tryte5 TrapBounds (249)]`: Ruler column drift (`subcode = 201`).
 * - `[E-RULE-0202 | Tryte5 TrapParityCrc (251)]`: Bounded taxonomy count drift (`subcode = 202`).
 * - `[E-RULE-0203 | Tryte5 NullSentinel (255)]`: Required policy list empty (`subcode = 203`).
 * - `[E-RULE-0204 | Tryte5 Halt (243)]`: Rev pin or self-audit trip (`subcode = 204`).
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn builtin_flight_card(rules: Option<&RuleSet>) -> BuiltinFlightCard {                                           // | || [C.1] FN_FC     ||
    let ps = builtin_proof_sheet(rules);                                                                             // | || [C.1] FC_PS     ||
    let (doms, akeys) = match rules {                                                                                // | || [C.1] FC_M0     ||
        Some(r) => (r.audit_domain_tags.len() as u32, r.audit_contract_keys.len() as u32),                           // | || [C.1] FC_M1     ||
        None => (BUILTIN_EXPECTED_DOMAIN_TAGS as u32, 32),                                                           // | || [C.1] FC_M2     ||
    };                                                                                                               // | || [C.1] FC_ME     ||
    let trunk = match ps.escalation_code {                                                                           // | || [C.1] FC_T0     ||
        0 if ps.t4_verdict == 1 => Tryte5Trunk::Proceed as u8,                                                       // | || [C.1] FC_T1     ||
        0 => Tryte5Trunk::Await as u8,                                                                               // | || [C.1] FC_T2     ||
        201 => Tryte5Trunk::TrapBounds as u8,                                                                        // | || [C.1] FC_T3     ||
        202 => Tryte5Trunk::TrapParityCrc as u8,                                                                     // | || [C.1] FC_T4     ||
        203 => Tryte5Trunk::NullSentinel as u8,                                                                      // | || [C.1] FC_T5     ||
        _ => Tryte5Trunk::Halt as u8,                                                                                // | || [C.1] FC_T6     ||
    };                                                                                                               // | || [C.1] FC_TE     ||
    BuiltinFlightCard {                                                                                              // | || [C.1] FC_LIT    ||
        interface_rev: BUILTIN_RULES_REV,                                                                            // | || [C.1] FC_REV    ||
        baton_bit: if ps.earned_baton != 0 { BUILTIN_BATON_BIT } else { 0 },                                         // | || [C.1] FC_BTN    ||
        domain_tag_count: doms,                                                                                      // | || [C.1] FC_DOMS   ||
        audit_key_count: akeys,                                                                                      // | || [C.1] FC_AKEYS  ||
        macro_cpi: ps.sec2_validate,                                                                                 // | || [C.1] FC_MC     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_MS     ||
        tryte5_trunk: trunk,                                                                                         // | || [C.1] FC_TRK    ||
        reserved: 0,                                                                                                 // | || [C.1] FC_PAD    ||
    }                                                                                                                // | || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Reports whether `rules::builtin` passes [`builtin_self_audit`] cleanly.
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `true` when [`builtin_self_audit`] returns `Ok(())`; `false` on any self-audit failure.
 *
 * # Panics & Invariants
 * Never panics. Non-destructive in-memory probe with zero filesystem I/O.
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0200 | Tryte5 Proceed (246)]`: `true` when Rung-4B builtin self-audit clears.
 * - `[E-RULE-0204 | Tryte5 Halt (243)]`: `false` when compiled defaults or pins drift.
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_builtin_ready() -> bool {                                                                                  // | || [C.1] FN_RDY    ||
    builtin_self_audit().is_ok()                                                                                     // | || [C.1] RDY_B     ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/**
 * Returns a human-readable readiness label for Rung-4B builtin diagnostics.
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `"READY"` when [`is_builtin_ready`] returns `true`, otherwise `"UNAVAILABLE"`.
 *
 * # Panics & Invariants
 * Never panics. Allocates zero heap memory and returns a static string slice.
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0200 | Tryte5 Proceed (246)]`: `"READY"` when Rung-4B builtin leaf is operational.
 * - `[E-RULE-0204 | Tryte5 Halt (243)]`: `"UNAVAILABLE"` when self-audit fails closed.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn builtin_status() -> &'static str {                                                                            // | || [C.1] FN_STS    ||
    if is_builtin_ready() { "READY" } else { "UNAVAILABLE" }                                                         // | || [C.1] STS_B     ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Live Builtin Projectors | Z=0 PROJECT ]----------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `BuiltinFlightCard` onto 4 exits, Double-Rail posture, Tryte5 trunk & `E-RULE-020*` tag.   | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe stopping pinpoints exact compiled default drift before releasing baton `0x02` upward.          | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Const projectors walk `Closing <-- Audit <-- Body` onto rails, Tryte5 & `E-RULE-020*` tags.         | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exits & Projection Functions ([MIN/REQ]) ]--------------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits, Double-Rail Label, Tryte5 & DiagTag ] - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Compiled Rev-5 rulers & bounded taxonomy counts exact -> `T-RULE-0200` )            | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Compiled offline standby active cleanly -> `I-RULE-0200` )                          | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Ruler, empty list, or taxonomy drift -> `E-RULE-0201..0203` -> Closing <-- Audit )  | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Rev pin or self-audit trip -> `E-RULE-0204`, fail-closed halt )                     | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects a [`BuiltinFlightCard`] onto its Double-Rail `Macro CPI- : Micro -SI` posture label.
 *
 * # Arguments
 * - `card`: Reference to a 20-byte [`BuiltinFlightCard`] synthesized by [`builtin_flight_card`].
 *
 * # Returns
 * One of `"TRIP:HALT"`, `"THROW:ROLLBACK"`, `"CLEAR:AWAIT"`, or `"CLEAR:PROCEED"`.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics. Checks fail-closed halt states before rollback, await, proceed.
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0200 | Tryte5 Proceed (246)]`: `"CLEAR:PROCEED"` when compiled defaults clear.
 * - `[I-RULE-0200 | Tryte5 Await (245)]`: `"CLEAR:AWAIT"` when standby baseline rests calmly.
 * - `[E-RULE-0201..0203 | Tryte5 Rollback (244)]`: `"THROW:ROLLBACK"` on ruler/taxonomy drift.
 * - `[E-RULE-0204 | Tryte5 Halt (243)]`: `"TRIP:HALT"` on self-audit or revision pin failure.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_builtin_rail_label(card: &BuiltinFlightCard) -> &'static str {                                  // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= (BuiltinStatus::Halt as i8) {                                         // | || [C.2] PRL_H     ||
        "TRIP:HALT"                                                                                                  // | || [C.2] PRL_HR    ||
    } else if card.micro_si == (BuiltinStatus::Rollback as i8) {                                                     // | || [C.2] PRL_R     ||
        "THROW:ROLLBACK"                                                                                             // | || [C.2] PRL_RR    ||
    } else if card.micro_si == (BuiltinStatus::Await as i8) {                                                        // | || [C.2] PRL_A     ||
        "CLEAR:AWAIT"                                                                                                // | || [C.2] PRL_AR    ||
    } else {                                                                                                         // | || [C.2] PRL_P     ||
        "CLEAR:PROCEED"                                                                                            // ==| || [C.2] PRL_PR    ||
    }                                                                                                                // | || [C.2] PRL_END   ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Projects a [`BuiltinFlightCard`] onto its Tryte5 sentinel trunk byte (`243..=255`).
 *
 * # Arguments
 * - `card`: Reference to a 20-byte [`BuiltinFlightCard`] produced by Rung-4B closing probes.
 *
 * # Returns
 * The raw `u8` Tryte5 trunk value stored in `card.tryte5_trunk` (`243..=255`).
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics and performs zero side effects.
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0200 | Tryte5 Proceed (246)]`: `246` on verified compiled Rev-5 defaults.
 * - `[I-RULE-0200 | Tryte5 Await (245)]`: `245` on standby offline posture.
 * - `[E-RULE-0201..0204 | Tryte5 243..=255]`: Fault trunk matching ruler, taxonomy, list, or halt.
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_builtin_tryte5(card: &BuiltinFlightCard) -> u8 {                                                // | || [C.2] FN_PT5    ||
    card.tryte5_trunk                                                                                              // ==| || [C.2] PT5_RET   ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
/**
 * Projects a [`BuiltinFlightCard`] onto its canonical Rung-4B diagnostic tag string.
 *
 * # Arguments
 * - `card`: Reference to a 20-byte [`BuiltinFlightCard`] carrying rails and Tryte5 trunk.
 *
 * # Returns
 * A static tag string among `"E-RULE-0204"`, `"E-RULE-0201"`, `"E-RULE-0202"`, `"E-RULE-0203"`,
 * `"I-RULE-0200"`, or `"T-RULE-0200"`.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics. Prioritizes fail-closed halt (`E-RULE-0204`) before fault trunks.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0204 | Tryte5 Halt (243)]`: Returned when macro rail `<= 0` or micro rail `<= Halt`.
 * - `[E-RULE-0201 | Tryte5 TrapBounds (249)]`: Returned on ruler column drift.
 * - `[E-RULE-0202 | Tryte5 TrapParityCrc (251)]`: Returned on bounded taxonomy quota drift.
 * - `[E-RULE-0203 | Tryte5 NullSentinel (255)]`: Returned on empty required policy list.
 * - `[I-RULE-0200 | Tryte5 Await (245)]`: Returned on calm standby posture.
 * - `[T-RULE-0200 | Tryte5 Proceed (246)]`: Returned when compiled Rev-5 baseline clears.
 */                                                                                                                  // | || [C.2] DOC_PDT   ||
#[must_use]                                                                                                          // | || [C.2] MU_PDT    ||
pub const fn project_builtin_diag_tag(card: &BuiltinFlightCard) -> &'static str {                                    // | || [C.2] FN_PDT    ||
    if card.macro_cpi <= 0 || card.micro_si <= (BuiltinStatus::Halt as i8) {                                         // | || [C.2] PDT_H0    ||
        "E-RULE-0204"                                                                                                // | || [C.2] PDT_H1    ||
    } else if card.tryte5_trunk == (Tryte5Trunk::TrapBounds as u8) {                                                 // | || [C.2] PDT_B0    ||
        "E-RULE-0201"                                                                                                // | || [C.2] PDT_B1    ||
    } else if card.tryte5_trunk == (Tryte5Trunk::TrapParityCrc as u8) {                                              // | || [C.2] PDT_P0    ||
        "E-RULE-0202"                                                                                                // | || [C.2] PDT_P1    ||
    } else if card.tryte5_trunk == (Tryte5Trunk::NullSentinel as u8) {                                               // | || [C.2] PDT_N0    ||
        "E-RULE-0203"                                                                                                // | || [C.2] PDT_N1    ||
    } else if card.micro_si == (BuiltinStatus::Await as i8) {                                                        // | || [C.2] PDT_A0    ||
        "I-RULE-0200"                                                                                                // | || [C.2] PDT_A1    ||
    } else {                                                                                                         // | || [C.2] PDT_OK0   ||
        "T-RULE-0200"                                                                                              // ==| || [C.2] PDT_OK1   ||
    }                                                                                                                // | || [C.2] PDT_END   ||
}                                                                                                                    // | || [C.2] FN_PDTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Identity Seal & Earned Joint Baton | Z=0 RECORD ]-----------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Locks `BUILTIN_MODULE_ID` and compile-time `BUILTIN_SEALED` baton (`1`) for `rules/mod.rs`.         | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Lets `rules/mod.rs` verify Rung-4B in O(1) without redundant re-climbs.                             | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Public const module ID and seal flag bound directly to Block 4 `A.5` Proof Sheet discipline.        | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Identity & O(1) Seal Flag ([STD]) ]--------------------------------------------------------- | || [C.3.1] RECORD  ||
// || | - - [ Group C.3.1.a: Identity Seal, Earned Flag & Proof Sheet Anchor ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
/**
 * Canonical dot-separated module identity for `rules::builtin`.
 *
 * # Value & Invariants
 * Fixed to `"omnicode.track7.validator.omnicheck.rules.builtin"` matching Block 1 `@id`.
 * Never empty; bound at compile time to Block 5 `[C.3]` identity sealing.
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0200 | Tryte5 Proceed (246)]`: Stable telemetry identifier for Rung-4B builtin logs.
 */                                                                                                                  // | || [C.3] DOC_ID    ||
pub const BUILTIN_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.rules.builtin";                           // ==| || [C.3] SEAL_ID   ||
/**
 * O(1) earned joint seal flag proving Rung-4B `rules::builtin` cleared Option A gates (`1`).
 *
 * # Value & Invariants
 * Compile-time constant `1u32` verified by `rules/mod.rs` and sibling Rung-4 leaves to confirm
 * Rung-4B closure in O(1) without redundant re-climbs.
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0200 | Tryte5 Proceed (246)]`: `1` certifies Rung-4B `0x02` joint seal is active.
 * - `[E-RULE-0004 | Tryte5 Halt (243)]`: Hub compile-time caliper fails if this seal is not `1`.
 */                                                                                                                  // | || [C.3] DOC_SL    ||
pub const BUILTIN_SEALED: u32 = 1;                                                                                 // ==| || [C.3] SEALED=1  ||
// || | proof_sheet_ref : Block 4 A.5 `builtin_proof_sheet` (16B POD; earned_baton >> 16 == BUILTIN_BATON_BIT = 0x02)   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Builtin Commit Gate & Closing Contract | Z=0 COMMIT ]----------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces `can_commit_builtin_card` and `commit_builtin_ruleset` strictly on non-faulted cards.      | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Prevents any drifted fallback table from earning the Rung-4B `0x02` baton silently.                 | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Validates card revision, baton bit, and T4 polarity before releasing `BUILTIN_BATON_BIT`.           | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Atomic Builtin Commit Predicates & Contract ([STD]) ]---------------------------------------------- | || [C.4.1] COMMIT  ||
// || | - - [ Group C.4.1.a: Non-Faulted Baton Commit & Closing Contract ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Verifies whether `card` satisfies the Rung-4B Commit Law before releasing `0x02`.
 *
 * # Arguments
 * - `card`: Reference to a 20-byte [`BuiltinFlightCard`] under commit evaluation.
 *
 * # Returns
 * `true` strictly when `interface_rev == BUILTIN_RULES_REV`, `baton_bit == BUILTIN_BATON_BIT`,
 * `macro_cpi > 0`, and `micro_si >= 0`; otherwise `false`.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics. Refuses both `-1:ROLLBACK` and `NULL:HALT` cards fail-closed.
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0200 | Tryte5 Proceed (246)]`: `true` on `+1:PROCEED` (`micro_si == 1`).
 * - `[I-RULE-0200 | Tryte5 Await (245)]`: `true` on calm `0:AWAIT` (`micro_si == 0`).
 * - `[E-RULE-0201..0204 | Tryte5 243..=255]`: `false` on any rollback or halt card.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_builtin_card(card: &BuiltinFlightCard) -> bool {                                             // | || [C.4] FN_CAN    ||
    card.interface_rev == BUILTIN_RULES_REV                                                                          // | || [C.4] CAN_1     ||
        && card.baton_bit == BUILTIN_BATON_BIT                                                                       // | || [C.4] CAN_2     ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_3     ||
        && card.micro_si >= 0                                                                                      // ==| || [C.4] CAN_4     ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Evaluates `rules` and commits `BUILTIN_BATON_BIT` (`0x02`) strictly when the card clears.
 *
 * # Arguments
 * - `rules`: Reference to the [`RuleSet`] under compiled Rev-5 ruler and taxonomy commit checks.
 *
 * # Returns
 * `Ok(BUILTIN_BATON_BIT)` (`0x02`) when [`can_commit_builtin_card`] returns `true`.
 *
 * # Errors
 * Returns `Err(&'static str)` carrying the canonical `E-RULE-0201..0204` tag string from
 * [`project_builtin_diag_tag`] whenever the commit gate blocks.
 *
 * # Panics & Invariants
 * Never panics. Synthesizes a fresh [`BuiltinFlightCard`] via [`builtin_flight_card`].
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0200 | Tryte5 Proceed (246)]`: `Ok(0x02)` when Rev-5 defaults and taxonomy hold.
 * - `[E-RULE-0201..0203 | Tryte5 249..=255]`: Ruler, taxonomy, or list drift blocks commit.
 * - `[E-RULE-0204 | Tryte5 Halt (243)]`: Self-audit trip blocks commit fail-closed.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub fn commit_builtin_ruleset(rules: &RuleSet) -> Result<u32, &'static str> {                                        // | || [C.4] FN_CMT    ||
    let card = builtin_flight_card(Some(rules));                                                                     // | || [C.4] CMT_C     ||
    if can_commit_builtin_card(&card) {                                                                              // | || [C.4] CMT_IF    ||
        Ok(card.baton_bit)                                                                                           // | || [C.4] CMT_OK    ||
    } else {                                                                                                         // | || [C.4] CMT_EL    ||
        Err(project_builtin_diag_tag(&card))                                                                         // | || [C.4] CMT_ERR   ||
    }                                                                                                                // | || [C.4] CMT_END   ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL back to Block 1 ruler.      | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.lib | archetype=rust_closing_port | role=library_module                    | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=fn_exec | flight_card=true | readiness_probe=true | module_id=true                 | || [C.4] CONTR_2   ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                | || [C.4] CONTR_5   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, Four Voices & Triadic 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Guarantees offline fallback defaults stay true whenever `validator/rules/` is absent.  : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Ties `RuleSet::builtin_rev5`, `Default`, taxonomy checks, `BuiltinProofSheet`,   : || [C.5] INTERMED  ||
// ||   :   and `commit_builtin_ruleset` behind `BUILTIN_SEALED == 1` (`0x02`) for `src/rules/mod.rs`.                  : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-4B (`0x02`) closure interlocking on `SCHEMA_SEALED` (`0x01`),      : || [C.5] ENGINE    ||
// ||   :   releasing `0x02` upward into Rung-4 (`0x0010`) with zero disk I/O or upward crate dependencies.             : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : All compiled Rev-5 rulers and bounded taxonomy counts verified (`0x02`).   : || [C.5] WIT_P     ||
// ||   : - witness_await    (0:AWAIT)     : Offline fallback standing by cleanly (`I-RULE-0200`).                      : || [C.5] WIT_A     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Reverse walk Closing <-- Audit localizes drift (`E-RULE-0201..0203`).      : || [C.5] WIT_R     ||
// ||   : - witness_halt     (NULL:HALT)   : Revision pin or self-audit trip locks leaf closed (`E-RULE-0204`).         : || [C.5] WIT_H     ||
// ||   : @scripture_third_key Jeremiah 36:6 (open:WEB) [C81.169[+--+0]]                                                : || [C.5] 3RD_KEY   ||
// ||   :   "therefore go you, and read in the scroll, which you have written from my mouth, the words of Yahweh in     : || [C.5] 3RD_TXT   ||
// ||   :    the ears of the people in Yahweh's house on the fast day; and also you shall read them in the ears of all  : || [C.5] 3RD_TXT2  ||
// ||   :    Judah who come out of their cities."                                                                       : || [C.5] 3RD_TXT3  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
