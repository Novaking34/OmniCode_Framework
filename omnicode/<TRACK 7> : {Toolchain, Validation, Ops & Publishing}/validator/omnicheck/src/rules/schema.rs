// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 7 Rung 4A Rules Schema Leaf       | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/rules/schema.rs                                                          | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.rules.schema                                                 | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung 4A - Data-Driven RuleSet & RuleSource Schema Definitions                            | || [M.2] LAYER     ||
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
// || | @role          Host RuleSet, RuleSource & HygieneRulers Implementation Strictly Above Rung 3 Core               | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-4A Schema Leaf)                              | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(1) ruler accessors + O(24) standard metadata tag projection                                    | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=5 blocks | IDEAL=24 meta tags | MAX=143 cols                                | || [EXT] ENVELOPE  ||
// || | @tags          domain:rules class:rust_metadata.lib schema_tier:standard                                        | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: rules/mod.rs | below: error (0x0002), core (0x0008) | peers: builtin..parity             | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Strict downward DAG (`error` & `core::HygieneRulers` only; zero upward auditor edges).        | || [M.6] INVAR 2   ||
// || |                3. Every schema fault maps to `E-RULE-0101..0104` Tryte5 DAR codes and withholds `0` baton.      | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Deuteronomy 4:8                                                                                : || [Z:-1] KJV (0)  ||
// ||   :   "And what nation is there so great, that hath statutes and judgments so righteous as all this law, which I  : || [Z:-1] KJV_TXT  ||
// ||   :    set before you this day?"                                                                                  : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web Romans 2:18                                                                                    : || [Z:-1] WEB (+1) ||
// ||   :   "and know his will, and approve the things that are excellent, being instructed out of the law,"            : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C20.152[0+0++]] (Deuteronomy 4:8) | [C115.43[-00+0]] (Romans 2:18) dual-witness coordinates   : || [Z:-1] ANCHOR   ||
// ||   : @principle     Righteous statutes and clear schemas define every validator ruler before a file is weighed     : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:a679fc10a688c8681eed67b1:f398bed34830c62ec5afe56523c5ab020c2df46d7ec2153a      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Holds the complete blueprint of every measuring tape, column limit, and policy       : || [M.8] HUMAN     ||
// ||   :     switch that `omnicheck` reads from `validator/rules/` before inspecting any file or Track folder.         : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Houses `RuleSource`, `RuleSet`, `all_standard_metadata_tags`, and the          : || [M.8] INTERMED  ||
// ||   :     `impl HygieneRulers for RuleSet` bridge allowing Rung 3 `core.rs` to stay completely cycle-free.          : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Zero-dep Rung-4A (`0x01`) leaf interlocking on sealed `CORE_SEALED`   : || [M.8] ENGINE    ||
// ||   :     and `ERROR_SEALED` in O(1), exposing `20B` Flight Cards, `16B` Proof Sheets & `E-RULE-0101..0104` codes.  : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, bounded Rust ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.      : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Rules Schema Types & Trait Bridge | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Mod Doc | O.2 Firewall | O.3 Pins | O.4 Types & PODs | O.5 Model | O.6 Gate     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Rung-4A Rules Schema Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Zero-dep Rung-4A rules schema, `RuleSource`, `RuleSet` & POD ontology (`O.1..6`). | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc       : Multi-line `/*! ... */` docs mapping `E-RULE-0101..0104` codes.     | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Downward Firewall    : Strictly `std::path::PathBuf`, `crate::error`, and `crate::core`.   | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Immutable Schema Pins: Rev 5, baton `0x01`, `24` meta tags, `5` blocks & diagnostic codes. | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Schema Types & PODs  : `SchemaStatus`, 20B Card, 16B ProofSheet, `RuleSource`, `RuleSet`.  | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Documentation & Rung-4A Diagnostic Charter | Z=0 THRESHOLD ]------------------------------------+ || [O.1] CRATE_DOC ||
// || | DOC: WHAT - Documents Rung-4A `RuleSource`, `RuleSet`, `HygieneRulers` impl, and `E-RULE-0101..0104` codes.     | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps passive schema data structures separate from compiled defaults and disk/format parsers.       | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Uses Option A multi-line docstring window (`/*!` .. ` */` on rail) keeping `cargo doc` clean.       | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Option A Module Rustdoc ([MIN/REQ]) ]------------------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Inner Module Documentation & Rung-4A Diagnostic Map ] - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Rung `4A` (`0x01`) data-driven [`RuleSet`] and [`RuleSource`] schema leaf for `omnicheck::rules`.
 *
 * ### For Everyday Builders & Non-Programmers
 * Defines the blueprint of every validation setting loaded from `validator/rules/` (ruler widths,
 * 5-Block markers, language guardrails, and conformance tier names) in one clean record.
 *
 * ### For Systems Programmers & CPI-SI DAR Agents
 * Stands at Rung `4A` (`0x01` inside `src/rules/`) strictly above sealed Rung `1` (`error`,
 * `0x0002`) and Rung `3` (`core`, `0x0008`), implementing `core::HygieneRulers` for [`RuleSet`]
 * so `src/core.rs` never imports `rules/`.
 *
 * ### Module Diagnostic & DAR Codes
 * - `[E-RULE-0101 | Tryte5 249/0xF9 TrapBounds    | -1:ROLLBACK]`: Invalid or inverted ruler width.
 * - `[E-RULE-0102 | Tryte5 255/0xFF NullSentinel  | -1:ROLLBACK]`: Empty verdict or required block.
 * - `[E-RULE-0103 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Metadata tag count != 24.
 * - `[E-RULE-0104 | Tryte5 243/0xF3 Halt          | NULL:HALT]`: Revision pin or self-audit trip.
 */                                                                                                                  // | || [O.1] MOD_DOC   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Strict Downward-Only Import Firewall | Z=0 FIREWALL ]--------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits strictly `std::path::PathBuf`, Rung-1 `crate::error`, and Rung-3 `crate::core` traits.       | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Preserves strict downward DAG (`error 0x0002 -> core 0x0008 -> rules::schema 0x01`).                | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports confined strictly to `O.2.1` with zero leakage into later blocks.            | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Sealed Downward Crate Bindings ([MIN/REQ]) ]------------------------------------------------------- | || [O.2.1] CORE_FW ||
// || | - - [ Group O.2.1.a: Standard Path, Rung-1 Diagnostic Codes & Rung-3 HygieneRulers ] - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
use std::path::PathBuf;                                                                                              // | || [O.2] USE_PATH  ||
use crate::core::{CORE_SEALED, HygieneRulers};                                                                       // | || [O.2] USE_CORE  ||
use crate::error::{ERROR_SEALED, OmniDiagCode, Tryte5Trunk};                                                       // ==| || [O.2] USE_ERR   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Schema Revision, Baton Bit & Diagnostic Code Pins | Z=0 PINS ]-------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, baton `0x01`, `24` meta tags, `5` blocks & `DIAG_RULE_SCHEMA_*` (`E-RULE-0101..0104`). | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives callers, tests, and DAR tickets single-source numeric constants and Tryte5 diagnostic codes.  | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Verified compile-time in Block 4 `A.1` alongside `ERROR_SEALED == 1` and `CORE_SEALED == 1`.        | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Revision, Baton Bit & Schema Diagnostic Code Constants ([MIN/REQ]) ]------------------------------- | || [O.3.1] ABI_PIN ||
// || | - - [ Group O.3.1.a: Rev 5, Baton 0x01, Structural Quotas & E-RULE-0101..0104 Presets ] - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
/**
 * Rules schema interface revision pin (`Rev 5`).
 *
 * # Value & Invariants
 * - Locked to `5` (`RULES_SCHEMA_REV == 5`) by Block 4 `A.1` compile-time calipers.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0104 | Tryte5 243/0xF3 Halt | NULL:HALT]`: tripped if revision pin drifts.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const RULES_SCHEMA_REV: u32 = 5;                                                                               // ==| || [PIN] REV=5     ||
/**
 * Earned child baton bit assigned to Rung-4A `rules::schema` inside `src/rules/mod.rs` (`0x01`).
 *
 * # Value & Invariants
 * - Single-bit power-of-two mask (`0x01`) aggregated into `RULES_FULL_MASK` (`0x3F`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0104 | Tryte5 243/0xF3 Halt | NULL:HALT]`: tripped on baton bit drift.
 */                                                                                                                  // | || [O.3] DOC_BTN   ||
pub const SCHEMA_BATON_BIT: u32 = 0x01;                                                                            // ==| || [PIN] BATON=01  ||
/**
 * Expected count of canonical Block 1 metadata tag keys across `M.1..M.7` (`24`).
 *
 * # Value & Invariants
 * - Must equal the sum of `meta_m1_id_tags..meta_m7_seal_tags` lengths in every standard `RuleSet`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0103 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: tag count differs from `24`.
 */                                                                                                                  // | || [O.3] DOC_MTG   ||
pub const SCHEMA_EXPECTED_META_TAGS: usize = 24;                                                                     // | || [PIN] TAGS=24   ||
/**
 * Expected count of monotonic structural blocks (`BLOCK 1:`..`BLOCK 5:`, `5`).
 *
 * # Value & Invariants
 * - Must equal `RuleSet::required_blocks.len()` (`5`) on every valid Rev-5 schema.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0102 | Tryte5 255/0xFF NullSentinel | -1:ROLLBACK]`: missing required blocks.
 */                                                                                                                  // | || [O.3] DOC_BLK   ||
pub const SCHEMA_EXPECTED_BLOCKS: usize = 5;                                                                         // | || [PIN] BLKS=5    ||
pub use crate::error::{                                                                                              // | || [O.3] REX_D0    ||
    DIAG_RULE_SCHEMA_BAD_RULER, DIAG_RULE_SCHEMA_EMPTY_VERDICT, DIAG_RULE_SCHEMA_SELF_AUDIT,                         // | || [O.3] REX_D1    ||
    DIAG_RULE_SCHEMA_TAG_DRIFT,                                                                                      // | || [O.3] REX_D2    ||
};                                                                                                                 // ==| || [PIN] E_0104    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Quad-State Status, 20B Card, 16B ProofSheet, RuleSource & RuleSet | Z=0 ONTOLOGY ]---------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `SchemaStatus`, 20B `SchemaFlightCard`, 16B `SchemaProofSheet`, `RuleSource` & `RuleSet`.   | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Grounds every validator rule field alongside deterministic zero-padding POD proof records.          | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - POD sizes (`20B`, `16B`) are statically locked in Block 4 `A.1`; `RuleSet` fields stay 100% intact. | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Status Enum, 20B Flight Card & 16B Proof Sheet PODs ([STD]) ]-------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: SchemaStatus, SchemaFlightCard (20B) & SchemaProofSheet (16B) ] - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/**
 * Quad-state T4 outcome for Rung-4A `rules::schema` validation (`+1/0/-1/-2`).
 *
 * # Variants
 * - `Proceed (1)`: Ruler widths, verdict strings, and 24 standard metadata tags all hold.
 * - `Await (0)`: Schema holds validly with a custom ruler override awaiting confirmation.
 * - `Rollback (-1)`: Violated ruler widths, verdict presence, or standard metadata tag count.
 * - `Halt (-2)`: Revision pin or downward baton invariant tripped fail-closed.
 *
 * # ABI & Memory Layout
 * `#[repr(i8)]` single-byte signed discriminant (`1` byte, align `1`).
 *
 * # Invariants
 * Discriminants map 1:1 onto quad-state T4 polarity (`+1`, `0`, `-1`, `-2`) for monotone meet.
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0100 | Tryte5 Proceed (246)]`: Mapped to `SchemaStatus::Proceed`.
 * - `[I-RULE-0100 | Tryte5 Await (245)]`: Mapped to `SchemaStatus::Await`.
 * - `[E-RULE-0101..0103 | Tryte5 249..=255]`: Mapped to `SchemaStatus::Rollback`.
 * - `[E-RULE-0104 | Tryte5 Halt (243)]`: Mapped to `SchemaStatus::Halt`.
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum SchemaStatus {                                                                                              // | || [O.4] ST_DEF    ||
    /**
     * Schema geometry, verdicts, and 24 metadata tags all verified (`+1:PROCEED`).
     */                                                                                                              // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /**
     * Schema holds validly with a custom ruler override awaiting confirmation (`0:AWAIT`).
     */                                                                                                              // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /**
     * Schema violated ruler width, verdict presence, or tag count (`-1:ROLLBACK`).
     */                                                                                                              // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /**
     * Schema revision pin or downward baton invariant tripped fail-closed (`NULL:HALT`).
     */                                                                                                              // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/**
 * Fixed 20-byte `#[repr(C)]` zero-padding Schema Flight Card POD.
 *
 * # Fields
 * - `interface_rev`: Interface revision pin (`RULES_SCHEMA_REV = 5`).
 * - `baton_bit`: Earned Rung-4A baton bit (`SCHEMA_BATON_BIT = 0x01`, or `0` on failure).
 * - `meta_tag_count`: Observed count of standard Block 1 metadata tags (`24` nominal).
 * - `vault_cols`: Observed Sovereign Vault column width (`143` nominal).
 * - `macro_cpi`: Macro CPI- ground clarity (`+1` clear, `-2` trip on self-audit failure).
 * - `micro_si`: Micro -SI schema verdict (`+1/0/-1/-2` matching [`SchemaStatus`]).
 * - `tryte5_trunk`: Projected Tryte5 sentinel byte (`243..=255`).
 * - `reserved`: Explicit zero alignment tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact `20` bytes (`4 + 4 + 4 + 4 + 1 + 1 + 1 + 1`), alignment `4`, zero padding.
 *
 * # Invariants
 * Synthesized once (`1x`) in Block 5 `[C.1]` from [`schema_proof_sheet`]; `reserved` is always `0`.
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0100 | Tryte5 Proceed (246)]`: Nominal card carrying `0x01` baton and `24` tags.
 * - `[E-RULE-0101..0104 | Tryte5 243..=255]`: Fault cards carry `baton_bit == 0` and fault trunk.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct SchemaFlightCard {                                                                                        // | || [O.4] FC_DEF    ||
    /**
     * Interface revision pin (`RULES_SCHEMA_REV = 5`).
     */                                                                                                              // | || [O.4] FC_F1     ||
    pub interface_rev: u32,                                                                                          // | || [POD] REV       ||
    /**
     * Earned Rung-4A baton bit (`SCHEMA_BATON_BIT = 0x01`, or `0` on failure).
     */                                                                                                              // | || [O.4] FC_F2     ||
    pub baton_bit: u32,                                                                                              // | || [POD] BATON     ||
    /**
     * Observed count of standard Block 1 metadata tags (`24` nominal).
     */                                                                                                              // | || [O.4] FC_F3     ||
    pub meta_tag_count: u32,                                                                                         // | || [POD] TAGS      ||
    /**
     * Observed Sovereign Vault width (`143` nominal).
     */                                                                                                              // | || [O.4] FC_F4     ||
    pub vault_cols: u32,                                                                                             // | || [POD] VAULT     ||
    /**
     * Macro CPI- ground clarity (`+1` clear, `-2` trip on self-audit failure).
     */                                                                                                              // | || [O.4] FC_F5     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /**
     * Micro -SI schema verdict (`+1/0/-1/-2` matching [`SchemaStatus`]).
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
 * Fixed 16-byte `#[repr(C)]` zero-padding Schema Proof Sheet POD synthesized in Block 4 `[A.5]`.
 *
 * # Fields
 * - `earned_baton`: Earned Rung-4A baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
 * - `criteria_mask`: Four-bit pass mask across Sec 1..Sec 4 (`0x000F` when all 4 hold).
 * - `escalation_code`: Zero when clean, else Rung-4A DAR subcode (`101..=104`).
 * - `sec1_verify`: Section 1 static calipers and downward baton verdict (`+1` or `-2`).
 * - `sec2_validate`: Section 2 self-audit and provenance descriptor verdict (`+1` or `-2`).
 * - `sec3_triad`: Section 3 ruler and tag-count triad verdict (`+1`, `0`, `-1`, or `-2`).
 * - `sec4_emerge`: Section 4 emergent `HygieneRulers` trait bridge verdict (`+1/0/-1/-2`).
 * - `validity`: Formal validity (`+1` VALID, `-1` INVALID, `-2` CONFUSED).
 * - `soundness`: Live soundness (`+1` SOUND, `0` AWAIT, `-1` UNSOUND).
 * - `t4_verdict`: Monotone meet (`min`) across `sec1_verify..sec4_emerge`.
 * - `reserved`: Explicit zero alignment tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact `16` bytes (`4 + 2 + 2 + 8 * 1`), alignment `4`, zero hidden padding.
 *
 * # Invariants
 * Locked to `16` bytes by Block 4 `[A.1]` compile-time assert; `earned_baton == 0` on any fault.
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0100 | Tryte5 Proceed (246)]`: `escalation_code == 0` with `0x01` baton earned.
 * - `[E-RULE-0101..0104 | Tryte5 243..=255]`: Fault sheets encode `101..=104` in `escalation_code`.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct SchemaProofSheet {                                                                                        // | || [O.4] PS_DEF    ||
    /**
     * Earned Rung-4A baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
     */                                                                                                              // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /**
     * Four-bit pass mask across Sec 1..Sec 4 (`0x000F` when all 4 sections hold).
     */                                                                                                              // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /**
     * Zero when clean, else Rung-4A DAR subcode (`101..=104`).
     */                                                                                                              // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /**
     * Section 1 static calipers and downward baton verdict (`+1` or `-2`).
     */                                                                                                              // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /**
     * Section 2 self-audit and provenance descriptor verdict (`+1` or `-2`).
     */                                                                                                              // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [O.4] PS_S2     ||
    /**
     * Section 3 ruler and tag-count triad verdict (`+1`, `0`, `-1`, or `-2`).
     */                                                                                                              // | || [O.4] PS_F6     ||
    pub sec3_triad: i8,                                                                                              // | || [POD] PS_S3     ||
    /**
     * Section 4 emergent `HygieneRulers` trait bridge verdict (`+1`, `0`, `-1`, or `-2`).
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
// || | ---[ O.4.2: RuleSource Provenance & Complete RuleSet Record ([MIN/REQ]) ]-------------------------------------- | || [O.4.2] SCHEMA  ||
// || | - - [ Group O.4.2.a: RuleSource Provenance & Global Rev-5 RuleSet Container ] - - - - - - - - - - - - - - - -   | || [GRP] O.4.2.a   ||
/**
 * Describes where the active [`RuleSet`] originated for provenance tracing.
 *
 * # Variants
 * - `BuiltinRev5`: Compiled offline Rev 5 defaults (`RuleSet::builtin_rev5()`).
 * - `DiskParity(PathBuf)`: Loaded from paired `.toml` and `.tablet` files with verified parity.
 *
 * # Invariants
 * Every active [`RuleSet`] reports a non-empty provenance summary via [`RuleSource::describe`].
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0100 | Tryte5 Proceed (246)]`: Clean provenance tag attached to rule-load telemetry.
 * - `[E-RULE-0603 | Tryte5 TrapParityCrc (251)]`: `DiskParity` is withheld if twins diverge.
 */                                                                                                                  // | || [O.4] DOC_RS    ||
#[derive(Debug, Clone, PartialEq, Eq)]                                                                               // | || [O.4] RS_DRV    ||
pub enum RuleSource {                                                                                                // | || [O.4] RS_DEF    ||
    /**
     * Compiled offline Rev 5 defaults (`RuleSet::builtin_rev5()`).
     */                                                                                                              // | || [O.4] RS_V1     ||
    BuiltinRev5,                                                                                                     // | || [O.4] RS_B1     ||
    /**
     * Loaded from paired `.toml` and `.tablet` files with verified parity.
     */                                                                                                              // | || [O.4] RS_V2     ||
    DiskParity(PathBuf),                                                                                             // | || [O.4] RS_B2     ||
}                                                                                                                    // | || [O.4] RS_END    ||
/**
 * Complete set of Rev 5 structural rulers and language policies consumed by every validator.
 *
 * # Fields
 * Groups `227` public policy fields across six logical domains: Option A geometry rulers
 * (`banner_cols`, `max_line_cols`, `vault_cols`, pillar bounds), universal/language guardrails,
 * Block 1 Metadata tag lists (`24` standard tags), Block 2 Opening posture rules, Block 3 Body
 * class/subclass rules, Block 4 Audit QA rules, and Block 5 Closing witness rules.
 *
 * # Invariants
 * Populated identically from `RuleSet::builtin_rev5()`, `.toml`, and `.tablet` twins so
 * `from_toml == from_tablet` holds bit-for-bit, and bridges cleanly into Rung 3 `HygieneRulers`.
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0100 | Tryte5 Proceed (246)]`: Verified Rev-5 ruler and metadata tag completeness.
 * - `[E-RULE-0101 | Tryte5 TrapBounds (249)]`: Geometry ruler width violation caught.
 * - `[E-RULE-0102 | Tryte5 NullSentinel (255)]`: Empty required verdict token caught.
 * - `[E-RULE-0103 | Tryte5 TrapParityCrc (251)]`: Standard metadata tag count drift from `24`.
 */                                                                                                                  // | || [O.4] DOC_RSET  ||
#[derive(Debug, Clone, PartialEq, Eq)]                                                                               // | || [O.4] RSET_DRV  ||
pub struct RuleSet {                                                                                                 // | || [O.4] RSET_DEF  ||
    /**
     * Maximum columns permitted on structural `====` comment banners (`80`).
     */                                                                                                              // | || [O.4] F_001     ||
    pub banner_cols: usize,                                                                                          // | || [O.4] V_001     ||
    /**
     * Maximum line columns permitted for source code and TOML/comment prose (`100`).
     */                                                                                                              // | || [O.4] F_002     ||
    pub max_line_cols: usize,                                                                                        // | || [O.4] V_002     ||
    /**
     * Exact column width enforced on every line of a legacy `.tablet` vault (`100`).
     */                                                                                                              // | || [O.4] F_003     ||
    pub tablet_vault_cols: usize,                                                                                    // | || [O.4] V_003     ||
    /**
     * One-based column index of the central legacy `.tablet` pillar (`77`).
     */                                                                                                              // | || [O.4] F_004     ||
    pub tablet_pillar_col: usize,                                                                                    // | || [O.4] V_004     ||
    /**
     * One-based left inner room wall column in a legacy `.tablet` vault (`3`).
     */                                                                                                              // | || [O.4] F_005     ||
    pub tablet_room_left_col: usize,                                                                                 // | || [O.4] V_005     ||
    /**
     * One-based right inner room wall column in a legacy `.tablet` vault (`75`).
     */                                                                                                              // | || [O.4] F_006     ||
    pub tablet_room_right_col: usize,                                                                                // | || [O.4] V_006     ||
    /**
     * Total visible columns on a Sovereign Option A Vellum Vault (`143`).
     */                                                                                                              // | || [O.4] F_007     ||
    pub vault_cols: usize,                                                                                           // | || [O.4] V_007     ||
    /**
     * Inner Court (`Logos`) column budget on a Sovereign Vault (`123`).
     */                                                                                                              // | || [O.4] F_008     ||
    pub vault_inner_cols: usize,                                                                                     // | || [O.4] V_008     ||
    /**
     * Outer Court Gutter (`Rhema`) column budget on a Sovereign Vault (`20`).
     */                                                                                                              // | || [O.4] F_009     ||
    pub vault_gutter_cols: usize,                                                                                    // | || [O.4] V_009     ||
    /**
     * Horizontal symmetry axis `X` on a Sovereign Vault (`72`).
     */                                                                                                              // | || [O.4] F_010     ||
    pub vault_center_col: usize,                                                                                     // | || [O.4] V_010     ||
    /**
     * Lucas `L(10) = 121` canonical `11^2` inner-court width tier (`121`).
     */                                                                                                              // | || [O.4] F_011     ||
    pub lucas_inner_cols: usize,                                                                                     // | || [O.4] V_011     ||
    /**
     * When `true`, all audited artifacts must carry monotonic `BLOCK 1..5`.
     */                                                                                                              // | || [O.4] F_012     ||
    pub require_5block: bool,                                                                                        // | || [O.4] V_012     ||
    /**
     * When `true`, all bytes must fall within 7-bit printable ASCII (`0..=127`).
     */                                                                                                              // | || [O.4] F_013     ||
    pub ascii_only: bool,                                                                                            // | || [O.4] V_013     ||
    /**
     * Sequential 5-Block markers required in monotonic order.
     */                                                                                                              // | || [O.4] F_014     ||
    pub required_blocks: Vec<String>,                                                                                // | || [O.4] V_014     ||
    /**
     * Allowed W^X passivity markers inside `.tablet` Block 1 metadata.
     */                                                                                                              // | || [O.4] F_015     ||
    pub wx_markers: Vec<String>,                                                                                     // | || [O.4] V_015     ||
    /**
     * Leaked top-level AsciiDoc scaffold words rejected outside fences.
     */                                                                                                              // | || [O.4] F_016     ||
    pub scaffold_heads: Vec<String>,                                                                                 // | || [O.4] V_016     ||
    /**
     * Canonical `+1` proceed token string.
     */                                                                                                              // | || [O.4] F_017     ||
    pub verdict_proceed: String,                                                                                     // | || [O.4] V_017     ||
    /**
     * Canonical `0` await token string.
     */                                                                                                              // | || [O.4] F_018     ||
    pub verdict_await: String,                                                                                       // | || [O.4] V_018     ||
    /**
     * Canonical `-1` rollback token string.
     */                                                                                                              // | || [O.4] F_019     ||
    pub verdict_rollback: String,                                                                                    // | || [O.4] V_019     ||
    /**
     * Canonical `NULL` halt token string.
     */                                                                                                              // | || [O.4] F_020     ||
    pub verdict_halt: String,                                                                                        // | || [O.4] V_020     ||
    /**
     * Default ISO C language standards swept for `.h` polyglot headers.
     */                                                                                                              // | || [O.4] F_021     ||
    pub c_standards: Vec<String>,                                                                                    // | || [O.4] V_021     ||
    /**
     * Default ISO C++ language standards swept for `.h` polyglot headers.
     */                                                                                                              // | || [O.4] F_022     ||
    pub cpp_standards: Vec<String>,                                                                                  // | || [O.4] V_022     ||
    /**
     * Full polyglot ISO C++ dialect range declared by freestanding C `.h` headers.
     */                                                                                                              // | || [O.4] F_023     ||
    pub polyglot_cpp_standards: Vec<String>,                                                                         // | || [O.4] V_023     ||
    /**
     * Directory components enforcing strict freestanding zero-heap C rules.
     */                                                                                                              // | || [O.4] F_024     ||
    pub zero_heap_layers: Vec<String>,                                                                               // | || [O.4] V_024     ||
    /**
     * Directory components exempt from hosted libc header bans in tests.
     */                                                                                                              // | || [O.4] F_025     ||
    pub test_exempt_dirs: Vec<String>,                                                                               // | || [O.4] V_025     ||
    /**
     * Hosted C headers disallowed inside freestanding zero-heap layers.
     */                                                                                                              // | || [O.4] F_026     ||
    pub forbidden_includes: Vec<String>,                                                                             // | || [O.4] V_026     ||
    /**
     * Dynamic heap allocation symbols disallowed inside zero-heap layers.
     */                                                                                                              // | || [O.4] F_027     ||
    pub forbidden_allocs: Vec<String>,                                                                               // | || [O.4] V_027     ||
    /**
     * Documentation tokens satisfying C/C++ header brief requirements.
     */                                                                                                              // | || [O.4] F_028     ||
    pub c_doc_markers: Vec<String>,                                                                                  // | || [O.4] V_028     ||
    /**
     * Real compiler/AST hover docstring tokens required on Option A C/C++ files.
     */                                                                                                              // | || [O.4] F_029     ||
    pub c_ast_doc_markers: Vec<String>,                                                                              // | || [O.4] V_029     ||
    /**
     * When `true`, forbids triple-slash line doc comments on framed C/C++ lines.
     */                                                                                                              // | || [O.4] F_030     ||
    pub c_forbid_framed_line_doc: bool,                                                                              // | || [O.4] V_030     ||
    /**
     * Ordered 5-Block envelope keywords required on active `.tape` lines.
     */                                                                                                              // | || [O.4] F_031     ||
    pub tape_spine: Vec<String>,                                                                                     // | || [O.4] V_031     ||
    /**
     * Directional flow operators expected in documented `.omni`/`.tape` code.
     */                                                                                                              // | || [O.4] F_032     ||
    pub flow_operators: Vec<String>,                                                                                 // | || [O.4] V_032     ||
    /**
     * When `true`, leading `#!` executable shebangs fail `.omni`/`.tape` audits.
     */                                                                                                              // | || [O.4] F_033     ||
    pub forbid_shebang: bool,                                                                                        // | || [O.4] V_033     ||
    /**
     * Comment prefixes satisfying Rust module/item docstring checks.
     */                                                                                                              // | || [O.4] F_034     ||
    pub rust_doc_prefixes: Vec<String>,                                                                              // | || [O.4] V_034     ||
    /**
     * Maximum external Cargo dependencies allowed (`0` keeps crates zero-dep).
     */                                                                                                              // | || [O.4] F_035     ||
    pub max_external_deps: usize,                                                                                    // | || [O.4] V_035     ||
    /**
     * Minimum Go toolchain version required across Track modules (`"1.26"`).
     */                                                                                                              // | || [O.4] F_036     ||
    pub go_min_version: String,                                                                                      // | || [O.4] V_036     ||
    /**
     * Comment prefixes satisfying Go package/symbol GoDoc checks.
     */                                                                                                              // | || [O.4] F_037     ||
    pub go_doc_prefixes: Vec<String>,                                                                                // | || [O.4] V_037     ||
    /**
     * Maximum external Go module dependencies allowed (`0` keeps stdlib-only).
     */                                                                                                              // | || [O.4] F_038     ||
    pub go_max_external_deps: usize,                                                                                 // | || [O.4] V_038     ||
    /**
     * When `true`, `import "C"` (CGO) is forbidden in zero-dep Go tools.
     */                                                                                                              // | || [O.4] F_039     ||
    pub go_forbid_cgo: bool,                                                                                         // | || [O.4] V_039     ||
    /**
     * Canonical beam column width expected on `.frame` horizontal dividers.
     */                                                                                                              // | || [O.4] F_040     ||
    pub frame_beam_cols: usize,                                                                                      // | || [O.4] V_040     ||
    /**
     * Canonical `# ====` trim column ceiling expected inside `.slate` rosters.
     */                                                                                                              // | || [O.4] F_041     ||
    pub slate_trim_cols: usize,                                                                                      // | || [O.4] V_041     ||
    /**
     * Binding operators permitted inside `.frame` and `.slate` manifests.
     */                                                                                                              // | || [O.4] F_042     ||
    pub config_binding_ops: Vec<String>,                                                                             // | || [O.4] V_042     ||
    /**
     * Mandatory `[schema]` identity keys required on passive data `.toml` contracts.
     */                                                                                                              // | || [O.4] F_043     ||
    pub data_schema_keys: Vec<String>,                                                                               // | || [O.4] V_043     ||
    /**
     * Whether `[schema]` data contracts require both `[audit.*]` and `[closing.*]`.
     */                                                                                                              // | || [O.4] F_044     ||
    pub require_data_audit_closing: bool,                                                                            // | || [O.4] V_044     ||
    /**
     * Whether `.tablet` `ROOM B.N:` headers must match active `BLOCK B` monotonically.
     */                                                                                                              // | || [O.4] F_045     ||
    pub enforce_room_block_alignment: bool,                                                                          // | || [O.4] V_045     ||
    /**
     * Whether Track audits enforce `.toml` <-> `.tablet` schema identity parity.
     */                                                                                                              // | || [O.4] F_046     ||
    pub enforce_pair_identity_parity: bool,                                                                          // | || [O.4] V_046     ||
    /**
     * Whether TOML files keep Block 1 strictly in `#` comments (`true` under Option 1).
     */                                                                                                              // | || [O.4] F_047     ||
    pub toml_block1_comment_only: bool,                                                                              // | || [O.4] V_047     ||
    /**
     * Whether TOML audits enforce Block 1 <-> Block 2 `X`-Hemisphere parity.
     */                                                                                                              // | || [O.4] F_048     ||
    pub toml_enforce_x_hemisphere_parity: bool,                                                                      // | || [O.4] V_048     ||
    /**
     * `[schema]` keys matched 1:1 against Block 1 `@tags` on data `.toml` contracts.
     */                                                                                                              // | || [O.4] F_049     ||
    pub toml_schema_parity_keys: Vec<String>,                                                                        // | || [O.4] V_049     ||
    /**
     * `[track]` keys matched 1:1 against Block 1 `@tags` on `track.toml`.
     */                                                                                                              // | || [O.4] F_050     ||
    pub toml_track_parity_keys: Vec<String>,                                                                         // | || [O.4] V_050     ||
    /**
     * Whether `Cargo.toml` checks `[package].version` prefix parity against `@version`.
     */                                                                                                              // | || [O.4] F_051     ||
    pub toml_cargo_version_prefix_match: bool,                                                                       // | || [O.4] V_051     ||
    /**
     * When `true`, GNU Makefiles forbid literal TAB (`0x09`) bytes.
     */                                                                                                              // | || [O.4] F_052     ||
    pub makefile_forbid_tabs: bool,                                                                                  // | || [O.4] V_052     ||
    /**
     * When `true`, GNU Makefiles forbid active `\` line continuations inside frames.
     */                                                                                                              // | || [O.4] F_053     ||
    pub makefile_forbid_backslashes: bool,                                                                           // | || [O.4] V_053     ||
    /**
     * When `true`, GNU Makefiles forbid active Python invocations.
     */                                                                                                              // | || [O.4] F_054     ||
    pub makefile_forbid_python: bool,                                                                                // | || [O.4] V_054     ||
    /**
     * When `true`, GNU Makefiles must set `.RECIPEPREFIX := >` in Block 2.
     */                                                                                                              // | || [O.4] F_055     ||
    pub makefile_require_recipeprefix: bool,                                                                         // | || [O.4] V_055     ||
    /**
     * When `true`, GNU Makefiles must declare `.ONESHELL:` in Block 2.
     */                                                                                                              // | || [O.4] F_056     ||
    pub makefile_require_oneshell: bool,                                                                             // | || [O.4] V_056     ||
    /**
     * Canonical Makefile Opening Block host classes.
     */                                                                                                              // | || [O.4] F_057     ||
    pub open_makefile_classes: Vec<String>,                                                                          // | || [O.4] V_057     ||
    /**
     * Canonical Makefile Body Block host classes.
     */                                                                                                              // | || [O.4] F_058     ||
    pub body_makefile_classes: Vec<String>,                                                                          // | || [O.4] V_058     ||
    /**
     * Canonical Makefile Audit Block host classes.
     */                                                                                                              // | || [O.4] F_059     ||
    pub audit_makefile_classes: Vec<String>,                                                                         // | || [O.4] V_059     ||
    /**
     * Canonical Makefile Closing Block host classes.
     */                                                                                                              // | || [O.4] F_060     ||
    pub closing_makefile_classes: Vec<String>,                                                                       // | || [O.4] V_060     ||
    /**
     * Canonical Makefile dotted subclasses (`hub`, `forwarder`).
     */                                                                                                              // | || [O.4] F_061     ||
    pub makefile_subclasses: Vec<String>,                                                                            // | || [O.4] V_061     ||
    /**
     * Canonical assembly dialects supported by `omnicheck asm` (`nasm`, `gas`).
     */                                                                                                              // | || [O.4] F_061A    ||
    pub asm_dialects: Vec<String>,                                                                                   // | || [O.4] V_061A    ||
    /**
     * When `true`, ELF assembly units must declare non-executable `.note.GNU-stack`.
     */                                                                                                              // | || [O.4] F_061B    ||
    pub asm_require_wx_stack: bool,                                                                                  // | || [O.4] V_061B    ||
    /**
     * When `true`, freestanding assembly units forbid hosted heap allocator symbols.
     */                                                                                                              // | || [O.4] F_061C    ||
    pub asm_zero_heap: bool,                                                                                         // | || [O.4] V_061C    ||
    /**
     * When `true`, linker scripts must declare an explicit `ENTRY(...)` symbol.
     */                                                                                                              // | || [O.4] F_061D    ||
    pub ld_require_entry: bool,                                                                                      // | || [O.4] V_061D    ||
    /**
     * When `true`, linker scripts forbid `RWX` (`FLAGS(7)`) program header segments.
     */                                                                                                              // | || [O.4] F_061E    ||
    pub ld_forbid_rwx_phdr: bool,                                                                                    // | || [O.4] V_061E    ||
    /**
     * When `true`, linker scripts must declare a `SECTIONS { ... }` memory map.
     */                                                                                                              // | || [O.4] F_061F    ||
    pub ld_require_sections: bool,                                                                                   // | || [O.4] V_061F    ||
    /**
     * When `true`, systemd unit files forbid inline `#` comments on active INI directive lines.
     */                                                                                                              // | || [O.4] F_061G    ||
    pub systemd_forbid_inline_hash: bool,                                                                            // | || [O.4] V_061G    ||
    /**
     * When `true`, systemd unit files must declare an explicit `[Unit]` section.
     */                                                                                                              // | || [O.4] F_061H    ||
    pub systemd_require_unit_section: bool,                                                                          // | || [O.4] V_061H    ||
    /**
     * When `true`, systemd unit files must declare an explicit `[Install]` section.
     */                                                                                                              // | || [O.4] F_061I    ||
    pub systemd_require_install_section: bool,                                                                       // | || [O.4] V_061I    ||
    /**
     * When `true`, YAML configuration and workflow files forbid literal TAB indentation.
     */                                                                                                              // | || [O.4] F_061J    ||
    pub yaml_forbid_tabs: bool,                                                                                      // | || [O.4] V_061J    ||
    /**
     * Maximum line width permitted inside modern `.yaml`/`.yml` files (`100`).
     */                                                                                                              // | || [O.4] F_061K    ||
    pub yaml_max_line_cols: usize,                                                                                   // | || [O.4] V_061K    ||
    /**
     * Preferred open-border style for modern YAML files (`"hash_open"`).
     */                                                                                                              // | || [O.4] F_061L    ||
    pub yaml_border_style: String,                                                                                   // | || [O.4] V_061L    ||
    /**
     * When `true`, Ollama Modelfiles must declare an explicit `FROM <base>` instruction.
     */                                                                                                              // | || [O.4] F_061M    ||
    pub modelfile_require_from: bool,                                                                                // | || [O.4] V_061M    ||
    /**
     * Maximum line width permitted inside modern Modelfile `#` comment beams (`100`).
     */                                                                                                              // | || [O.4] F_061N    ||
    pub modelfile_max_line_cols: usize,                                                                              // | || [O.4] V_061N    ||
    /**
     * Preferred open-border style for modern Ollama Modelfiles (`"hash_open"`).
     */                                                                                                              // | || [O.4] F_061O    ||
    pub modelfile_border_style: String,                                                                              // | || [O.4] V_061O    ||
    /**
     * Maximum line width permitted inside modern `.adoc` documents (`100`).
     */                                                                                                              // | || [O.4] F_062     ||
    pub adoc_max_line_cols: usize,                                                                                   // | || [O.4] V_062     ||
    /**
     * Preferred border style for modern `.adoc` documentation frames (`"open"`).
     */                                                                                                              // | || [O.4] F_063     ||
    pub adoc_border_style: String,                                                                                   // | || [O.4] V_063     ||
    /**
     * Canonical width of open-border `.adoc` ceiling and floor beams (`100`).
     */                                                                                                              // | || [O.4] F_064     ||
    pub adoc_ceiling_cols: usize,                                                                                    // | || [O.4] V_064     ||
    /**
     * Permits existing closed-border legacy `.adoc` vaults alongside open-border docs.
     */                                                                                                              // | || [O.4] F_065     ||
    pub adoc_allow_closed_legacy: bool,                                                                              // | || [O.4] V_065     ||
    /**
     * Maximum line column width permitted inside modern `.md` documents (`100`).
     */                                                                                                              // | || [O.4] F_066     ||
    pub md_max_line_cols: usize,                                                                                     // | || [O.4] V_066     ||
    /**
     * Preferred border style for modern `.md` documentation frames (`"html_comment_open"`).
     */                                                                                                              // | || [O.4] F_067     ||
    pub md_border_style: String,                                                                                     // | || [O.4] V_067     ||
    /**
     * Canonical width of open-border `.md` HTML-comment ceiling and floor beams (`100`).
     */                                                                                                              // | || [O.4] F_068     ||
    pub md_ceiling_cols: usize,                                                                                      // | || [O.4] V_068     ||
    /**
     * Permits legacy `<= 80`-col HTML-framed `.md` files (`.agents/` BIOS & `README.md`).
     */                                                                                                              // | || [O.4] F_069     ||
    pub md_allow_80_col_legacy: bool,                                                                                // | || [O.4] V_069     ||
    /**
     * Canonical metadata conformance token for `FAILED` (`NULL:ERROR`) violations.
     */                                                                                                              // | || [O.4] F_070     ||
    pub meta_tier_failed: String,                                                                                    // | || [O.4] V_070     ||
    /**
     * Canonical metadata conformance token for `OUTDATED` (`-1:OUTDATED`) legacy files.
     */                                                                                                              // | || [O.4] F_071     ||
    pub meta_tier_outdated: String,                                                                                  // | || [O.4] V_071     ||
    /**
     * Canonical metadata conformance token for clean skeleton mode (`0:MINIMAL`).
     */                                                                                                              // | || [O.4] F_072     ||
    pub meta_tier_minimal: String,                                                                                   // | || [O.4] V_072     ||
    /**
     * Canonical metadata conformance token for full `STANDARD` (`+1:STANDARD`) vaults.
     */                                                                                                              // | || [O.4] F_073     ||
    pub meta_tier_standard: String,                                                                                  // | || [O.4] V_073     ||
    /**
     * Required cipher prefix for Block 1 `@scripture_seal` (`OMNI-SEAL-V2`).
     */                                                                                                              // | || [O.4] F_074     ||
    pub meta_seal_prefix: String,                                                                                    // | || [O.4] V_074     ||
    /**
     * Legacy cipher prefix recognized for clean `-1:OUTDATED` degradation (`OMNI-SEAL-V1`).
     */                                                                                                              // | || [O.4] F_075     ||
    pub meta_legacy_seal_prefix: String,                                                                             // | || [O.4] V_075     ||
    /**
     * Minimum baseline gate requiring `BLOCK 1:` and `BLOCK 5:` structure.
     */                                                                                                              // | || [O.4] F_076     ||
    pub meta_require_block1_5: bool,                                                                                 // | || [O.4] V_076     ||
    /**
     * Minimum baseline gate rejecting corrupted identity fields.
     */                                                                                                              // | || [O.4] F_077     ||
    pub meta_pass_min_identity: bool,                                                                                // | || [O.4] V_077     ||
    /**
     * Enables `0:MINIMAL` classification for clean lean skeletons without legacy flags.
     */                                                                                                              // | || [O.4] F_078     ||
    pub meta_allow_minimal_skeleton: bool,                                                                           // | || [O.4] V_078     ||
    /**
     * Maximum `@tag` count before an unframed Block 1 classifies as `-1:OUTDATED`.
     */                                                                                                              // | || [O.4] F_079     ||
    pub meta_minimal_max_tags: usize,                                                                                // | || [O.4] V_079     ||
    /**
     * Full standard gate requiring a Sovereign Vellum Block 1 Vault.
     */                                                                                                              // | || [O.4] F_080     ||
    pub meta_require_vault_140: bool,                                                                                // | || [O.4] V_080     ||
    /**
     * Full standard gate requiring distinct/paired KJV + WEB + seal fields.
     */                                                                                                              // | || [O.4] F_081     ||
    pub meta_require_dual_witness: bool,                                                                             // | || [O.4] V_081     ||
    /**
     * Full standard gate requiring a Block 5 derived 3rd-key witness.
     */                                                                                                              // | || [O.4] F_082     ||
    pub meta_require_block5_web_echo: bool,                                                                          // | || [O.4] V_082     ||
    /**
     * Full standard gate requiring a `M.0` Metadata Index inside Block 1.
     */                                                                                                              // | || [O.4] F_083     ||
    pub meta_require_index_m0: bool,                                                                                 // | || [O.4] V_083     ||
    /**
     * Full standard gate requiring `METADATA --> OPENING` flow marker inside Block 1.
     */                                                                                                              // | || [O.4] F_084     ||
    pub meta_require_flow_arrow: bool,                                                                               // | || [O.4] V_084     ||
    /**
     * Full standard gate requiring `[M.9]` `@metadata_contract` handoff gate.
     */                                                                                                              // | || [O.4] F_085     ||
    pub meta_require_metadata_contract: bool,                                                                        // | || [O.4] V_085     ||
    /**
     * Full standard gate rejecting legacy single `@date` in favor of `@created`/`@updated`.
     */                                                                                                              // | || [O.4] F_086     ||
    pub meta_reject_bare_date: bool,                                                                                 // | || [O.4] V_086     ||
    /**
     * Mandatory Sovereign Vault module headers (`M.1`..`M.8`).
     */                                                                                                              // | || [O.4] F_087     ||
    pub meta_standard_modules: Vec<String>,                                                                          // | || [O.4] V_087     ||
    /**
     * Mandatory Z-axis elevation markers (`Z=+1`, `Z=0`, `Z=-1`).
     */                                                                                                              // | || [O.4] F_088     ||
    pub meta_z_markers: Vec<String>,                                                                                 // | || [O.4] V_088     ||
    /**
     * Mandatory M.1 header & lineage metadata tags (`project`, `file`).
     */                                                                                                              // | || [O.4] F_089     ||
    pub meta_m1_id_tags: Vec<String>,                                                                                // | || [O.4] V_089     ||
    /**
     * Mandatory M.2 identity, cluster & layer tags (`id`, `group`, `layer`, `archetype`).
     */                                                                                                              // | || [O.4] F_090     ||
    pub meta_m2_ver_tags: Vec<String>,                                                                               // | || [O.4] V_090     ||
    /**
     * Mandatory M.3 version & lifecycle tags (`version`..`repository`).
     */                                                                                                              // | || [O.4] F_091     ||
    pub meta_m3_time_tags: Vec<String>,                                                                              // | || [O.4] V_091     ||
    /**
     * Mandatory M.4 architectural role tags (`system`, `role`, `maturity`).
     */                                                                                                              // | || [O.4] F_092     ||
    pub meta_m4_sys_tags: Vec<String>,                                                                               // | || [O.4] V_092     ||
    /**
     * Mandatory M.5 chassis & scale tags (`chassis`, `scale`).
     */                                                                                                              // | || [O.4] F_093     ||
    pub meta_m5_seam_tags: Vec<String>,                                                                              // | || [O.4] V_093     ||
    /**
     * Mandatory M.6 seam & invariant tags (`seams`, `invariants`).
     */                                                                                                              // | || [O.4] F_094     ||
    pub meta_m6_kjv_tags: Vec<String>,                                                                               // | || [O.4] V_094     ||
    /**
     * Mandatory M.7 Scripture witness, principle & seal tags.
     */                                                                                                              // | || [O.4] F_095     ||
    pub meta_m7_seal_tags: Vec<String>,                                                                              // | || [O.4] V_095     ||
    /**
     * Canonical Block 1 C/C++ finite metadata & seat archetype tokens (`26`).
     */                                                                                                              // | || [O.4] F_096     ||
    pub meta_c_archetypes: Vec<String>,                                                                              // | || [O.4] V_096     ||
    /**
     * Canonical Block 1 C/C++ M.2 `@archetype` safety and tier qualifiers (`6`).
     */                                                                                                              // | || [O.4] F_097     ||
    pub meta_c_qualifiers: Vec<String>,                                                                              // | || [O.4] V_097     ||
    /**
     * Canonical Block 1 Rust finite metadata & seat archetype tokens (`14`).
     */                                                                                                              // | || [O.4] F_098     ||
    pub meta_rust_archetypes: Vec<String>,                                                                           // | || [O.4] V_098     ||
    /**
     * Canonical Block 1 Rust M.2 `@archetype` safety and tier qualifiers (`9`).
     */                                                                                                              // | || [O.4] F_099     ||
    pub meta_rust_qualifiers: Vec<String>,                                                                           // | || [O.4] V_099     ||
    /**
     * Canonical Block 1 Go finite metadata & seat archetype tokens (`8`).
     */                                                                                                              // | || [O.4] F_100     ||
    pub meta_go_archetypes: Vec<String>,                                                                             // | || [O.4] V_100     ||
    /**
     * Canonical Block 1 Go M.2 `@archetype` safety and tier qualifiers (`8`).
     */                                                                                                              // | || [O.4] F_101     ||
    pub meta_go_qualifiers: Vec<String>,                                                                             // | || [O.4] V_101     ||
    /**
     * Canonical opening conformance token for `FAILED` (`NULL:ERROR`) violations.
     */                                                                                                              // | || [O.4] F_102     ||
    pub open_tier_failed: String,                                                                                    // | || [O.4] V_102     ||
    /**
     * Canonical opening conformance token for `OUTDATED` (`-1:OUTDATED`) legacy files.
     */                                                                                                              // | || [O.4] F_103     ||
    pub open_tier_outdated: String,                                                                                  // | || [O.4] V_103     ||
    /**
     * Canonical opening conformance token for clean skeleton mode (`0:MINIMAL`).
     */                                                                                                              // | || [O.4] F_104     ||
    pub open_tier_minimal: String,                                                                                   // | || [O.4] V_104     ||
    /**
     * Canonical opening conformance token for full `STANDARD` (`+1:STANDARD`) openings.
     */                                                                                                              // | || [O.4] F_105     ||
    pub open_tier_standard: String,                                                                                  // | || [O.4] V_105     ||
    /**
     * Minimum baseline gate requiring monotonic `BLOCK 2:` presence.
     */                                                                                                              // | || [O.4] F_106     ||
    pub open_require_block2: bool,                                                                                   // | || [O.4] V_106     ||
    /**
     * Full standard gate requiring a Sovereign Opening Vestibule.
     */                                                                                                              // | || [O.4] F_107     ||
    pub open_require_vestibule_140: bool,                                                                            // | || [O.4] V_107     ||
    /**
     * Full standard gate forbidding orphan preamble declarations before `BLOCK 2:`.
     */                                                                                                              // | || [O.4] F_108     ||
    pub open_forbid_orphan_preamble: bool,                                                                           // | || [O.4] V_108     ||
    /**
     * Enables `0:MINIMAL` classification for clean lean Block 2 skeletons.
     */                                                                                                              // | || [O.4] F_109     ||
    pub open_allow_minimal_skeleton: bool,                                                                           // | || [O.4] V_109     ||
    /**
     * Full standard gate requiring an `O.0` Opening Index inside Block 2.
     */                                                                                                              // | || [O.4] F_110     ||
    pub open_require_index_o0: bool,                                                                                 // | || [O.4] V_110     ||
    /**
     * Full standard gate requiring `[V-SPACE] 0 SHALEM` / `OPENING --> BODY` gate.
     */                                                                                                              // | || [O.4] F_111     ||
    pub open_require_flow_gate: bool,                                                                                // | || [O.4] V_111     ||
    /**
     * Full standard gate requiring dual-audience mental model in Block 2.
     */                                                                                                              // | || [O.4] F_112     ||
    pub open_require_dual_audience: bool,                                                                            // | || [O.4] V_112     ||
    /**
     * Full standard gate requiring declared `@intake_posture` handshake.
     */                                                                                                              // | || [O.4] F_113     ||
    pub open_require_intake_posture: bool,                                                                           // | || [O.4] V_113     ||
    /**
     * Security gate rejecting any contradiction between `@intake_posture` and wiring.
     */                                                                                                              // | || [O.4] F_114     ||
    pub open_require_posture_honesty: bool,                                                                          // | || [O.4] V_114     ||
    /**
     * Full standard gate requiring room-welded `DOC:` comments inside `Z=0` chambers.
     */                                                                                                              // | || [O.4] F_115     ||
    pub open_require_room_doc: bool,                                                                                 // | || [O.4] V_115     ||
    /**
     * Permits sub-room dividers inside opening rooms while pinning all seven chambers.
     */                                                                                                              // | || [O.4] F_116     ||
    pub open_allow_subrooms: bool,                                                                                   // | || [O.4] V_116     ||
    /**
     * Mandatory Block 2 fractal mini-machine chambers (index through gate).
     */                                                                                                              // | || [O.4] F_117     ||
    pub open_standard_chambers: Vec<String>,                                                                         // | || [O.4] V_117     ||
    /**
     * Mandatory Vestibule flow markers (`V-SPACE`, `OPENING`, `BODY`).
     */                                                                                                              // | || [O.4] F_118     ||
    pub open_vestibule_markers: Vec<String>,                                                                         // | || [O.4] V_118     ||
    /**
     * Canonical `@intake_posture` key names verified against Block 2 wiring.
     */                                                                                                              // | || [O.4] F_119     ||
    pub open_posture_keys: Vec<String>,                                                                              // | || [O.4] V_119     ||
    /**
     * Canonical TOML Opening Block host classes (`toml_opening`, `cargo_opening`).
     */                                                                                                              // | || [O.4] F_120     ||
    pub open_toml_classes: Vec<String>,                                                                              // | || [O.4] V_120     ||
    /**
     * Canonical general-TOML Opening subclasses (`data`, `config`, ..., `ledger`).
     */                                                                                                              // | || [O.4] F_121     ||
    pub open_toml_subclasses: Vec<String>,                                                                           // | || [O.4] V_121     ||
    /**
     * Canonical Cargo-strict Opening subclasses (`manifest`, `config`).
     */                                                                                                              // | || [O.4] F_122     ||
    pub open_cargo_subclasses: Vec<String>,                                                                          // | || [O.4] V_122     ||
    /**
     * Canonical Slate Opening Block host classes (`slate_opening`).
     */                                                                                                              // | || [O.4] F_123     ||
    pub open_slate_classes: Vec<String>,                                                                             // | || [O.4] V_123     ||
    /**
     * Canonical Slate Opening subclasses (`cargo_manifest`, `cargo_config`, `cmake`).
     */                                                                                                              // | || [O.4] F_124     ||
    pub open_slate_subclasses: Vec<String>,                                                                          // | || [O.4] V_124     ||
    /**
     * Canonical CMake Opening Block host classes (`cmake_orchestrator`, `cmake_module`).
     */                                                                                                              // | || [O.4] F_125     ||
    pub open_cmake_classes: Vec<String>,                                                                             // | || [O.4] V_125     ||
    /**
     * Canonical C/C++ Opening Block host classes (`c_opening`, `c_header`..`cpp_probe`).
     */                                                                                                              // | || [O.4] F_126     ||
    pub open_c_classes: Vec<String>,                                                                                 // | || [O.4] V_126     ||
    /**
     * Canonical C/C++ dotted subclasses (`base`, `header`, ..., `probe`).
     */                                                                                                              // | || [O.4] F_127     ||
    pub c_subclasses: Vec<String>,                                                                                   // | || [O.4] V_127     ||
    /**
     * Canonical Rust Opening Block host classes (`rust_opening`, `rust_lib`..`rust_probe`).
     */                                                                                                              // | || [O.4] F_128     ||
    pub open_rust_classes: Vec<String>,                                                                              // | || [O.4] V_128     ||
    /**
     * Canonical Rust dotted subclasses (`base`, `lib`, `mod_hub`, ..., `probe`).
     */                                                                                                              // | || [O.4] F_129     ||
    pub rust_subclasses: Vec<String>,                                                                                // | || [O.4] V_129     ||
    /**
     * Canonical Go Opening Block host classes (`go_opening`, `go_mod`..`go_probe`).
     */                                                                                                              // | || [O.4] F_130     ||
    pub open_go_classes: Vec<String>,                                                                                // | || [O.4] V_130     ||
    /**
     * Canonical Go dotted subclasses (`gomod`, `base`, `pkg`, ..., `probe`).
     */                                                                                                              // | || [O.4] F_131     ||
    pub go_subclasses: Vec<String>,                                                                                  // | || [O.4] V_131     ||
    /**
     * Canonical body conformance token for `FAILED` (`NULL:ERROR`) violations.
     */                                                                                                              // | || [O.4] F_132     ||
    pub body_tier_failed: String,                                                                                    // | || [O.4] V_132     ||
    /**
     * Canonical body conformance token for legacy/outdated (`-1:OUTDATED`) files.
     */                                                                                                              // | || [O.4] F_133     ||
    pub body_tier_outdated: String,                                                                                  // | || [O.4] V_133     ||
    /**
     * Canonical body conformance token for clean minimal skeleton (`0:MINIMAL`) files.
     */                                                                                                              // | || [O.4] F_134     ||
    pub body_tier_minimal: String,                                                                                   // | || [O.4] V_134     ||
    /**
     * Canonical body conformance token for full `+1:STANDARD` bodies.
     */                                                                                                              // | || [O.4] F_135     ||
    pub body_tier_standard: String,                                                                                  // | || [O.4] V_135     ||
    /**
     * Minimum baseline gate requiring monotonic `BLOCK 3:` presence.
     */                                                                                                              // | || [O.4] F_136     ||
    pub body_require_block3: bool,                                                                                   // | || [O.4] V_136     ||
    /**
     * Full standard gate requiring a `143`-col Sovereign Body Card.
     */                                                                                                              // | || [O.4] F_137     ||
    pub body_require_frame_140: bool,                                                                                // | || [O.4] V_137     ||
    /**
     * Full standard gate requiring `[B.0]` Internal Org Chart navigation map.
     */                                                                                                              // | || [O.4] F_138     ||
    pub body_require_org_chart: bool,                                                                                // | || [O.4] V_138     ||
    /**
     * Full standard gate requiring at least one `B.1..B.N` cog room.
     */                                                                                                              // | || [O.4] F_139     ||
    pub body_require_non_empty: bool,                                                                                // | || [O.4] V_139     ||
    /**
     * Permits clean minimal skeleton Block 3 buffers (`0:MINIMAL`) when zero errors exist.
     */                                                                                                              // | || [O.4] F_140     ||
    pub body_allow_minimal_skeleton: bool,                                                                           // | || [O.4] V_140     ||
    /**
     * Full standard gate requiring `[PROTO]` / `SYNTYNE` and `BODY --> AUDIT`.
     */                                                                                                              // | || [O.4] F_141     ||
    pub body_require_flow_gate: bool,                                                                                // | || [O.4] V_141     ||
    /**
     * Full standard gate requiring dual-audience `WHY` rationale in Block 3.
     */                                                                                                              // | || [O.4] F_142     ||
    pub body_require_dual_audience: bool,                                                                            // | || [O.4] V_142     ||
    /**
     * Full standard gate requiring co-located `DOC: WHAT / WHY / HOW` in working sections.
     */                                                                                                              // | || [O.4] F_143     ||
    pub body_require_colocated_doc: bool,                                                                            // | || [O.4] V_143     ||
    /**
     * Full standard gate requiring internal `B.x.1..B.x.M` subsections in working rooms.
     */                                                                                                              // | || [O.4] F_144     ||
    pub body_require_subsections: bool,                                                                              // | || [O.4] V_144     ||
    /**
     * Full standard gate requiring declared `@body_contract` handshake.
     */                                                                                                              // | || [O.4] F_145     ||
    pub body_require_contract: bool,                                                                                 // | || [O.4] V_145     ||
    /**
     * Honesty gate rejecting any contradiction between `@body_contract` and code.
     */                                                                                                              // | || [O.4] F_146     ||
    pub body_require_contract_honesty: bool,                                                                         // | || [O.4] V_146     ||
    /**
     * Firewall forbidding Block 2/4/5 sections from leaking inside Block 3.
     */                                                                                                              // | || [O.4] F_147     ||
    pub body_forbid_block_leakage: bool,                                                                             // | || [O.4] V_147     ||
    /**
     * Allowed `@body_contract archetype=...` taxonomy tokens.
     */                                                                                                              // | || [O.4] F_148     ||
    pub body_archetypes: Vec<String>,                                                                                // | || [O.4] V_148     ||
    /**
     * Mandatory Block 3 flow tokens (`PROTO`, `BODY`, `AUDIT`).
     */                                                                                                              // | || [O.4] F_149     ||
    pub body_flow_markers: Vec<String>,                                                                              // | || [O.4] V_149     ||
    /**
     * Canonical TOML Body Block host classes (`toml_body`, `cargo_body`).
     */                                                                                                              // | || [O.4] F_150     ||
    pub body_toml_classes: Vec<String>,                                                                              // | || [O.4] V_150     ||
    /**
     * Canonical general-TOML Body subclasses (`data`, `config`, ..., `ledger`).
     */                                                                                                              // | || [O.4] F_151     ||
    pub body_toml_subclasses: Vec<String>,                                                                           // | || [O.4] V_151     ||
    /**
     * Canonical Cargo-strict Body subclasses (`manifest`, `config`).
     */                                                                                                              // | || [O.4] F_152     ||
    pub body_cargo_subclasses: Vec<String>,                                                                          // | || [O.4] V_152     ||
    /**
     * Canonical Slate Body Block host classes (`slate_body`).
     */                                                                                                              // | || [O.4] F_153     ||
    pub body_slate_classes: Vec<String>,                                                                             // | || [O.4] V_153     ||
    /**
     * Canonical Slate Body subclasses (`cargo_manifest`, `cargo_config`, `cmake`).
     */                                                                                                              // | || [O.4] F_154     ||
    pub body_slate_subclasses: Vec<String>,                                                                          // | || [O.4] V_154     ||
    /**
     * Canonical CMake Body Block host classes (`cmake_orchestrator`, `cmake_module`).
     */                                                                                                              // | || [O.4] F_155     ||
    pub body_cmake_classes: Vec<String>,                                                                             // | || [O.4] V_155     ||
    /**
     * Canonical C/C++ Body Block host classes (`c_header`..`cpp_probe`).
     */                                                                                                              // | || [O.4] F_156     ||
    pub body_c_classes: Vec<String>,                                                                                 // | || [O.4] V_156     ||
    /**
     * Canonical Rust Body Block host classes (`rust_lib`, `rust_bin`, `rust_probe`).
     */                                                                                                              // | || [O.4] F_157     ||
    pub body_rust_classes: Vec<String>,                                                                              // | || [O.4] V_157     ||
    /**
     * Canonical Go Body Block host classes (`go_pkg`, `go_cmd`).
     */                                                                                                              // | || [O.4] F_158     ||
    pub body_go_classes: Vec<String>,                                                                                // | || [O.4] V_158     ||
    /**
     * Core `@body_contract` keys verified against active Block 3 cogs.
     */                                                                                                              // | || [O.4] F_159     ||
    pub body_contract_keys: Vec<String>,                                                                             // | || [O.4] V_159     ||
    /**
     * Failure status string reported for broken/dishonest Block 4 Audit QA (`NULL:ERROR`).
     */                                                                                                              // | || [O.4] F_160     ||
    pub audit_tier_failed: String,                                                                                   // | || [O.4] V_160     ||
    /**
     * Advisory tier string reported for valid legacy Block 4 sections (`-1:OUTDATED`).
     */                                                                                                              // | || [O.4] F_161     ||
    pub audit_tier_outdated: String,                                                                                 // | || [O.4] V_161     ||
    /**
     * Canonical audit conformance token for clean skeleton mode (`0:MINIMAL`).
     */                                                                                                              // | || [O.4] F_162     ||
    pub audit_tier_minimal: String,                                                                                  // | || [O.4] V_162     ||
    /**
     * Target tier string reported for full `143`-col Block 4 QA Bench (`+1:STANDARD`).
     */                                                                                                              // | || [O.4] F_163     ||
    pub audit_tier_standard: String,                                                                                 // | || [O.4] V_163     ||
    /**
     * Minimum gate requiring a `BLOCK 4:` banner.
     */                                                                                                              // | || [O.4] F_164     ||
    pub audit_require_block4: bool,                                                                                  // | || [O.4] V_164     ||
    /**
     * Minimum gate requiring a `143`-col Sovereign Audit Frame.
     */                                                                                                              // | || [O.4] F_165     ||
    pub audit_require_frame_140: bool,                                                                               // | || [O.4] V_165     ||
    /**
     * Minimum gate requiring `A.0:` QA Index inside Block 4.
     */                                                                                                              // | || [O.4] F_166     ||
    pub audit_require_qa_map: bool,                                                                                  // | || [O.4] V_166     ||
    /**
     * Minimum gate requiring non-empty Block 4 QA rooms (`A.1..A.N`).
     */                                                                                                              // | || [O.4] F_167     ||
    pub audit_require_non_empty: bool,                                                                               // | || [O.4] V_167     ||
    /**
     * Permits clean minimal skeleton Block 4 buffers (`0:MINIMAL`) when zero errors exist.
     */                                                                                                              // | || [O.4] F_168     ||
    pub audit_allow_minimal_skeleton: bool,                                                                          // | || [O.4] V_168     ||
    /**
     * Full standard gate requiring explicit `AUDIT --> CLOSING` flow handoff.
     */                                                                                                              // | || [O.4] F_169     ||
    pub audit_require_flow_gate: bool,                                                                               // | || [O.4] V_169     ||
    /**
     * Full standard gate requiring dual-audience WHY prose inside Block 4.
     */                                                                                                              // | || [O.4] F_170     ||
    pub audit_require_dual_audience: bool,                                                                           // | || [O.4] V_170     ||
    /**
     * Full standard gate requiring declared `@audit_contract` handshake.
     */                                                                                                              // | || [O.4] F_171     ||
    pub audit_require_contract: bool,                                                                                // | || [O.4] V_171     ||
    /**
     * Honesty gate rejecting any contradiction between `@audit_contract` and Block 4.
     */                                                                                                              // | || [O.4] F_172     ||
    pub audit_require_contract_honesty: bool,                                                                        // | || [O.4] V_172     ||
    /**
     * Firewall gate rejecting Block 2/3/5 sections leaked inside Block 4.
     */                                                                                                              // | || [O.4] F_173     ||
    pub audit_forbid_block_leakage: bool,                                                                            // | || [O.4] V_173     ||
    /**
     * Non-destructive law rejecting `rm -rf` or destructive file removal in Block 4.
     */                                                                                                              // | || [O.4] F_174     ||
    pub audit_require_non_destructive: bool,                                                                         // | || [O.4] V_174     ||
    /**
     * Canonical Block 4 QA room classification tags (`VERIFY`..`WHY`).
     */                                                                                                              // | || [O.4] F_175     ||
    pub audit_room_classes: Vec<String>,                                                                             // | || [O.4] V_175     ||
    /**
     * Required Block 4 flow-handoff tokens (`AUDIT`, `CLOSING`, `T4`).
     */                                                                                                              // | || [O.4] F_176     ||
    pub audit_flow_markers: Vec<String>,                                                                             // | || [O.4] V_176     ||
    /**
     * Canonical TOML Block 4 host classes (`toml_audit`, `cargo_audit`).
     */                                                                                                              // | || [O.4] F_177     ||
    pub audit_toml_classes: Vec<String>,                                                                             // | || [O.4] V_177     ||
    /**
     * Canonical general-TOML Audit subclasses (`data`, `config`, ..., `ledger`).
     */                                                                                                              // | || [O.4] F_178     ||
    pub audit_toml_subclasses: Vec<String>,                                                                          // | || [O.4] V_178     ||
    /**
     * Canonical Cargo-strict Audit subclasses (`manifest`, `config`).
     */                                                                                                              // | || [O.4] F_179     ||
    pub audit_cargo_subclasses: Vec<String>,                                                                         // | || [O.4] V_179     ||
    /**
     * Canonical Slate Block 4 host classes (`slate_audit`).
     */                                                                                                              // | || [O.4] F_180     ||
    pub audit_slate_classes: Vec<String>,                                                                            // | || [O.4] V_180     ||
    /**
     * Canonical Slate Audit subclasses (`cargo_manifest`, `cargo_config`, `cmake`).
     */                                                                                                              // | || [O.4] F_181     ||
    pub audit_slate_subclasses: Vec<String>,                                                                         // | || [O.4] V_181     ||
    /**
     * Canonical CMake Block 4 host classes (`cmake_orchestrator`, `cmake_module`).
     */                                                                                                              // | || [O.4] F_182     ||
    pub audit_cmake_classes: Vec<String>,                                                                            // | || [O.4] V_182     ||
    /**
     * Canonical C/C++ Block 4 host classes (`c_*` and `cpp_*`).
     */                                                                                                              // | || [O.4] F_183     ||
    pub audit_c_classes: Vec<String>,                                                                                // | || [O.4] V_183     ||
    /**
     * Canonical Block 4 C/C++ finite `@audit_contract archetype=` categories (`15`).
     */                                                                                                              // | || [O.4] F_184     ||
    pub audit_c_archetypes: Vec<String>,                                                                             // | || [O.4] V_184     ||
    /**
     * Canonical Rust Block 4 host classes (`rust_audit`, `rust_lib`..`rust_probe`).
     */                                                                                                              // | || [O.4] F_185     ||
    pub audit_rust_classes: Vec<String>,                                                                             // | || [O.4] V_185     ||
    /**
     * Canonical Block 4 Rust finite `@audit_contract archetype=` categories (`10`).
     */                                                                                                              // | || [O.4] F_186     ||
    pub audit_rust_archetypes: Vec<String>,                                                                          // | || [O.4] V_186     ||
    /**
     * Canonical Go Block 4 host classes (`go_audit`, `go_mod`..`go_probe`).
     */                                                                                                              // | || [O.4] F_187     ||
    pub audit_go_classes: Vec<String>,                                                                               // | || [O.4] V_187     ||
    /**
     * Canonical Block 4 Go finite `@audit_contract archetype=` categories (`8`).
     */                                                                                                              // | || [O.4] F_188     ||
    pub audit_go_archetypes: Vec<String>,                                                                            // | || [O.4] V_188     ||
    /**
     * Canonical main architectural domain tags verified when `domain=` is declared.
     */                                                                                                              // | || [O.4] F_189     ||
    pub audit_domain_tags: Vec<String>,                                                                              // | || [O.4] V_189     ||
    /**
     * Canonical 4x4 epistemic proof sections (`always_pass`..`emergence`).
     */                                                                                                              // | || [O.4] F_190     ||
    pub audit_proof_sections: Vec<String>,                                                                           // | || [O.4] V_190     ||
    /**
     * Canonical Block 4 4-Signal Quad states (`CLEAR:+1`..`TRIPWIRE:NULL`).
     */                                                                                                              // | || [O.4] F_191     ||
    pub audit_signal_states: Vec<String>,                                                                            // | || [O.4] V_191     ||
    /**
     * Core `@audit_contract` keys verified against active Block 4 QA checks.
     */                                                                                                              // | || [O.4] F_192     ||
    pub audit_contract_keys: Vec<String>,                                                                            // | || [O.4] V_192     ||
    /**
     * Failure status string reported for broken/dishonest Block 5 Closing (`NULL:ERROR`).
     */                                                                                                              // | || [O.4] F_193     ||
    pub closing_tier_failed: String,                                                                                 // | || [O.4] V_193     ||
    /**
     * Advisory tier string reported for valid legacy Block 5 sections (`-1:OUTDATED`).
     */                                                                                                              // | || [O.4] F_194     ||
    pub closing_tier_outdated: String,                                                                               // | || [O.4] V_194     ||
    /**
     * Canonical closing conformance token for clean skeleton mode (`0:MINIMAL`).
     */                                                                                                              // | || [O.4] F_195     ||
    pub closing_tier_minimal: String,                                                                                // | || [O.4] V_195     ||
    /**
     * Target tier string reported for full `143`-col Block 5 Closing Output (`+1:STANDARD`).
     */                                                                                                              // | || [O.4] F_196     ||
    pub closing_tier_standard: String,                                                                               // | || [O.4] V_196     ||
    /**
     * Minimum gate requiring a `BLOCK 5:` banner.
     */                                                                                                              // | || [O.4] F_197     ||
    pub closing_require_block5: bool,                                                                                // | || [O.4] V_197     ||
    /**
     * Minimum gate requiring a `143`-col Sovereign Closing Frame.
     */                                                                                                              // | || [O.4] F_198     ||
    pub closing_require_frame_140: bool,                                                                             // | || [O.4] V_198     ||
    /**
     * Minimum gate requiring `C.0:` Closing Index inside Block 5.
     */                                                                                                              // | || [O.4] F_199     ||
    pub closing_require_closing_map: bool,                                                                           // | || [O.4] V_199     ||
    /**
     * Minimum gate requiring non-empty Block 5 rooms (`C.1..C.N`).
     */                                                                                                              // | || [O.4] F_200     ||
    pub closing_require_non_empty: bool,                                                                             // | || [O.4] V_200     ||
    /**
     * Permits clean minimal skeleton Block 5 buffers (`0:MINIMAL`) when zero errors exist.
     */                                                                                                              // | || [O.4] F_201     ||
    pub closing_allow_minimal_skeleton: bool,                                                                        // | || [O.4] V_201     ||
    /**
     * Full standard gate requiring `AUDIT --> CLOSING` flow handoff.
     */                                                                                                              // | || [O.4] F_202     ||
    pub closing_require_flow_gate: bool,                                                                             // | || [O.4] V_202     ||
    /**
     * Full standard gate requiring dual-audience WHY prose inside Block 5.
     */                                                                                                              // | || [O.4] F_203     ||
    pub closing_require_dual_audience: bool,                                                                         // | || [O.4] V_203     ||
    /**
     * Full standard gate requiring declared `@closing_contract` handshake.
     */                                                                                                              // | || [O.4] F_204     ||
    pub closing_require_contract: bool,                                                                              // | || [O.4] V_204     ||
    /**
     * Honesty gate rejecting any contradiction between `@closing_contract` and Block 5.
     */                                                                                                              // | || [O.4] F_205     ||
    pub closing_require_contract_honesty: bool,                                                                      // | || [O.4] V_205     ||
    /**
     * Firewall gate rejecting Block 1..4 sections leaked inside Block 5.
     */                                                                                                              // | || [O.4] F_206     ||
    pub closing_forbid_block_leakage: bool,                                                                          // | || [O.4] V_206     ||
    /**
     * Full standard gate requiring all 4 explicit `T4` switch positions.
     */                                                                                                              // | || [O.4] F_207     ||
    pub closing_require_t4_positions: bool,                                                                          // | || [O.4] V_207     ||
    /**
     * Required Block 5 flow-handoff tokens (`AUDIT`, `CLOSING`, `T4`).
     */                                                                                                              // | || [O.4] F_208     ||
    pub closing_flow_markers: Vec<String>,                                                                           // | || [O.4] V_208     ||
    /**
     * Core `@closing_contract` keys verified against live Block 5 output ports.
     */                                                                                                              // | || [O.4] F_209     ||
    pub closing_contract_keys: Vec<String>,                                                                          // | || [O.4] V_209     ||
    /**
     * Canonical TOML Closing Block host classes (`toml_closing`, `cargo_closing`).
     */                                                                                                              // | || [O.4] F_210     ||
    pub closing_toml_classes: Vec<String>,                                                                           // | || [O.4] V_210     ||
    /**
     * Canonical general-TOML Closing subclasses (`data`, `config`, ..., `ledger`).
     */                                                                                                              // | || [O.4] F_211     ||
    pub closing_toml_subclasses: Vec<String>,                                                                        // | || [O.4] V_211     ||
    /**
     * Canonical Cargo-strict Closing subclasses (`manifest`, `config`).
     */                                                                                                              // | || [O.4] F_212     ||
    pub closing_cargo_subclasses: Vec<String>,                                                                       // | || [O.4] V_212     ||
    /**
     * Canonical Slate Closing Block host classes (`slate_closing`).
     */                                                                                                              // | || [O.4] F_213     ||
    pub closing_slate_classes: Vec<String>,                                                                          // | || [O.4] V_213     ||
    /**
     * Canonical Slate Closing subclasses (`cargo_manifest`, `cargo_config`, `cmake`).
     */                                                                                                              // | || [O.4] F_214     ||
    pub closing_slate_subclasses: Vec<String>,                                                                       // | || [O.4] V_214     ||
    /**
     * Canonical CMake Closing Block host classes (`cmake_orchestrator`, `cmake_module`).
     */                                                                                                              // | || [O.4] F_215     ||
    pub closing_cmake_classes: Vec<String>,                                                                          // | || [O.4] V_215     ||
    /**
     * Canonical C/C++ Closing Block host classes (`c_header`..`cpp_probe`).
     */                                                                                                              // | || [O.4] F_216     ||
    pub closing_c_classes: Vec<String>,                                                                              // | || [O.4] V_216     ||
    /**
     * Canonical Block 5 C/C++ finite `@closing_contract archetype=` categories (`8`).
     */                                                                                                              // | || [O.4] F_217     ||
    pub closing_c_archetypes: Vec<String>,                                                                           // | || [O.4] V_217     ||
    /**
     * Canonical Block 5 C/C++ finite `@closing_contract role=` categories (`12`).
     */                                                                                                              // | || [O.4] F_218     ||
    pub closing_c_roles: Vec<String>,                                                                                // | || [O.4] V_218     ||
    /**
     * Canonical Block 5 C/C++ finite `@closing_contract lifecycle=` categories (`6`).
     */                                                                                                              // | || [O.4] F_219     ||
    pub closing_c_lifecycles: Vec<String>,                                                                           // | || [O.4] V_219     ||
    /**
     * Canonical Rust Closing Block host classes (`rust_closing`, `rust_lib`..`rust_probe`).
     */                                                                                                              // | || [O.4] F_220     ||
    pub closing_rust_classes: Vec<String>,                                                                           // | || [O.4] V_220     ||
    /**
     * Canonical Block 5 Rust finite `@closing_contract archetype=` categories (`8`).
     */                                                                                                              // | || [O.4] F_221     ||
    pub closing_rust_archetypes: Vec<String>,                                                                        // | || [O.4] V_221     ||
    /**
     * Canonical Block 5 Rust finite `@closing_contract role=` categories (`9`).
     */                                                                                                              // | || [O.4] F_222     ||
    pub closing_rust_roles: Vec<String>,                                                                             // | || [O.4] V_222     ||
    /**
     * Canonical Block 5 Rust finite `@closing_contract lifecycle=` categories (`5`).
     */                                                                                                              // | || [O.4] F_223     ||
    pub closing_rust_lifecycles: Vec<String>,                                                                        // | || [O.4] V_223     ||
    /**
     * Canonical Go Closing Block host classes (`go_closing`, `go_mod`..`go_probe`).
     */                                                                                                              // | || [O.4] F_224     ||
    pub closing_go_classes: Vec<String>,                                                                             // | || [O.4] V_224     ||
    /**
     * Canonical Block 5 Go finite `@closing_contract archetype=` categories (`6`).
     */                                                                                                              // | || [O.4] F_225     ||
    pub closing_go_archetypes: Vec<String>,                                                                          // | || [O.4] V_225     ||
    /**
     * Canonical Block 5 Go finite `@closing_contract role=` categories (`7`).
     */                                                                                                              // | || [O.4] F_226     ||
    pub closing_go_roles: Vec<String>,                                                                               // | || [O.4] V_226     ||
    /**
     * Canonical Block 5 Go finite `@closing_contract lifecycle=` categories (`4`).
     */                                                                                                              // | || [O.4] F_227     ||
    pub closing_go_lifecycles: Vec<String>,                                                                          // | || [O.4] V_227     ||
}                                                                                                                  // ==| || [O.4] RSET_END  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Lists every ruler setting in one clear table so loaders and checkers agree on names.   : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Keeps `RuleSource`, `RuleSet`, `SchemaFlightCard` (20B), and `SchemaProofSheet`  : || [O.5] INTERMED  ||
// ||   :   (16B) strictly inside Block 2 before Block 3 implements methods, `HygieneRulers`, and ruler evaluators.     : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-4A (`0x01`) downward-DAG schema anchoring `core::HygieneRulers`    : || [O.5] ENGINE    ||
// ||   :   with zero upward dependencies and exact `E-RULE-0101..0104` Tryte5 diagnostic mappings.                     : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true                      : || [O.6] POSTURE   ||
// ||   : @intake_posture+ no_leak=true | audience=tri | schema_tier=standard | subsections=5 | groups=5                : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | RuleSource, RuleSet & HygieneRulers Impl  | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Provenance/Tags | [B.2] HygieneRulers | [B.3] Eval Status | [B.4] WHY/Gate    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION ]---------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] Schema Accessors : `is_rev5_schema`, `RuleSource::describe`, 24-tag projection.    | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] HygieneRulers    : `impl HygieneRulers for RuleSet` breaking core/rules cycle.     | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Schema Evaluator : `eval_schema_status` checking ruler bounds, verdicts & tags.    | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate : Pure Y-Space schema logic free of tests or disk I/O.            | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Revision Predicate, Provenance Formatter & 24-Tag Projection | Z=0 ACCESSORS ]----------------+ || [B.1] ACCESSORS ||
// || | DOC: WHAT - Exposes `is_rev5_schema`, `RuleSource::describe`, and `RuleSet::all_standard_metadata_tags`.        | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Supplies canonical metadata tag lists and human-readable rule provenance without duplicating keys.  | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Zero panics; borrows `RuleSet` slices cleanly into a single ordered `Vec<&str>`.                    | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Schema Revision & Provenance Methods ([MIN/REQ]) ]------------------------------------------------- | || [B.1.1] METHODS ||
// || | - - [ Group B.1.1.a: Rev-5 Check, RuleSource::describe & 24 Standard Metadata Tags ] - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
/**
 * Checks whether the compiled rules schema revision matches canonical Rev 5.
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `true` when `RULES_SCHEMA_REV == 5`; otherwise `false`.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics. Locked to `5` by Block 4 `[A.1]` compile-time calipers.
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0100 | Tryte5 Proceed (246)]`: `true` confirms Rev-5 schema compatibility.
 * - `[E-RULE-0104 | Tryte5 Halt (243)]`: `false` trips [`eval_schema_status`] fail-closed.
 */                                                                                                                  // | || [B.1] DOC_REV   ||
#[must_use]                                                                                                          // | || [B.1] MU_REV    ||
pub const fn is_rev5_schema() -> bool {                                                                              // | || [B.1] FN_REV    ||
    RULES_SCHEMA_REV == 5                                                                                          // ==| || [B.1] REV_RET   ||
}                                                                                                                    // | || [B.1] FN_REVE   ||
impl RuleSource {                                                                                                    // | || [B.1] IMPL_RS   ||
    /**
     * Formats a compact ASCII provenance descriptor for `[TRACE]` and telemetry banners.
     *
     * # Arguments
     * - `&self`: Borrowed [`RuleSource`] describing how the active [`RuleSet`] was loaded.
     *
     * # Returns
     * `"builtin-rev5"` for [`RuleSource::BuiltinRev5`] or `"disk-parity(<dir>)"` for
     * [`RuleSource::DiskParity`].
     *
     * # Panics & Invariants
     * Never panics. Always returns a non-empty provenance string checked by [`schema_self_audit`].
     *
     * # Diagnostic & DAR Codes
     * - `[T-RULE-0100 | Tryte5 Proceed (246)]`: Clean provenance string emitted in audit telemetry.
     * - `[E-RULE-0104 | Tryte5 Halt (243)]`: Self-audit fails if descriptor formatting drifts.
     */                                                                                                              // | || [B.1] DOC_DESC  ||
    #[must_use]                                                                                                      // | || [B.1] MU_DESC   ||
    pub fn describe(&self) -> String {                                                                               // | || [B.1] FN_DESC   ||
        match self {                                                                                                 // | || [B.1] DESC_M    ||
            RuleSource::BuiltinRev5 => "builtin-rev5".to_string(),                                                   // | || [B.1] DESC_B    ||
            RuleSource::DiskParity(dir) => format!("disk-parity({})", dir.display()),                                // | || [B.1] DESC_D    ||
        }                                                                                                            // | || [B.1] DESC_ME   ||
    }                                                                                                                // | || [B.1] FN_DESCE  ||
}                                                                                                                    // | || [B.1] IMPL_RSE  ||
impl RuleSet {                                                                                                       // | || [B.1] IMPL_RSET ||
    /**
     * Collects all 24 canonical Block 1 metadata tag keys required for `+1:STANDARD`.
     *
     * # Arguments
     * - `&self`: Borrowed [`RuleSet`] owning the seven `meta_m1..m7` tag groups.
     *
     * # Returns
     * An ordered `Vec<&str>` borrowing every tag slice across `meta_m1_id_tags` through
     * `meta_m7_seal_tags` (`24` entries on canonical Rev-5 rulebooks).
     *
     * # Panics & Invariants
     * Never panics. Preserves exact `M.1 -> M.7` group order without cloning tag strings.
     *
     * # Diagnostic & DAR Codes
     * - `[T-RULE-0100 | Tryte5 Proceed (246)]`: Exact `24`-tag count verified by schema checks.
     * - `[E-RULE-0103 | Tryte5 TrapParityCrc (251)]`: Count diverging from `24` rolls back.
     */                                                                                                              // | || [B.1] DOC_TAGS  ||
    #[must_use]                                                                                                      // | || [B.1] MU_TAGS   ||
    pub fn all_standard_metadata_tags(&self) -> Vec<&str> {                                                          // | || [B.1] FN_TAGS   ||
        self.meta_m1_id_tags                                                                                         // | || [B.1] TAG_1     ||
            .iter()                                                                                                  // | || [B.1] TAG_1I    ||
            .chain(self.meta_m2_ver_tags.iter())                                                                     // | || [B.1] TAG_2     ||
            .chain(self.meta_m3_time_tags.iter())                                                                    // | || [B.1] TAG_3     ||
            .chain(self.meta_m4_sys_tags.iter())                                                                     // | || [B.1] TAG_4     ||
            .chain(self.meta_m5_seam_tags.iter())                                                                    // | || [B.1] TAG_5     ||
            .chain(self.meta_m6_kjv_tags.iter())                                                                     // | || [B.1] TAG_6     ||
            .chain(self.meta_m7_seal_tags.iter())                                                                    // | || [B.1] TAG_7     ||
            .map(String::as_str)                                                                                     // | || [B.1] TAG_MAP   ||
            .collect()                                                                                               // | || [B.1] TAG_COL   ||
    }                                                                                                                // | || [B.1] FN_TAGSE  ||
}                                                                                                                    // | || [B.1] IMPL_END  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Downward HygieneRulers Trait Bridge for RuleSet | Z=0 TRAIT BRIDGE ]------------------------+ || [B.2] BRIDGE    ||
// || | DOC: WHAT - Implements Rung-3 `crate::core::HygieneRulers` directly on Rung-4 `RuleSet`.                        | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Permanently breaks the former `core <-> rules` cycle without changing caller ergonomics.            | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Thin const-cost field projections matching every method on `HygieneRulers` cleanly.                 | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Trait Implementation Bridging RuleSet Into Core Hygiene ([MIN/REQ]) ]------------------------------ | || [B.2.1] IMPL_HR ||
// || | - - [ Group B.2.1.a: Eleven Zero-Allocation Field Accessors ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
impl HygieneRulers for RuleSet {                                                                                     // | || [B.2] HR_IMPL   ||
    fn ascii_only(&self) -> bool { self.ascii_only }                                                                 // | || [B.2] HR_01     ||
    fn require_5block(&self) -> bool { self.require_5block }                                                         // | || [B.2] HR_02     ||
    fn required_block_count(&self) -> usize { self.required_blocks.len() }                                           // | || [B.2] HR_03     ||
    fn required_block_at(&self, idx: usize) -> &str { &self.required_blocks[idx] }                                   // | || [B.2] HR_04     ||
    fn banner_cols(&self) -> usize { self.banner_cols }                                                              // | || [B.2] HR_05     ||
    fn max_line_cols(&self) -> usize { self.max_line_cols }                                                          // | || [B.2] HR_06     ||
    fn vault_cols(&self) -> usize { self.vault_cols }                                                                // | || [B.2] HR_07     ||
    fn adoc_max_line_cols(&self) -> usize { self.adoc_max_line_cols }                                                // | || [B.2] HR_08     ||
    fn adoc_ceiling_cols(&self) -> usize { self.adoc_ceiling_cols }                                                  // | || [B.2] HR_09     ||
    fn adoc_allow_closed_legacy(&self) -> bool { self.adoc_allow_closed_legacy }                                     // | || [B.2] HR_10     ||
    fn md_ceiling_cols(&self) -> usize { self.md_ceiling_cols }                                                      // | || [B.2] HR_11     ||
}                                                                                                                  // ==| || [B.2] HR_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Schema Geometry & Quota Evaluator | Z=0 EVALUATOR ]-------------------------------------------+ || [B.3] EVALUATOR ||
// || | DOC: WHAT - Evaluates ruler widths, verdict presence, and 24-tag quotas onto `(SchemaStatus, Option<Code>)`.    | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives Block 4 Proof Sheets and Block 5 Commit Gates one deterministic, non-panicking schema check.  | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Pure read-only inspection returning `E-RULE-0101`, `E-RULE-0102`, `E-RULE-0103`, or `Proceed`.      | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: RuleSet Structural Invariant Evaluator ([STD]) ]--------------------------------------------------- | || [B.3.1] EVAL_FN ||
// || | - - [ Group B.3.1.a: Bounds, Verdict & Metadata-Tag Classifier ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/**
 * Evaluates a [`RuleSet`] for structural ruler, verdict, and metadata-tag integrity.
 *
 * # Arguments
 * - `rules`: Reference to the [`RuleSet`] checked for Rev-5 geometry, verdict, and tag invariants.
 *
 * # Returns
 * A `(SchemaStatus, Option<OmniDiagCode>)` tuple pairing the quad-state T4 status with the exact
 * structured diagnostic code on rollback/halt (or `None` on `Proceed` / `Await`).
 *
 * # Panics & Invariants
 * Never panics. Pure read-only check verifying `0 < banner <= max_line <= vault`,
 * `vault_inner_cols + vault_gutter_cols == vault_cols`, `5` required blocks, non-empty verdicts,
 * and `24` standard metadata tags.
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0100 | Tryte5 Proceed (246)]`: Nominal `80 / 100 / 143` rulers, 5 blocks, 24 tags.
 * - `[I-RULE-0100 | Tryte5 Await (245)]`: Valid custom non-`80/100/143` ruler override.
 * - `[E-RULE-0101 | Tryte5 TrapBounds (249)]`: Inverted, zero, or misaligned ruler widths.
 * - `[E-RULE-0102 | Tryte5 NullSentinel (255)]`: Empty verdict or `required_blocks.len() != 5`.
 * - `[E-RULE-0103 | Tryte5 TrapParityCrc (251)]`: Standard metadata tag count != `24`.
 * - `[E-RULE-0104 | Tryte5 Halt (243)]`: Schema revision pin is not Rev 5.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub fn eval_schema_status(rules: &RuleSet) -> (SchemaStatus, Option<OmniDiagCode>) {                                 // | || [B.3] FN_EV     ||
    if !is_rev5_schema() {                                                                                           // | || [B.3] EV_R0     ||
        return (SchemaStatus::Halt, Some(DIAG_RULE_SCHEMA_SELF_AUDIT));                                              // | || [B.3] EV_R1     ||
    }                                                                                                                // | || [B.3] EV_RE     ||
    if rules.banner_cols == 0                                                                                        // | || [B.3] EV_W0     ||
        || rules.max_line_cols < rules.banner_cols                                                                   // | || [B.3] EV_W1     ||
        || rules.vault_cols < rules.max_line_cols                                                                    // | || [B.3] EV_W2     ||
        || rules.vault_inner_cols + rules.vault_gutter_cols != rules.vault_cols                                      // | || [B.3] EV_W3     ||
    {                                                                                                                // | || [B.3] EV_W4     ||
        return (SchemaStatus::Rollback, Some(DIAG_RULE_SCHEMA_BAD_RULER));                                           // | || [B.3] EV_W5     ||
    }                                                                                                                // | || [B.3] EV_WE     ||
    if rules.verdict_proceed.is_empty()                                                                              // | || [B.3] EV_V0     ||
        || rules.verdict_await.is_empty()                                                                            // | || [B.3] EV_V1     ||
        || rules.verdict_rollback.is_empty()                                                                         // | || [B.3] EV_V2     ||
        || rules.verdict_halt.is_empty()                                                                             // | || [B.3] EV_V3     ||
        || rules.required_blocks.len() != SCHEMA_EXPECTED_BLOCKS                                                     // | || [B.3] EV_V4     ||
    {                                                                                                                // | || [B.3] EV_V5     ||
        return (SchemaStatus::Rollback, Some(DIAG_RULE_SCHEMA_EMPTY_VERDICT));                                       // | || [B.3] EV_V6     ||
    }                                                                                                                // | || [B.3] EV_VE     ||
    if rules.all_standard_metadata_tags().len() != SCHEMA_EXPECTED_META_TAGS {                                       // | || [B.3] EV_T0     ||
        return (SchemaStatus::Rollback, Some(DIAG_RULE_SCHEMA_TAG_DRIFT));                                           // | || [B.3] EV_T1     ||
    }                                                                                                                // | || [B.3] EV_TE     ||
    if rules.vault_cols != 143 || rules.banner_cols != 80 || rules.max_line_cols != 100 {                            // | || [B.3] EV_C0     ||
        return (SchemaStatus::Await, None);                                                                          // | || [B.3] EV_C1     ||
    }                                                                                                                // | || [B.3] EV_CE     ||
    (SchemaStatus::Proceed, None)                                                                                  // ==| || [B.3] EV_OK     ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Keeps the rulebook blueprint clean, readable, and checked against impossible widths.   : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Implements `RuleSource::describe`, `all_standard_metadata_tags`,                 : || [B.4] INTERMED  ||
// ||   :   `impl HygieneRulers for RuleSet`, and `eval_schema_status` with zero disk I/O or upward crate imports.      : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-4A (`0x01`) Y-Space schema leaf resolving Surface 0 (`core` <->    : || [B.4] ENGINE    ||
// ||   :   `rules` cycle) cleanly via downward trait inversion and structured `E-RULE-0101..0104` Tryte5 codes.        : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | archetype=operational | subsystems=3 | zero_deps=true                    : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri | schema_tier=standard                         : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ subsections=3 | groups=3                                                                      : || [B.4] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [Z:+1] 4x4 FRACTAL QA | AUDIT --> CLOSING | Rung-4A Schema QA    | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Calipers | [A.2] Self-Audit | [A.3] Triad | [A.4] Tests | [A.5] Proof | [A.6]    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: Audit Index & Rung-4A Schema QA Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 INDEX ]----------------+ || [A.0] QA MAP    ||
// || | - [A.1]   [VERIFY]   Calipers    : 7 compile-time assertions (Rev 5, `0x01`, `ERROR/CORE_SEALED`, 20B & 16B).   | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Self-Audit  : Non-destructive `schema_self_audit` proving Rev 5 & `RuleSource::describe`.  | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `schema_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP` pointers.       | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Unit Suite  : 4-section inline `#[cfg(test)]` suite covering nominal, faults & PODs.       | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `schema_proof_sheet` (16B POD, 1x eval, `0x01` baton relay).      | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & verified `@audit_contract` (`AUDIT --> CLOSING`).         | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Compile-Time Calipers & Downward Seal Locks | Z=0 STATIC ASSERTS ]----------------+ || [A.1] CALIPERS  ||
// || | DOC: WHAT - Locks Rev 5, baton `0x01`, `ERROR_SEALED == 1`, `CORE_SEALED == 1`, 20B Card & 16B ProofSheet.      | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Any ABI shift, padding insertion, or unsealed lower rung breaks compilation before tests run.       | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Seven compile-time `const _: () = assert!(...)` calipers + `schema_static_proof`.                   | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static ABI, Baton & Downward Seal Calipers ([MIN/REQ]) ]------------------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Seven Compile-Time Layout & Seal Locks ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(RULES_SCHEMA_REV == 5);                                                                        // | || [A.1] SA_REV    ||
const _: () = assert!(SCHEMA_BATON_BIT == 0x01);                                                                     // | || [A.1] SA_BTN    ||
const _: () = assert!(ERROR_SEALED == 1);                                                                            // | || [A.1] SA_R1     ||
const _: () = assert!(CORE_SEALED == 1);                                                                             // | || [A.1] SA_R3     ||
const _: () = assert!(SCHEMA_EXPECTED_META_TAGS == 24 && SCHEMA_EXPECTED_BLOCKS == 5);                               // | || [A.1] SA_QUOTA  ||
const _: () = assert!(core::mem::size_of::<SchemaFlightCard>() == 20);                                               // | || [A.1] SA_FC20   ||
const _: () = assert!(core::mem::size_of::<SchemaProofSheet>() == 16);                                             // ==| || [A.1] SA_PS16   ||
/**
 * Compile-time proof gate returning `true` when all static calipers for `rules::schema` hold.
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `true` when `is_rev5_schema()`, `SCHEMA_BATON_BIT == 0x01`, `ERROR_SEALED == 1`, and
 * `CORE_SEALED == 1`; otherwise `false`.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics. Mirrors the seven Block 4 `[A.1]` compile-time `assert!` locks.
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0100 | Tryte5 Proceed (246)]`: `true` confirms Rung-4A static pins & downward seals.
 * - `[E-RULE-0104 | Tryte5 Halt (243)]`: `false` triggers fail-closed self-audit halt.
 */                                                                                                                  // | || [A.1] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.1] MU_SP     ||
pub const fn schema_static_proof() -> bool {                                                                         // | || [A.1] FN_SP     ||
    is_rev5_schema() && SCHEMA_BATON_BIT == 0x01 && ERROR_SEALED == 1 && CORE_SEALED == 1                          // ==| || [A.1] SP_RET    ||
}                                                                                                                    // | || [A.1] FN_SPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Non-Destructive Schema Self-Audit | Z=0 SELF_AUDIT ]----------------------------+ || [A.2] SELF_AUD  ||
// || | DOC: WHAT - Verifies Rev 5 pin, `RuleSource::describe` formatting, and `DIAG_RULE_SCHEMA_*` tag codes.          | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Rung-4A schema invariants hold cleanly before `builtin`, loaders, and `rules/mod.rs` run.  | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Pure O(1) in-memory probe with zero disk I/O and zero global mutation.                              | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive In-Memory Schema Self-Audit ([MIN/REQ]) ]------------------------------------------ | || [A.2.1] PROBES  ||
// || | - - [ Group A.2.1.a: Revision, Provenance & Code Prefix Probe ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * Verifies schema leaf invariants for `rules::schema`.
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `Ok(())` when static pins, [`RuleSource::describe`] strings, and `DIAG_RULE_SCHEMA_*` subcodes
 * (`101`, `104`) all match Rev-5 schema expectations.
 *
 * # Errors
 * Returns `Err(&'static str)` carrying `E-RULE-0104` if the revision pin, source descriptor,
 * or diagnostic code range drifts.
 *
 * # Panics & Invariants
 * Never panics. Pure O(1) in-memory probe with zero disk I/O and zero global mutation.
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0100 | Tryte5 Proceed (246)]`: `Ok(())` when Rung-4A schema invariants hold.
 * - `[E-RULE-0104 | Tryte5 Halt (243)]`: Returned on any static pin, provenance, or subcode drift.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn schema_self_audit() -> Result<(), &'static str> {                                                             // | || [A.2] FN_SA     ||
    if !schema_static_proof()                                                                                        // | || [A.2] SA_C0     ||
        || RuleSource::BuiltinRev5.describe() != "builtin-rev5"                                                      // | || [A.2] SA_C1     ||
        || RuleSource::DiskParity(PathBuf::from("rules")).describe() != "disk-parity(rules)"                         // | || [A.2] SA_C2     ||
        || DIAG_RULE_SCHEMA_BAD_RULER.subcode != 101                                                                 // | || [A.2] SA_C3     ||
        || DIAG_RULE_SCHEMA_SELF_AUDIT.subcode != 104                                                                // | || [A.2] SA_C4     ||
    {                                                                                                                // | || [A.2] SA_CB     ||
        return Err("rules::schema self-audit failed: revision pin or source drifted (E-RULE-0104)");                 // | || [A.2] SA_ERR    ||
    }                                                                                                                // | || [A.2] SA_CE     ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Signal Triad Gate & DAR Map | AUDIT --> CLOSING ]-----------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `schema_triad_gate` over `Option<&RuleSet>` and pins 4-Signal Quad + O(1) `DAR_MAP`.           | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) on self-audit failure before evaluating any caller-supplied `RuleSet`.        | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `schema_self_audit()` once, then evaluates `rules` or returns `Proceed` on `None`.            | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Schema Signal Triad Gate & DAR Map ([STD]) ]------------------------------------------------------- | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: Triad Interlock & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/**
 * Runs the `rules::schema` Signal Triad gate over an optional [`RuleSet`].
 *
 * # Arguments
 * - `rules`: Optional [`RuleSet`] evaluated against ruler, verdict, and 24-tag invariants (`None`
 *   returns `Proceed` once self-audit clears).
 *
 * # Returns
 * A [`SchemaStatus`] quad-state verdict (`Proceed`, `Await`, `Rollback`, or `Halt`).
 *
 * # Panics & Invariants
 * Never panics. Fails closed to `SchemaStatus::Halt` whenever [`schema_self_audit`] fails.
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0100 | Tryte5 Proceed (246)]`: Clean nominal ruleset or `None` with passing audit.
 * - `[I-RULE-0100 | Tryte5 Await (245)]`: Valid custom non-`80/100/143` ruler override.
 * - `[E-RULE-0101..0103 | Tryte5 249..=255]`: `Rollback` on ruler, verdict, or tag drift.
 * - `[E-RULE-0104 | Tryte5 Halt (243)]`: `Halt` when [`schema_self_audit`] trips fail-closed.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn schema_triad_gate(rules: Option<&RuleSet>) -> SchemaStatus {                                                  // | || [A.3] FN_TG     ||
    if schema_self_audit().is_err() {                                                                                // | || [A.3] TG_SA     ||
        return SchemaStatus::Halt;                                                                                   // | || [A.3] TG_HALT   ||
    }                                                                                                                // | || [A.3] TG_SAE    ||
    match rules {                                                                                                    // | || [A.3] TG_M      ||
        Some(r) => eval_schema_status(r).0,                                                                          // | || [A.3] TG_SOME   ||
        None => SchemaStatus::Proceed,                                                                               // | || [A.3] TG_NONE   ||
    }                                                                                                              // ==| || [A.3] TG_ME     ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Rung-4A Schema Signal Semantics                     | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=20B_16B_seals@R20 | A.2=schema_self_audit@R10 | A.3=triad_gate@R15 | A.4=unit_suite@R5           | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Four-Section Inline Schema Unit Suite | Z=0 UNIT_TESTS ]--------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Runs 4 inline tests covering provenance, fault inversion, HygieneRulers trait & Proof Sheet PODs.   | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Rung-4A schema invariants and `E-RULE-0101..0104` hold locally before sibling leaves run.  | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]`; zero disk I/O and zero upward imports.                      | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Inline Schema Unit Tests ([STD]) ]---------------------------------------------------- | || [A.4.1] UNIT_MOD||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] CLIPPY    ||
mod tests {                                                                                                          // | || [A.4] MOD_OPEN  ||
    use super::*;                                                                                                    // | || [A.4] USE_SUPER ||
    /**
     * Sec 1 (`Always Pass`): verifies Rev 5 pin, provenance descriptor, 24 tags, and baseline eval.
     *
     * Traceability: Block 3 `[B.1]` `is_rev5_schema`, `RuleSource::describe`,
     * `RuleSet::all_standard_metadata_tags`, and `[B.3]` `eval_schema_status`.
     *
     * # Arguments
     * None.
     *
     * # Returns
     * `()` after asserting Rev 5, `"builtin-rev5"`, `24` metadata tags, and `Proceed`.
     *
     * # Panics & Invariants
     * Panics only on test assertion failure if Rev-5 baseline provenance or tag counts regress.
     *
     * # Diagnostic & DAR Codes
     * - `[T-RULE-0100 | Tryte5 Proceed (246)]`: Verified baseline returns `(Proceed, None)`.
     */                                                                                                              // | || [A.4] T1_DOC    ||
    #[test]                                                                                                          // | || [A.4] T1_ATTR   ||
    fn test_schema_sec1_always_pass_provenance_and_builtin_eval() {                                                  // | || [A.4] SEC1_PASS ||
        let base = RuleSet::builtin_rev5();                                                                          // | || [A.4] T1_BASE   ||
        assert!(is_rev5_schema());                                                                                   // | || [A.4] T1_REV    ||
        assert_eq!(RuleSource::BuiltinRev5.describe(), "builtin-rev5");                                              // | || [A.4] T1_DESC   ||
        assert_eq!(base.all_standard_metadata_tags().len(), 24);                                                     // | || [A.4] T1_TAGS   ||
        assert_eq!(eval_schema_status(&base), (SchemaStatus::Proceed, None));                                        // | || [A.4] T1_EVAL   ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Sec 2 (`Never Fail`): verifies bad rulers, empty verdicts, and missing tags fail with codes.
     *
     * Traceability: Block 3 `[B.3]` `eval_schema_status` and Block 4 `[A.5]` `schema_proof_sheet`.
     *
     * # Arguments
     * None.
     *
     * # Returns
     * `()` after asserting `Rollback` with `E-RULE-0101..0103` and withheld Proof Sheet baton `0`.
     *
     * # Panics & Invariants
     * Panics only on test assertion failure if tampered schema rules pass or return wrong subcodes.
     *
     * # Diagnostic & DAR Codes
     * - `[E-RULE-0101 | Tryte5 TrapBounds (249)]`: Verified on `banner_cols = 120` (`101`).
     * - `[E-RULE-0102 | Tryte5 NullSentinel (255)]`: Verified on cleared `verdict_halt`.
     * - `[E-RULE-0103 | Tryte5 TrapParityCrc (251)]`: Verified on popped `meta_m7_seal_tags`.
     */                                                                                                              // | || [A.4] T2_DOC    ||
    #[test]                                                                                                          // | || [A.4] T2_ATTR   ||
    fn test_schema_sec2_never_fail_rejects_bad_rulers_and_missing_tags() {                                           // | || [A.4] SEC2_FAIL ||
        let mut bad_w = RuleSet::builtin_rev5();                                                                     // | || [A.4] T2_W0     ||
        bad_w.banner_cols = 120;                                                                                     // | || [A.4] T2_W1     ||
        let exp_w = (SchemaStatus::Rollback, Some(DIAG_RULE_SCHEMA_BAD_RULER));                                      // | || [A.4] T2_W2A    ||
        assert_eq!(eval_schema_status(&bad_w), exp_w);                                                               // | || [A.4] T2_W2     ||
        let mut bad_v = RuleSet::builtin_rev5();                                                                     // | || [A.4] T2_V0     ||
        bad_v.verdict_halt.clear();                                                                                  // | || [A.4] T2_V1     ||
        let exp_v = (SchemaStatus::Rollback, Some(DIAG_RULE_SCHEMA_EMPTY_VERDICT));                                  // | || [A.4] T2_V2A    ||
        assert_eq!(eval_schema_status(&bad_v), exp_v);                                                               // | || [A.4] T2_V2     ||
        let mut bad_t = RuleSet::builtin_rev5();                                                                     // | || [A.4] T2_T0     ||
        bad_t.meta_m7_seal_tags.pop();                                                                               // | || [A.4] T2_T1     ||
        let exp_t = (SchemaStatus::Rollback, Some(DIAG_RULE_SCHEMA_TAG_DRIFT));                                      // | || [A.4] T2_T2A    ||
        assert_eq!(eval_schema_status(&bad_t), exp_t);                                                               // | || [A.4] T2_T2     ||
        let ps_bad = schema_proof_sheet(Some(&bad_w));                                                               // | || [A.4] T2_PSB    ||
        assert_eq!(ps_bad.earned_baton, 0);                                                                          // | || [A.4] T2_PS0    ||
        assert_eq!(ps_bad.escalation_code, 101);                                                                     // | || [A.4] T2_PSC    ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Sec 3 (`Invariants`): verifies `HygieneRulers` trait bridge and custom non-100 `Await` mode.
     *
     * Traceability: Block 3 `[B.2]` `HygieneRulers` impl and `[B.3]` `eval_schema_status`.
     *
     * # Arguments
     * None.
     *
     * # Returns
     * `()` after asserting all trait accessors match Rev-5 and custom width yields `Await`.
     *
     * # Panics & Invariants
     * Panics only on assertion failure if `HygieneRulers` forwarding or `Await` grading drifts.
     *
     * # Diagnostic & DAR Codes
     * - `[T-RULE-0100 | Tryte5 Proceed (246)]`: Verified nominal `80 / 100 / 143` projection.
     * - `[I-RULE-0100 | Tryte5 Await (245)]`: Verified valid custom `max_line_cols = 96`.
     */                                                                                                              // | || [A.4] T3_DOC    ||
    #[test]                                                                                                          // | || [A.4] T3_ATTR   ||
    fn test_schema_sec3_invariants_hygiene_rulers_bridge_and_custom_await() {                                        // | || [A.4] SEC3_INV  ||
        let base = RuleSet::builtin_rev5();                                                                          // | || [A.4] T3_BASE   ||
        let hr: &dyn HygieneRulers = &base;                                                                          // | || [A.4] T3_DYN    ||
        assert!(hr.ascii_only() && hr.require_5block());                                                             // | || [A.4] T3_FLG    ||
        assert_eq!(hr.required_block_count(), 5);                                                                    // | || [A.4] T3_CNT    ||
        assert_eq!(hr.required_block_at(0), "BLOCK 1:");                                                             // | || [A.4] T3_B1     ||
        assert_eq!(hr.banner_cols(), 80);                                                                            // | || [A.4] T3_BAN    ||
        assert_eq!(hr.max_line_cols(), 100);                                                                         // | || [A.4] T3_MAX    ||
        assert_eq!(hr.vault_cols(), 143);                                                                            // | || [A.4] T3_VLT    ||
        let mut custom = RuleSet::builtin_rev5();                                                                    // | || [A.4] T3_C0     ||
        custom.max_line_cols = 96;                                                                                   // | || [A.4] T3_C1     ||
        assert_eq!(eval_schema_status(&custom), (SchemaStatus::Await, None));                                        // | || [A.4] T3_C2     ||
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
     * `()` after asserting `"READY"`, `validity == 1`, `soundness == 1`, `0x01` relay, and commit.
     *
     * # Panics & Invariants
     * Panics only on test assertion failure if end-to-end Rung-4A baton synthesis regresses.
     *
     * # Diagnostic & DAR Codes
     * - `[T-RULE-0100 | Tryte5 Proceed (246)]`: Verified `CLEAR:PROCEED` and `Ok(0x01)` commit.
     */                                                                                                              // | || [A.4] T4_DOC    ||
    #[test]                                                                                                          // | || [A.4] T4_ATTR   ||
    fn test_schema_sec4_emergence_proof_sheet_and_commit_gate() {                                                    // | || [A.4] SEC4_EMER ||
        let base = RuleSet::builtin_rev5();                                                                          // | || [A.4] T4_BASE   ||
        let card = schema_flight_card(Some(&base));                                                                  // | || [A.4] T4_CARD   ||
        let ps = schema_proof_sheet(Some(&base));                                                                    // | || [A.4] T4_PS     ||
        assert!(schema_self_audit().is_ok());                                                                        // | || [A.4] T4_SA     ||
        assert!(is_schema_ready() && schema_status() == "READY");                                                    // | || [A.4] T4_RDY    ||
        assert_eq!(ps.validity, 1);                                                                                  // | || [A.4] T4_VAL    ||
        assert_eq!(ps.soundness, 1);                                                                                 // | || [A.4] T4_SND    ||
        assert_eq!(ps.earned_baton >> 16, SCHEMA_BATON_BIT);                                                         // | || [A.4] T4_BTN    ||
        assert_eq!(project_schema_rail_label(&card), "CLEAR:PROCEED");                                               // | || [A.4] T4_RAIL   ||
        assert!(can_commit_schema_card(&card));                                                                      // | || [A.4] T4_CAN    ||
        assert_eq!(commit_schema_ruleset(&base), Ok(SCHEMA_BATON_BIT));                                              // | || [A.4] T4_CMT    ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Schema Proof Sheet Synthesizer (1x Evaluation) | Z=0 PROOF SYNTHESIS ]--------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `SchemaProofSheet` once (`1x`), interlocking on `ERROR_SEALED` & `CORE_SEALED`.     | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Releases `SCHEMA_BATON_BIT = 0x01` upward to `src/rules/mod.rs` strictly when valid and non-faulted.| || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates Sec 1..4 in one pass; withholds `earned_baton == 0` with `101..=104` on any failure.      | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Schema Proof Sheet Synthesizer ([STD]) ]--------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: Section Verdicts, Executable `schema_proof_sheet` & 0x01 Relay ] - - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates all four proof sections once (`1x`) and synthesizes [`SchemaProofSheet`].
 *
 * # Arguments
 * - `rules`: Optional [`RuleSet`] evaluated against ruler, verdict, and 24-tag invariants (`None`
 *   checks static calipers and [`schema_self_audit`] cleanly).
 *
 * # Returns
 * A fixed 16-byte `#[repr(C)]` [`SchemaProofSheet`] carrying `earned_baton` (`0x01 << 16 | ...`
 * strictly when `validity > 0` and `t4_verdict >= 0`), `criteria_mask`, `escalation_code`, and
 * per-section verdicts.
 *
 * # Panics & Invariants
 * Never panics. Interlocks downward on `ERROR_SEALED == 1` and `CORE_SEALED == 1` in O(1);
 * withholds `earned_baton = 0` with `101..=104` on any failure.
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0100 | Tryte5 Proceed (246)]`: `escalation_code == 0` with `0x01` baton earned.
 * - `[I-RULE-0100 | Tryte5 Await (245)]`: `escalation_code == 0` on valid custom ruler override.
 * - `[E-RULE-0101 | Tryte5 TrapBounds (249)]`: `escalation_code == 101` on invalid ruler widths.
 * - `[E-RULE-0102 | Tryte5 NullSentinel (255)]`: `escalation_code == 102` on missing verdicts.
 * - `[E-RULE-0103 | Tryte5 TrapParityCrc (251)]`: `escalation_code == 103` on tag count != `24`.
 * - `[E-RULE-0104 | Tryte5 Halt (243)]`: `escalation_code == 104` on pin or self-audit trip.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn schema_proof_sheet(rules: Option<&RuleSet>) -> SchemaProofSheet {                                             // | || [A.5] FN_PS     ||
    let sec1: i8 = if schema_static_proof() { 1 } else { -2 };                                                       // | || [A.5] PS_S1     ||
    let sec2: i8 = if schema_self_audit().is_ok() { 1 } else { -2 };                                                 // | || [A.5] PS_S2     ||
    let (s3_stat, diag) = match rules {                                                                              // | || [A.5] PS_S3A    ||
        Some(r) if sec1 > 0 && sec2 > 0 => eval_schema_status(r),                                                    // | || [A.5] PS_S3B    ||
        None if sec1 > 0 && sec2 > 0 => (SchemaStatus::Proceed, None),                                               // | || [A.5] PS_S3C    ||
        _ => (SchemaStatus::Halt, Some(DIAG_RULE_SCHEMA_SELF_AUDIT)),                                                // | || [A.5] PS_S3D    ||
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
        DIAG_RULE_SCHEMA_SELF_AUDIT.subcode                                                                          // | || [A.5] PS_E5     ||
    };                                                                                                               // | || [A.5] PS_EE     ||
    let earned_baton: u32 = if validity > 0 && t4 >= 0 {                                                             // | || [A.5] PS_B0     ||
        (SCHEMA_BATON_BIT << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                                     // ==| || [A.5] PS_B1     ||
    } else {                                                                                                         // | || [A.5] PS_B2     ||
        0                                                                                                            // | || [A.5] PS_B3     ||
    };                                                                                                               // | || [A.5] PS_BE     ||
    SchemaProofSheet {                                                                                               // | || [A.5] PS_LIT    ||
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
// ||   : For Everyday Builders: Checks every rulebook dimension before any file parser starts reading from disk.       : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs 7 compile-time calipers, `schema_self_audit`, Signal Triad, DAR_MAP,       : || [A.6] INTERMED  ||
// ||   :   4-section inline tests, and `schema_proof_sheet` verifying `HygieneRulers` and `E-RULE-0101..0104` codes.   : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-4A (`0x01`) DAR bench interlocking on `ERROR_SEALED` &             : || [A.6] ENGINE    ||
// ||   :   `CORE_SEALED` in O(1), releasing `SCHEMA_BATON_BIT` upward strictly on valid non-faulted Proof Sheets.      : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    [MIN/REQ] Schema Card   : Sandwich `schema_flight_card`, `is_schema_ready` & `schema_status`. | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] Projectors    : Double-Rail, Tryte5 & DiagTag projectors + 4 safe-stop exits.       | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Module Seal   : `RULES_SCHEMA_MODULE_ID`, `SCHEMA_SEALED` baton & A.5 Proof ref.    | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate   : `can_commit_schema_card`, `commit_schema_ruleset` & contract.       | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rd: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.         | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Schema Flight Card & Readiness Probes | Z=0 EXEC ]-----------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `schema_proof_sheet` once (`1x`), populates 20B `SchemaFlightCard` & readiness probes. | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Exposes one O(1) readiness handshake for sibling leaves (`builtin..parity`) and `rules/mod.rs`.     | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `schema_flight_card`, `is_schema_ready`, and `schema_status` delegate cleanly to Block 4 probes.    | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Schema Flight Card & Non-Panicking Readiness Port ([MIN/REQ]) ]------------------------------------ | || [C.1.1] EXEC    ||
// || | - - [ Group C.1.1.a: 20B Flight Card Synthesis & Readiness Probes ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Populates a 20-byte stack [`SchemaFlightCard`] by running [`schema_proof_sheet`] once (`1x`).
 *
 * # Arguments
 * - `rules`: Optional [`RuleSet`] evaluated once to capture metadata tag count and vault width.
 *
 * # Returns
 * A fixed 20-byte `#[repr(C)]` [`SchemaFlightCard`] holding Rev 5, `SCHEMA_BATON_BIT` (`0x01`)
 * when earned, tag/width telemetry, rails, and projected Tryte5 sentinel trunk.
 *
 * # Panics & Invariants
 * Never panics. Delegates evaluation strictly once (`1x`) to Block 4 [`schema_proof_sheet`].
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0100 | Tryte5 Proceed (246)]`: Rev-5 nominal schema clear (`0x01` earned).
 * - `[I-RULE-0100 | Tryte5 Await (245)]`: Valid custom ruler override held calmly (`0x01`).
 * - `[E-RULE-0101 | Tryte5 TrapBounds (249)]`: Ruler width violation (`subcode = 101`).
 * - `[E-RULE-0102 | Tryte5 NullSentinel (255)]`: Empty verdict or block count (`subcode = 102`).
 * - `[E-RULE-0103 | Tryte5 TrapParityCrc (251)]`: Metadata tag count != `24` (`subcode = 103`).
 * - `[E-RULE-0104 | Tryte5 Halt (243)]`: Rev pin or self-audit trip (`subcode = 104`).
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn schema_flight_card(rules: Option<&RuleSet>) -> SchemaFlightCard {                                             // | || [C.1] FN_FC     ||
    let ps = schema_proof_sheet(rules);                                                                              // | || [C.1] FC_PS     ||
    let (meta_tags, v_cols) = match rules {                                                                          // | || [C.1] FC_M0     ||
        Some(r) => (r.all_standard_metadata_tags().len() as u32, r.vault_cols as u32),                               // | || [C.1] FC_M1     ||
        None => (SCHEMA_EXPECTED_META_TAGS as u32, 143),                                                             // | || [C.1] FC_M2     ||
    };                                                                                                               // | || [C.1] FC_ME     ||
    let trunk = match ps.escalation_code {                                                                           // | || [C.1] FC_T0     ||
        0 if ps.t4_verdict == 1 => Tryte5Trunk::Proceed as u8,                                                       // | || [C.1] FC_T1     ||
        0 => Tryte5Trunk::Await as u8,                                                                               // | || [C.1] FC_T2     ||
        101 => Tryte5Trunk::TrapBounds as u8,                                                                        // | || [C.1] FC_T3     ||
        102 => Tryte5Trunk::NullSentinel as u8,                                                                      // | || [C.1] FC_T4     ||
        103 => Tryte5Trunk::TrapParityCrc as u8,                                                                     // | || [C.1] FC_T5     ||
        _ => Tryte5Trunk::Halt as u8,                                                                                // | || [C.1] FC_T6     ||
    };                                                                                                               // | || [C.1] FC_TE     ||
    SchemaFlightCard {                                                                                               // | || [C.1] FC_LIT    ||
        interface_rev: RULES_SCHEMA_REV,                                                                             // | || [C.1] FC_REV    ||
        baton_bit: if ps.earned_baton != 0 { SCHEMA_BATON_BIT } else { 0 },                                          // | || [C.1] FC_BTN    ||
        meta_tag_count: meta_tags,                                                                                   // | || [C.1] FC_TAGS   ||
        vault_cols: v_cols,                                                                                          // | || [C.1] FC_VLT    ||
        macro_cpi: ps.sec2_validate,                                                                                 // | || [C.1] FC_MC     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_MS     ||
        tryte5_trunk: trunk,                                                                                         // | || [C.1] FC_TRK    ||
        reserved: 0,                                                                                                 // | || [C.1] FC_PAD    ||
    }                                                                                                                // | || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Reports whether `rules::schema` passes [`schema_self_audit`] cleanly.
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `true` when [`schema_self_audit`] returns `Ok(())`; `false` on any self-audit failure.
 *
 * # Panics & Invariants
 * Never panics. Non-destructive in-memory probe with zero disk I/O.
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0100 | Tryte5 Proceed (246)]`: `true` when Rung-4A schema self-audit clears.
 * - `[E-RULE-0104 | Tryte5 Halt (243)]`: `false` when revision pin or descriptor checks fail.
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_schema_ready() -> bool {                                                                                   // | || [C.1] FN_RDY    ||
    schema_self_audit().is_ok()                                                                                      // | || [C.1] RDY_B     ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/**
 * Returns a human-readable readiness label for Rung-4A schema diagnostics.
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `"READY"` when [`is_schema_ready`] returns `true`, otherwise `"UNAVAILABLE"`.
 *
 * # Panics & Invariants
 * Never panics. Allocates zero heap memory and returns a static string slice.
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0100 | Tryte5 Proceed (246)]`: `"READY"` when Rung-4A schema leaf is operational.
 * - `[E-RULE-0104 | Tryte5 Halt (243)]`: `"UNAVAILABLE"` when self-audit fails closed.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn schema_status() -> &'static str {                                                                             // | || [C.1] FN_STS    ||
    if is_schema_ready() { "READY" } else { "UNAVAILABLE" }                                                          // | || [C.1] STS_B     ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Live Schema Projectors | Z=0 PROJECT ]-----------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `SchemaFlightCard` onto 4 exits, Double-Rail posture, Tryte5 trunk & `E-RULE-010*` tag.    | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe stopping localizes exact ruler, verdict, or tag drift before committing `0x01` upward.         | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Const projectors walk `Closing <-- Audit <-- Body` onto rails, Tryte5 & `E-RULE-010*` tags.         | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exits & Projection Functions ([MIN/REQ]) ]--------------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits, Double-Rail Label, Tryte5 & DiagTag ] - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Rev 5 schema verified; 24 meta tags & 143-col vault clear -> `T-RULE-0100` )        | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Valid custom ruler override held calmly -> `I-RULE-0100` )                          | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Bad ruler/verdict/tag count -> `E-RULE-0101..0103` -> Closing <-- Audit )           | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Rev pin or self-audit trip -> `E-RULE-0104`, fail-closed halt )                     | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects a [`SchemaFlightCard`] onto its Double-Rail `Macro CPI- : Micro -SI` posture label.
 *
 * # Arguments
 * - `card`: Reference to a 20-byte [`SchemaFlightCard`] synthesized by [`schema_flight_card`].
 *
 * # Returns
 * One of `"TRIP:HALT"`, `"THROW:ROLLBACK"`, `"CLEAR:AWAIT"`, or `"CLEAR:PROCEED"`.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics. Checks fail-closed halt states before rollback, await, proceed.
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0100 | Tryte5 Proceed (246)]`: `"CLEAR:PROCEED"` when nominal Rev-5 schema clears.
 * - `[I-RULE-0100 | Tryte5 Await (245)]`: `"CLEAR:AWAIT"` on valid custom ruler overrides.
 * - `[E-RULE-0101..0103 | Tryte5 Rollback (244)]`: `"THROW:ROLLBACK"` on ruler/verdict/tag drift.
 * - `[E-RULE-0104 | Tryte5 Halt (243)]`: `"TRIP:HALT"` on revision pin or self-audit trip.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_schema_rail_label(card: &SchemaFlightCard) -> &'static str {                                    // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= (SchemaStatus::Halt as i8) {                                          // | || [C.2] PRL_H     ||
        "TRIP:HALT"                                                                                                  // | || [C.2] PRL_HR    ||
    } else if card.micro_si == (SchemaStatus::Rollback as i8) {                                                      // | || [C.2] PRL_R     ||
        "THROW:ROLLBACK"                                                                                             // | || [C.2] PRL_RR    ||
    } else if card.micro_si == (SchemaStatus::Await as i8) {                                                         // | || [C.2] PRL_A     ||
        "CLEAR:AWAIT"                                                                                                // | || [C.2] PRL_AR    ||
    } else {                                                                                                         // | || [C.2] PRL_P     ||
        "CLEAR:PROCEED"                                                                                            // ==| || [C.2] PRL_PR    ||
    }                                                                                                                // | || [C.2] PRL_END   ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Projects a [`SchemaFlightCard`] onto its Tryte5 sentinel trunk byte (`243..=255`).
 *
 * # Arguments
 * - `card`: Reference to a 20-byte [`SchemaFlightCard`] produced by Rung-4A closing probes.
 *
 * # Returns
 * The raw `u8` Tryte5 trunk value stored in `card.tryte5_trunk` (`243..=255`).
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics and performs zero side effects.
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0100 | Tryte5 Proceed (246)]`: `246` on verified nominal Rev-5 schema.
 * - `[I-RULE-0100 | Tryte5 Await (245)]`: `245` on valid custom ruler overrides.
 * - `[E-RULE-0101..0104 | Tryte5 243..=255]`: Fault trunk matching ruler, verdict, tag, or halt.
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_schema_tryte5(card: &SchemaFlightCard) -> u8 {                                                  // | || [C.2] FN_PT5    ||
    card.tryte5_trunk                                                                                              // ==| || [C.2] PT5_RET   ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
/**
 * Projects a [`SchemaFlightCard`] onto its canonical Rung-4A diagnostic tag string.
 *
 * # Arguments
 * - `card`: Reference to a 20-byte [`SchemaFlightCard`] carrying rails and Tryte5 trunk.
 *
 * # Returns
 * A static tag string among `"E-RULE-0104"`, `"E-RULE-0101"`, `"E-RULE-0102"`, `"E-RULE-0103"`,
 * `"I-RULE-0100"`, or `"T-RULE-0100"`.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics. Prioritizes fail-closed halt (`E-RULE-0104`) before fault trunks.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0104 | Tryte5 Halt (243)]`: Returned when macro rail `<= 0` or micro rail `<= Halt`.
 * - `[E-RULE-0101 | Tryte5 TrapBounds (249)]`: Returned on invalid or inverted ruler widths.
 * - `[E-RULE-0102 | Tryte5 NullSentinel (255)]`: Returned on empty verdicts or bad block count.
 * - `[E-RULE-0103 | Tryte5 TrapParityCrc (251)]`: Returned on metadata tag count != `24`.
 * - `[I-RULE-0100 | Tryte5 Await (245)]`: Returned on valid custom ruler override.
 * - `[T-RULE-0100 | Tryte5 Proceed (246)]`: Returned when all nominal Rev-5 schema checks pass.
 */                                                                                                                  // | || [C.2] DOC_PDT   ||
#[must_use]                                                                                                          // | || [C.2] MU_PDT    ||
pub const fn project_schema_diag_tag(card: &SchemaFlightCard) -> &'static str {                                      // | || [C.2] FN_PDT    ||
    if card.macro_cpi <= 0 || card.micro_si <= (SchemaStatus::Halt as i8) {                                          // | || [C.2] PDT_H0    ||
        "E-RULE-0104"                                                                                                // | || [C.2] PDT_H1    ||
    } else if card.tryte5_trunk == (Tryte5Trunk::TrapBounds as u8) {                                                 // | || [C.2] PDT_B0    ||
        "E-RULE-0101"                                                                                                // | || [C.2] PDT_B1    ||
    } else if card.tryte5_trunk == (Tryte5Trunk::NullSentinel as u8) {                                               // | || [C.2] PDT_N0    ||
        "E-RULE-0102"                                                                                                // | || [C.2] PDT_N1    ||
    } else if card.tryte5_trunk == (Tryte5Trunk::TrapParityCrc as u8) {                                              // | || [C.2] PDT_P0    ||
        "E-RULE-0103"                                                                                                // | || [C.2] PDT_P1    ||
    } else if card.micro_si == (SchemaStatus::Await as i8) {                                                         // | || [C.2] PDT_A0    ||
        "I-RULE-0100"                                                                                                // | || [C.2] PDT_A1    ||
    } else {                                                                                                         // | || [C.2] PDT_OK0   ||
        "T-RULE-0100"                                                                                              // ==| || [C.2] PDT_OK1   ||
    }                                                                                                                // | || [C.2] PDT_END   ||
}                                                                                                                    // | || [C.2] FN_PDTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Identity Seal & Earned Joint Baton | Z=0 RECORD ]-----------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Locks `RULES_SCHEMA_MODULE_ID` and compile-time `SCHEMA_SEALED` baton (`1`) for `rules/mod.rs`.     | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Lets `rules/mod.rs` and sibling leaves verify Rung-4A in O(1) without redundant re-climbs.          | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Public const module ID and seal flag bound directly to Block 4 `A.5` Proof Sheet discipline.        | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Identity & O(1) Seal Flag ([STD]) ]--------------------------------------------------------- | || [C.3.1] RECORD  ||
// || | - - [ Group C.3.1.a: Identity Seal, Earned Flag & Proof Sheet Anchor ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
/**
 * Canonical dot-separated module identity for `rules::schema`.
 *
 * # Value & Invariants
 * Fixed to `"omnicode.track7.validator.omnicheck.rules.schema"` matching Block 1 `@id`.
 * Never empty; bound at compile time to Block 5 `[C.3]` identity sealing.
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0100 | Tryte5 Proceed (246)]`: Stable telemetry identifier for Rung-4A schema logs.
 */                                                                                                                  // | || [C.3] DOC_ID    ||
pub const RULES_SCHEMA_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.rules.schema";                       // ==| || [C.3] SEAL_ID   ||
/**
 * O(1) earned joint seal flag proving Rung-4A `rules::schema` cleared Option A gates (`1`).
 *
 * # Value & Invariants
 * Compile-time constant `1u32` consumed downward by `rules::builtin`, `rules::toml_loader`,
 * `rules::tablet_loader`, `rules::track_policy`, `rules::parity`, and `rules/mod.rs` to verify
 * Rung-4A closure in O(1) without redundant re-climbs.
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0100 | Tryte5 Proceed (246)]`: `1` certifies Rung-4A `0x01` joint seal is active.
 * - `[E-RULE-0004 | Tryte5 Halt (243)]`: Hub compile-time caliper fails if this seal is not `1`.
 */                                                                                                                  // | || [C.3] DOC_SL    ||
pub const SCHEMA_SEALED: u32 = 1;                                                                                  // ==| || [C.3] SEALED=1  ||
// || | proof_sheet_ref : Block 4 A.5 `schema_proof_sheet` (16B POD; earned_baton >> 16 == SCHEMA_BATON_BIT = 0x01)     | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Schema Commit Gate & Closing Contract | Z=0 COMMIT ]-----------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces `can_commit_schema_card` and `commit_schema_ruleset` strictly on non-faulted cards.        | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees no broken `RuleSet` schema ever earns the Rung-4A `0x01` baton silently.                 | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Validates card revision, baton bit, and T4 polarity before releasing `SCHEMA_BATON_BIT`.            | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Atomic Schema Commit Predicates & Contract ([STD]) ]----------------------------------------------- | || [C.4.1] COMMIT  ||
// || | - - [ Group C.4.1.a: Non-Faulted Baton Commit & Closing Contract ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Verifies whether `card` satisfies the Rung-4A Commit Law before releasing `0x01`.
 *
 * # Arguments
 * - `card`: Reference to a 20-byte [`SchemaFlightCard`] under commit evaluation.
 *
 * # Returns
 * `true` strictly when `interface_rev == RULES_SCHEMA_REV`, `baton_bit == SCHEMA_BATON_BIT`,
 * `macro_cpi > 0`, and `micro_si >= 0`; otherwise `false`.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics. Refuses both `-1:ROLLBACK` and `NULL:HALT` cards fail-closed.
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0100 | Tryte5 Proceed (246)]`: `true` on `+1:PROCEED` (`micro_si == 1`).
 * - `[I-RULE-0100 | Tryte5 Await (245)]`: `true` on calm `0:AWAIT` (`micro_si == 0`).
 * - `[E-RULE-0101..0104 | Tryte5 243..=255]`: `false` on any rollback or halt card.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_schema_card(card: &SchemaFlightCard) -> bool {                                               // | || [C.4] FN_CAN    ||
    card.interface_rev == RULES_SCHEMA_REV                                                                           // | || [C.4] CAN_1     ||
        && card.baton_bit == SCHEMA_BATON_BIT                                                                        // | || [C.4] CAN_2     ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_3     ||
        && card.micro_si >= 0                                                                                      // ==| || [C.4] CAN_4     ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Evaluates `rules` and commits `SCHEMA_BATON_BIT` (`0x01`) strictly when the flight card clears.
 *
 * # Arguments
 * - `rules`: Reference to the [`RuleSet`] under structural ruler, verdict, and tag commit checks.
 *
 * # Returns
 * `Ok(SCHEMA_BATON_BIT)` (`0x01`) when [`can_commit_schema_card`] returns `true`.
 *
 * # Errors
 * Returns `Err(&'static str)` carrying the canonical `E-RULE-0101..0104` diagnostic tag string
 * from [`project_schema_diag_tag`] whenever the commit gate blocks.
 *
 * # Panics & Invariants
 * Never panics. Synthesizes a fresh [`SchemaFlightCard`] via [`schema_flight_card`].
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0100 | Tryte5 Proceed (246)]`: `Ok(0x01)` on verified Rev-5 rulebooks.
 * - `[I-RULE-0100 | Tryte5 Await (245)]`: `Ok(0x01)` on valid custom ruler overrides.
 * - `[E-RULE-0101..0103 | Tryte5 249..=255]`: Ruler, verdict, or tag drift blocks commit.
 * - `[E-RULE-0104 | Tryte5 Halt (243)]`: Revision pin or self-audit trip blocks commit closed.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub fn commit_schema_ruleset(rules: &RuleSet) -> Result<u32, &'static str> {                                         // | || [C.4] FN_CMT    ||
    let card = schema_flight_card(Some(rules));                                                                      // | || [C.4] CMT_C     ||
    if can_commit_schema_card(&card) {                                                                               // | || [C.4] CMT_IF    ||
        Ok(card.baton_bit)                                                                                           // | || [C.4] CMT_OK    ||
    } else {                                                                                                         // | || [C.4] CMT_EL    ||
        Err(project_schema_diag_tag(&card))                                                                          // | || [C.4] CMT_ERR   ||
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
// ||   : For Everyday Builders: Closes the rulebook blueprint cleanly so every parser and validator reads one truth.   : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Ties `RuleSet`, `HygieneRulers`, `SchemaProofSheet`, `SchemaFlightCard`, and     : || [C.5] INTERMED  ||
// ||   :   `commit_schema_ruleset` together behind `SCHEMA_SEALED == 1` (`0x01`) for `src/rules/mod.rs`.               : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-4A (`0x01`) zero-cycle closure interlocking downward on Rung 1     : || [C.5] ENGINE    ||
// ||   :   (`0x0002`) & Rung 3 (`0x0008`), ready for `rules::builtin` (`0x02`) and Rung-4 (`0x0010`) rollup.           : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : All 24 metadata tags, 5 blocks, and 143-col vault bounds verified (`0x01`).: || [C.5] WIT_P     ||
// ||   : - witness_await    (0:AWAIT)     : Valid custom ruler override held calmly (`I-RULE-0100`).                   : || [C.5] WIT_A     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Reverse walk Closing <-- Audit localizes drift (`E-RULE-0101..0103`).      : || [C.5] WIT_R     ||
// ||   : - witness_halt     (NULL:HALT)   : Revision pin or downward seal failure locks leaf closed (`E-RULE-0104`).   : || [C.5] WIT_H     ||
// ||   : @scripture_third_key 1 Kings 2:5 (open:WEB) [C36.28[-0--0]]                                                   : || [C.5] 3RD_KEY   ||
// ||   :   "Moreover you know also what Joab the son of Zeruiah did to me, even what he did to the two captains of     : || [C.5] 3RD_TXT   ||
// ||   :    the armies of Israel, to Abner the son of Ner, and to Amasa the son of Jether, whom he killed, and shed    : || [C.5] 3RD_TXT2  ||
// ||   :    the blood of war in peace, and put the blood of war on his sash that was about his waist, and in his       : || [C.5] 3RD_TXT3  ||
// ||   :    shoes that were on his feet."                                                                              : || [C.5] 3RD_TXT4  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
