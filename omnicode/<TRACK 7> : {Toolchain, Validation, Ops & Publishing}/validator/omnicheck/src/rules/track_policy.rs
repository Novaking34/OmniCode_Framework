// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 7 Rung 4E Track Policy Leaf       | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/rules/track_policy.rs                                                    | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.rules.track_policy                                           | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung 4E - Per-Track Layer Topology & `track.toml` / `track.frame` Parity Parsers         | || [M.2] LAYER     ||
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
// || | @role          Host TrackLayer, TrackPolicy & 1:1 `track.toml` / `track.frame` Parity Parsers                   | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-4E Track Policy Leaf)                        | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(L + N) over Track layer count L and `track.toml`/`track.frame` bytes                           | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=Track 0 | IDEAL=Tracks 0..7 | MAX=8 Tracks                                  | || [EXT] ENVELOPE  ||
// || | @tags          domain:rules class:rust_metadata.lib schema_tier:standard                                        | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: rules/mod.rs | below: error, common::vault, schema, builtin, toml_loader | out: track    | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Imports vault pillar/width helpers directly from `crate::common::vault`.                      | || [M.6] INVAR 2   ||
// || |                3. Every Track policy fault maps cleanly to `E-RULE-0501..0504` Tryte5 codes.                    | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Ezekiel 44:24                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "And in controversy they shall stand in judgment; and they shall judge it according to my judgments: and    : || [Z:-1] KJV_TXT  ||
// ||   :    they shall keep my laws and my statutes in all mine assemblies; and they shall hallow my sabbaths."        : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web 2 Timothy 2:2                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "The things which you have heard from me among many witnesses, commit the same to faithful men, who will    : || [Z:-1] WEB_TXT  ||
// ||   :    be able to teach others also."                                                                             : || [Z:-1] WEB_TXT+ ||
// ||   :   Coordinates: [C88.239[+++0+]] (Ezekiel 44:24) | [C122.194[+0-0+]] (2 Timothy 2:2) dual-witness coordinates  : || [Z:-1] ANCHOR   ||
// ||   : @principle     Per-track policies keep each assembly ordered under shared Rev-5 boundaries without drift      : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:b0f0e309feb45d03b67deafa:ed408282125b86e5cf3bfe0b1a686a6b368b2e9610aabaee      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Reads each Track's `track.toml` and `track.frame` architecture blueprints so         : || [M.8] HUMAN     ||
// ||   :     `omnicheck` adapts to Track 0..7 layer ranks, header quotas, and C/C++ dialect matrices automatically.    : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Houses `TrackLayer`, `TrackPolicy`, `effective_ruleset`, shaped `.frame`       : || [M.8] INTERMED  ||
// ||   :     statement folding (`::`, `&!`, `<SHAPE>`), and 1:1 `track.toml == track.frame` parity verification.       : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Zero-dep Rung-4E (`0x10`) leaf interlocking on `VAULT`, `SCHEMA`,     : || [M.8] ENGINE    ||
// ||   :     `BUILTIN` & `TOML_LOADER`, exposing `20B`/`16B` PODs & `E-RULE-0501..0504` Tryte5 diagnostic codes.       : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, bounded Rust ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.      : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | TrackLayer & TrackPolicy Ontology | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Mod Doc | O.2 Firewall | O.3 Pins | O.4 Types & PODs | O.5 Model | O.6 Gate     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Rung-4E Track Policy Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Zero-dep Rung-4E per-Track policy & `track.{toml,frame}` ontology (`O.1..6`).     | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc       : Multi-line `/*! ... */` docs mapping `E-RULE-0501..0504` codes.     | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Downward Firewall    : Strictly `error`, `common::vault`, `schema`, `builtin`, `toml_load`.| || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Policy Pins & Codes  : Rev 5, baton `0x10`, max Track `7` & `DIAG_RULE_TRACK_*`.           | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Policy & Proof Types : `TrackLayer`, `TrackPolicy`, Status, 20B Card & 16B ProofSheet.     | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Documentation & Rung-4E Diagnostic Charter | Z=0 THRESHOLD ]------------------------------------+ || [O.1] CRATE_DOC ||
// || | DOC: WHAT - Documents `TrackLayer`, `TrackPolicy`, `track.toml`/`track.frame` parsers & `E-RULE-0501..0504`.    | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps per-Track topology contracts isolated cleanly from global `RuleSet` loading and parity.       | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Uses Option A multi-line docstring window (`/*!` .. ` */` on rail) keeping `cargo doc` clean.       | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Option A Module Rustdoc ([MIN/REQ]) ]------------------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Inner Module Documentation & Rung-4E Diagnostic Map ] - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Rung `4E` (`0x10`) [`TrackLayer`] and [`TrackPolicy`] parsing leaf for `omnicheck::rules`.
 *
 * ### For Everyday Builders & Non-Programmers
 * Reads each Track's `track.toml` and `track.frame` architecture blueprints so `omnicheck`
 * enforces each Track's layer ranks, header quotas, and toolchain limits accurately.
 *
 * ### For Systems Programmers & CPI-SI DAR Agents
 * Stands at Rung `4E` (`0x10`) strictly above `error` (`0x0002`), `common::vault`, `schema`,
 * `builtin`, and `toml_loader`. Parses both TOML and shaped `.frame` (`<SHAPE>`, `::`, `&!`)
 * into identical [`TrackPolicy`] values for exact 1:1 parity checks.
 *
 * ### Module Diagnostic & DAR Codes
 * - `[E-RULE-0501 | Tryte5 249/0xF9 TrapBounds    | -1:ROLLBACK]`: Track number out of `0..=7`.
 * - `[E-RULE-0502 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Invalid UTF-8 policy bytes.
 * - `[E-RULE-0503 | Tryte5 244/0xF4 Rollback      | -1:ROLLBACK]`: Malformed layer or field.
 * - `[E-RULE-0504 | Tryte5 243/0xF3 Halt          | NULL:HALT]`: Python allowed or audit trip.
 */                                                                                                                  // | || [O.1] MOD_DOC   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Strict Downward-Only Import Firewall | Z=0 FIREWALL ]--------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits strictly `error`, `common::vault`, `schema`, `builtin`, and `toml_loader` helpers.           | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Preserves strict downward DAG with direct `common::vault` geometry bindings.                        | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports confined strictly to `O.2.1` with zero leakage into later blocks.            | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Sealed Downward Bindings ([MIN/REQ]) ]------------------------------------------------------------- | || [O.2.1] CORE_FW ||
// || | - - [ Group O.2.1.a: Builtin, Schema, TOML Helpers, Vault Geometry & Error Codes ] - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
use super::builtin::{BUILTIN_SEALED, owned_str_vec};                                                                 // | || [O.2] USE_BLT   ||
use super::schema::{RuleSet, SCHEMA_SEALED};                                                                         // | || [O.2] USE_SCH   ||
use super::toml_loader::{                                                                                            // | || [O.2] USE_TM0   ||
    TOML_LOADER_SEALED, TomlVal, expect_list, expect_scalar, parse_bool_field, parse_toml_entries,                   // | || [O.2] USE_TM1   ||
    parse_toml_string_array, parse_usize_field, split_top_level_inline_pairs,                                        // | || [O.2] USE_TM2   ||
};                                                                                                                   // | || [O.2] USE_TME   ||
use crate::common::vault::{                                                                                          // | || [O.2] USE_VL0   ||
    VAULT_SEALED, is_supported_vault_width, vault_pillar_idx_for_width,                                              // | || [O.2] USE_VL1   ||
    vault_room_right_idx_for_width,                                                                                  // | || [O.2] USE_VL2   ||
};                                                                                                                   // | || [O.2] USE_VLE   ||
use crate::error::{ERROR_SEALED, OmniDiagCode, Tryte5Trunk};                                                       // ==| || [O.2] USE_ERR   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Track Policy Revision, Baton Bit & Diagnostic Pins | Z=0 PINS ]------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, baton `0x10`, max Track index `7` & `DIAG_RULE_TRACK_*` (`E-RULE-0501..0504`).         | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Grounds OmniCode's `0..=7` Track range and policy errors onto exact Tryte5 sentinel trunks.         | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Verified compile-time in Block 4 `A.1` alongside all 5 downward leaf seal flags.                    | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Revision, Baton Bit, Track Ceiling & Diagnostic Codes ([MIN/REQ]) ]-------------------------------- | || [O.3.1] ABI_PIN ||
// || | - - [ Group O.3.1.a: Rev 5, Baton 0x10, MAX_TRACK_NUMBER=7 & E-RULE-0501..0504 ] - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * Track policy interface revision pin (`Rev 5`).
 *
 * # Value & Invariants
 * - Fixed at `5` (`u32`), checked compile-time in Block 4 `A.1` and runtime in commit gates.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0504 | Tryte5 243/0xF3 Halt | NULL:HALT]`: revision mismatch halts Rung 4E.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const TRACK_POLICY_REV: u32 = 5;                                                                               // ==| || [PIN] REV=5     ||
/**
 * Earned child baton bit for Rung-4E `rules::track_policy` (`0x10`).
 *
 * # Value & Invariants
 * - Fixed at `0x10` (`u32`), bitwise-disjoint from sibling Rung-4 leaves (`0x01..0x20`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0504 | Tryte5 243/0xF3 Halt | NULL:HALT]`: withheld to `0` on preflight fault.
 */                                                                                                                  // | || [O.3] DOC_BTN   ||
pub const TRACK_POLICY_BATON_BIT: u32 = 0x10;                                                                      // ==| || [PIN] BATON=10  ||
/**
 * Maximum valid OmniCode Track number (`7`, spanning Tracks `0..=7`).
 *
 * # Value & Invariants
 * - Fixed at `7` (`u8`), enforced by [`is_valid_track_number`] across Tracks `0..=7`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0501 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Track number `> 7`.
 */                                                                                                                  // | || [O.3] DOC_MAX   ||
pub const MAX_TRACK_NUMBER: u8 = 7;                                                                                  // | || [PIN] MAX_TRK=7 ||
/**
 * Re-exports the 4 canonical Rung-4E `rules::track_policy` diagnostic codes from `crate::error`.
 *
 * # Diagnostic & DAR Codes
 * - `DIAG_RULE_TRACK_INVALID_NUM`: `[E-RULE-0501 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`
 * - `DIAG_RULE_TRACK_INVALID_UTF8`: `[E-RULE-0502 | Tryte5 251/0xFB TrapParityCrc]`
 * - `DIAG_RULE_TRACK_MALFORMED_LAYER`: `[E-RULE-0503 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`
 * - `DIAG_RULE_TRACK_POLICY_HALT`: `[E-RULE-0504 | Tryte5 243/0xF3 Halt | NULL:HALT]`
 */                                                                                                                  // | || [O.3] DOC_D1    ||
pub use crate::error::{                                                                                              // | || [O.3] D1_DEF    ||
    DIAG_RULE_TRACK_INVALID_NUM, DIAG_RULE_TRACK_INVALID_UTF8, DIAG_RULE_TRACK_MALFORMED_LAYER,                      // | || [O.3] D2_DEF    ||
    DIAG_RULE_TRACK_POLICY_HALT,                                                                                     // | || [O.3] D3_DEF    ||
};                                                                                                                 // ==| || [PIN] E_0504    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: TrackLayer, TrackPolicy, Quad-State Status & 20B/16B Proof PODs | Z=0 ONTOLOGY ]-----------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `TrackLayer`, `TrackPolicy`, `TrackPolicyStatus`, 20B Flight Card & 16B Proof Sheet PODs.   | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Preserves every public Track policy contract while exposing deterministic POD verification records. | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - POD sizes (`20B`, `16B`) are pinned statically in Block 4 `A.1`.                                    | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Status Enum, 20B Flight Card & 16B Proof Sheet PODs ([STD]) ]-------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: TrackPolicyStatus, TrackPolicyFlightCard (20B) & ProofSheet (16B) ] - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/**
 * Quad-state T4 outcome for Rung-4E `rules::track_policy` validation (`+1/0/-1/-2`).
 *
 * # Variants
 * - `Proceed (+1)`: Track policy verified with non-empty ID, zero Python & valid layers.
 * - `Await (0)`: valid Track policy with zero declared layers standing by.
 * - `Rollback (-1)`: empty ID, malformed layer, or out-of-range Track index.
 * - `Halt (-2)`: `python_allowed = true` or self-audit invariant tripped fail-closed.
 *
 * # ABI & Memory Layout
 * `#[repr(i8)]` signed 1-byte POD matching Track 0 T4 weights (`+1`, `0`, `-1`, `-2`).
 *
 * # Invariants
 * - Discriminants are pinned compile-time in Block 4 `A.1` static calipers.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0501..0503 | Tryte5 244/249/251]` (`Rollback`), `[E-RULE-0504 | Tryte5 243]`.
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum TrackPolicyStatus {                                                                                         // | || [O.4] ST_DEF    ||
    /**
     * Track policy verified with non-empty ID, zero Python & valid layers (`+1:PROCEED`).
     */                                                                                                              // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /**
     * Valid Track policy with zero declared layers standing by (`0:AWAIT`).
     */                                                                                                              // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /**
     * Empty ID, malformed layer, or out-of-range Track index (`-1:ROLLBACK`).
     */                                                                                                              // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /**
     * `python_allowed = true` or self-audit invariant tripped fail-closed (`NULL:HALT`).
     */                                                                                                              // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/**
 * Fixed 20-byte `#[repr(C)]` zero-padding Track Policy Flight Card POD.
 *
 * # Fields
 * - `interface_rev`, `baton_bit`: ABI rev (`5`) and earned Rung-4E baton (`0x10` or `0`).
 * - `layer_count`, `max_line_cols`: declared layer count and line width limit.
 * - `macro_cpi`, `micro_si`, `tryte5_trunk`, `reserved`: dual-rail T4, sentinel byte, zero pad.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact `20` bytes, alignment `4`, zero hidden padding (`4*4 + 4*1 = 20B`).
 *
 * # Invariants
 * - `baton_bit == TRACK_POLICY_BATON_BIT` iff preflight passed; `reserved == 0` unconditionally.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0501..0504 | Tryte5 243..251]`: mapped via [`project_track_policy_diag_tag`].
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct TrackPolicyFlightCard {                                                                                   // | || [O.4] FC_DEF    ||
    /**
     * Interface revision pin (`TRACK_POLICY_REV = 5`).
     */                                                                                                              // | || [O.4] FC_F1     ||
    pub interface_rev: u32,                                                                                          // | || [POD] REV       ||
    /**
     * Earned Rung-4E baton bit (`TRACK_POLICY_BATON_BIT = 0x10`, or `0`).
     */                                                                                                              // | || [O.4] FC_F2     ||
    pub baton_bit: u32,                                                                                              // | || [POD] BATON     ||
    /**
     * Count of declared architectural layers in the inspected [`TrackPolicy`].
     */                                                                                                              // | || [O.4] FC_F3     ||
    pub layer_count: u32,                                                                                            // | || [POD] LAYERS    ||
    /**
     * Observed `max_line_cols` limit in the inspected [`TrackPolicy`].
     */                                                                                                              // | || [O.4] FC_F4     ||
    pub max_line_cols: u32,                                                                                          // | || [POD] COLS      ||
    /**
     * Macro CPI- ground clarity (`+1` clear, `-2` trip).
     */                                                                                                              // | || [O.4] FC_F5     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /**
     * Micro -SI policy verdict (`+1/0/-1/-2`).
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
 * Fixed 16-byte `#[repr(C)]` zero-padding Track Policy Proof Sheet POD synthesized in `A.5`.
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
 * - `[E-RULE-0501..0504 | Tryte5 243..251]`: surfaced in `escalation_code` on fault.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct TrackPolicyProofSheet {                                                                                   // | || [O.4] PS_DEF    ||
    /**
     * Earned Rung-4E baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
     */                                                                                                              // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /**
     * Four-bit pass mask across Sec 1..Sec 4 (`0x000F` when all 4 sections hold).
     */                                                                                                              // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /**
     * Zero when clean, else Rung-4E DAR subcode (`501..=504`).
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
     * Section 3 policy triad verdict (`+1`, `0`, `-1`, or `-2`).
     */                                                                                                              // | || [O.4] PS_F6     ||
    pub sec3_triad: i8,                                                                                              // | || [POD] PS_S3     ||
    /**
     * Section 4 emergent `.toml == .frame` parity verdict (`+1`, `0`, `-1`, or `-2`).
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
// || | ---[ O.4.2: TrackLayer & TrackPolicy Structural Contracts ([MIN/REQ]) ]---------------------------------------- | || [O.4.2] TRACK   ||
// || | - - [ Group O.4.2.a: Downward Layer Entry & Full Per-Track Contract ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.2.a   ||
/**
 * Single downward architectural layer entry parsed from `[[layers]]` in `track.toml`/`track.frame`.
 *
 * # Fields
 * - `name`, `path`: logical layer label and relative directory inside `<TRACK N>`.
 * - `rank`, `allowed_dependencies`: numeric floor rank (`0` lowest) and permitted downward deps.
 *
 * # Invariants
 * - `name` and `path` are non-empty ASCII strings in valid Track contracts.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0503 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: malformed layer entry.
 */                                                                                                                  // | || [O.4] DOC_TL    ||
#[derive(Debug, Clone, PartialEq, Eq)]                                                                               // | || [O.4] TL_DRV    ||
pub struct TrackLayer {                                                                                              // | || [O.4] TL_DEF    ||
    /**
     * Logical layer name (`"data"`, `"bedrock"`, `"validator"`, etc.).
     */                                                                                                              // | || [O.4] TL_F1     ||
    pub name: String,                                                                                                // | || [O.4] TL_V1     ||
    /**
     * Relative directory path inside `<TRACK N>`.
     */                                                                                                              // | || [O.4] TL_F2     ||
    pub path: String,                                                                                                // | || [O.4] TL_V2     ||
    /**
     * Numeric architectural rank (`0` = lowest data/standards floor).
     */                                                                                                              // | || [O.4] TL_F3     ||
    pub rank: u8,                                                                                                    // | || [O.4] TL_V3     ||
    /**
     * Allowed downward dependency layer names.
     */                                                                                                              // | || [O.4] TL_F4     ||
    pub allowed_dependencies: Vec<String>,                                                                           // | || [O.4] TL_V4     ||
}                                                                                                                    // | || [O.4] TL_END    ||
/**
 * Structured per-Track contract extracted from `<TRACK N>/track.toml` or `track.frame`.
 *
 * # Fields
 * - Identity & surfaces: `track_id`, `cargo_manifest`, `primary_doc`, `required_surfaces`.
 * - Safety & rulers: `python_allowed`, `banner_cols`, `max_line_cols`, `max_external_deps`.
 * - Architecture & quotas: `data_dirs`, `header_dirs`, `layers`, `c_standards`, `expected_*`.
 *
 * # Invariants
 * - `python_allowed` must stay `false` under Four-Language law (`E-RULE-0504` if `true`).
 * - Identical values parse from paired `track.toml` and `track.frame` files.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0501..0504 | Tryte5 243..251]`: Track index, UTF-8, layer, and Python checks.
 */                                                                                                                  // | || [O.4] DOC_TP    ||
#[derive(Debug, Clone, PartialEq, Eq)]                                                                               // | || [O.4] TP_DRV    ||
pub struct TrackPolicy {                                                                                             // | || [O.4] TP_DEF    ||
    /**
     * Canonical track identifier (`"track_0"`, `"track_7"`, etc.).
     */                                                                                                              // | || [O.4] TP_F01    ||
    pub track_id: String,                                                                                            // | || [O.4] TP_V01    ||
    /**
     * Relative path to primary Cargo manifest (`"Cargo.toml"` by default).
     */                                                                                                              // | || [O.4] TP_F02    ||
    pub cargo_manifest: String,                                                                                      // | || [O.4] TP_V02    ||
    /**
     * Relative path to master AsciiDoc manual (`"TRACK.adoc"` by default).
     */                                                                                                              // | || [O.4] TP_F03    ||
    pub primary_doc: String,                                                                                         // | || [O.4] TP_V03    ||
    /**
     * Declared operational Python flag (`false` required by contract).
     */                                                                                                              // | || [O.4] TP_F04    ||
    pub python_allowed: bool,                                                                                        // | || [O.4] TP_V04    ||
    /**
     * Declared data/rule directories scanned for `.toml`/`.tablet` 1:1 pairs.
     */                                                                                                              // | || [O.4] TP_F05    ||
    pub data_dirs: Vec<String>,                                                                                      // | || [O.4] TP_V05    ||
    /**
     * Declared `.h` polyglot header scan directories (when explicitly configured).
     */                                                                                                              // | || [O.4] TP_F06    ||
    pub header_dirs: Vec<String>,                                                                                    // | || [O.4] TP_V06    ||
    /**
     * True when `[toolchains].header_dirs` was explicitly present in `track.toml`.
     */                                                                                                              // | || [O.4] TP_F07    ||
    pub has_explicit_header_dirs: bool,                                                                              // | || [O.4] TP_V07    ||
    /**
     * Declared downward layers parsed from `[[layers]]`.
     */                                                                                                              // | || [O.4] TP_F08    ||
    pub layers: Vec<TrackLayer>,                                                                                     // | || [O.4] TP_V08    ||
    /**
     * C standards matrix override from `[toolchains].c_standards`.
     */                                                                                                              // | || [O.4] TP_F09    ||
    pub c_standards: Vec<String>,                                                                                    // | || [O.4] TP_V09    ||
    /**
     * C++ standards matrix override from `[toolchains].cpp_compat_standards`.
     */                                                                                                              // | || [O.4] TP_F10    ||
    pub cpp_standards: Vec<String>,                                                                                  // | || [O.4] TP_V10    ||
    /**
     * Structural banner ceiling from `[audit.invariants]`.
     */                                                                                                              // | || [O.4] TP_F11    ||
    pub banner_cols: usize,                                                                                          // | || [O.4] TP_V11    ||
    /**
     * Maximum line column ceiling from `[audit.invariants]`.
     */                                                                                                              // | || [O.4] TP_F12    ||
    pub max_line_cols: usize,                                                                                        // | || [O.4] TP_V12    ||
    /**
     * Maximum external Rust crate dependencies (`0`).
     */                                                                                                              // | || [O.4] TP_F13    ||
    pub max_external_deps: usize,                                                                                    // | || [O.4] TP_V13    ||
    /**
     * Whether monotonic `BLOCK 1..5` framing is enforced.
     */                                                                                                              // | || [O.4] TP_F14    ||
    pub require_5block: bool,                                                                                        // | || [O.4] TP_V14    ||
    /**
     * Whether 7-bit printable ASCII is enforced.
     */                                                                                                              // | || [O.4] TP_F15    ||
    pub ascii_only: bool,                                                                                            // | || [O.4] TP_V15    ||
    /**
     * Optional declared fallback chassis tier (`"TIER_MIN"`, etc.).
     */                                                                                                              // | || [O.4] TP_F16    ||
    pub fallback_tier: String,                                                                                       // | || [O.4] TP_V16    ||
    /**
     * Optional required Track root/contract surfaces verified on disk.
     */                                                                                                              // | || [O.4] TP_F17    ||
    pub required_surfaces: Vec<String>,                                                                              // | || [O.4] TP_V17    ||
    /**
     * Optional declared Include House floor count (`0` = unchecked).
     */                                                                                                              // | || [O.4] TP_F18    ||
    pub expected_floors: usize,                                                                                      // | || [O.4] TP_V18    ||
    /**
     * Optional declared Include House `.h`/`.hpp` header quota (`0` = unchecked).
     */                                                                                                              // | || [O.4] TP_F19    ||
    pub expected_headers: usize,                                                                                     // | || [O.4] TP_V19    ||
    /**
     * Optional declared Pass-1 limb bitmask (`0` = unchecked).
     */                                                                                                              // | || [O.4] TP_F20    ||
    pub limb_mask_pass1: usize,                                                                                      // | || [O.4] TP_V20    ||
    /**
     * Optional declared full Wave-D limb bitmask (`0` = unchecked).
     */                                                                                                              // | || [O.4] TP_F21    ||
    pub limb_mask_all: usize,                                                                                        // | || [O.4] TP_V21    ||
    /**
     * Optional declared Floor 5 readers bitmask (`0` = unchecked).
     */                                                                                                              // | || [O.4] TP_F22    ||
    pub readers_mask_all: usize,                                                                                     // | || [O.4] TP_V22    ||
    /**
     * Optional declared paired `data/` `.toml`/`.tablet` schema count (`0` = unchecked).
     */                                                                                                              // | || [O.4] TP_F23    ||
    pub expected_schema_pairs: usize,                                                                                // | || [O.4] TP_V23    ||
    /**
     * Optional declared Rank-0 config valve quota (`0` = unchecked).
     */                                                                                                              // | || [O.4] TP_F24    ||
    pub expected_config_valves: usize,                                                                               // | || [O.4] TP_V24    ||
    /**
     * Optional declared Rank-0 error code quota (`0` = unchecked).
     */                                                                                                              // | || [O.4] TP_F25    ||
    pub expected_error_codes: usize,                                                                                 // | || [O.4] TP_V25    ||
    /**
     * Optional declared ASM ABI constant quota (`0` = unchecked).
     */                                                                                                              // | || [O.4] TP_F26    ||
    pub expected_asm_consts: usize,                                                                                  // | || [O.4] TP_V26    ||
    /**
     * Optional declared CTest polyglot probe quota (`0` = unchecked).
     */                                                                                                              // | || [O.4] TP_F27    ||
    pub expected_ctest_probes: usize,                                                                                // | || [O.4] TP_V27    ||
    /**
     * Optional declared CMake House `.cmake` module count (`0` = unchecked).
     */                                                                                                              // | || [O.4] TP_F28    ||
    pub expected_cmake_modules: usize,                                                                               // | || [O.4] TP_V28    ||
}                                                                                                                  // ==| || [O.4] TP_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Defines each Track's architecture blueprint and safety bounds in one clear struct.     : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Keeps `TrackLayer`, `TrackPolicy`, `E-RULE-0501..0504`, and PODs inside Block 2  : || [O.5] INTERMED  ||
// ||   :   before Block 3 parses `track.toml`, shaped `track.frame` rows, and merges overrides via `effective_ruleset`.: || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-4E (`0x10`) downward-DAG leaf importing `common::vault` directly   : || [O.5] ENGINE    ||
// ||   :   and proving 1:1 TOML-to-Frame Track policy equivalence with zero upward dependencies.                       : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true                      : || [O.6] POSTURE   ||
// ||   : @intake_posture+ no_leak=true | audience=tri | schema_tier=standard | subsections=5 | groups=5                : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | TrackPolicy TOML & Shaped Frame Parsers   | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Defaults/TOML | [B.2] Shaped Frame | [B.3] Policy Eval | [B.4] WHY/Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION ]---------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] Defaults & TOML : `is_valid_track_number`, `TrackPolicy` & `parse_track_policy`.   | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Shaped Frame    : Shaped `::`/`&!`/`<SHAPE>` decoder & `parse_track_policy_frame`. | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Policy Eval     : `eval_track_policy_status` enforcing zero-Python & layer bounds. | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate: Pure Y-Space per-Track policy engine with zero disk I/O.         | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Track Range Predicate, TrackPolicy Methods & `track.toml` Parser | Z=0 TOML POLICY ]----------+ || [B.1] TOML_POL  ||
// || | DOC: WHAT - Validates `0..=7`, seeds/merges `TrackPolicy`, and parses `<TRACK N>/track.toml`.                   | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Allows per-Track overrides (`max_line_cols`, C/C++ dialects, header quotas) atop global `RuleSet`.  | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Loops `parse_toml_entries` collecting `[[layers]]` blocks and applying scalar/list overrides.       | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: TrackPolicy Defaults, Effective Merge & TOML Parser ([MIN/REQ]) ]---------------------------------- | || [B.1.1] TP_TOML ||
// || | - - [ Group B.1.1.a: Range Guard, TrackPolicy Methods, parse_track_policy_toml & KV Applier ] - - - - - - - -   | || [GRP] B.1.1.a   ||
/**
 * Returns `true` when `track_num` falls within OmniCode's canonical `0..=7` Track range.
 *
 * # Arguments
 * - `track_num`: Candidate zero-based Track index (`0..=7` valid).
 *
 * # Returns
 * `true` if `track_num <= MAX_TRACK_NUMBER`, else `false`.
 *
 * # Panics & Invariants
 * - Pure `const fn`; never panics and allocates nothing.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0501 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: signaled when `false`.
 */                                                                                                                  // | || [B.1] DOC_RNG   ||
#[must_use]                                                                                                          // | || [B.1] MU_RNG    ||
pub const fn is_valid_track_number(track_num: u8) -> bool {                                                          // | || [B.1] FN_RNG    ||
    track_num <= MAX_TRACK_NUMBER                                                                                  // ==| || [B.1] RNG_RET   ||
}                                                                                                                    // | || [B.1] FN_RNGE   ||
impl TrackPolicy {                                                                                                   // | || [B.1] IMPL_TP   ||
    /**
     * Returns a default [`TrackPolicy`] seeded from `base` when optional fields are absent.
     *
     * # Arguments
     * - `base`: Global [`RuleSet`] supplying inherited ruler widths and C/C++ standard lists.
     *
     * # Returns
     * Newly initialized [`TrackPolicy`] with `python_allowed = false` and zeroed optional quotas.
     *
     * # Panics & Invariants
     * - Never panics; always starts with Four-Language safe `python_allowed == false`.
     *
     * # Diagnostic & DAR Codes
     * - None emitted directly; feeds baseline state into `parse_track_policy_toml` and `_frame`.
     */                                                                                                              // | || [B.1] DOC_DEF   ||
    #[must_use]                                                                                                      // | || [B.1] MU_DEF    ||
    pub fn defaults_from(base: &RuleSet) -> Self {                                                                   // | || [B.1] FN_DEF    ||
        Self {                                                                                                       // | || [B.1] DEF_LIT   ||
            track_id: "track".to_string(),                                                                           // | || [B.1] DEF_01    ||
            cargo_manifest: "Cargo.toml".to_string(),                                                                // | || [B.1] DEF_02    ||
            primary_doc: "TRACK.adoc".to_string(),                                                                   // | || [B.1] DEF_03    ||
            python_allowed: false,                                                                                   // | || [B.1] DEF_04    ||
            data_dirs: owned_str_vec(&["data"]),                                                                     // | || [B.1] DEF_05    ||
            header_dirs: Vec::new(),                                                                                 // | || [B.1] DEF_06    ||
            has_explicit_header_dirs: false,                                                                         // | || [B.1] DEF_07    ||
            layers: Vec::new(),                                                                                      // | || [B.1] DEF_08    ||
            c_standards: base.c_standards.clone(),                                                                   // | || [B.1] DEF_09    ||
            cpp_standards: base.cpp_standards.clone(),                                                               // | || [B.1] DEF_10    ||
            banner_cols: base.banner_cols,                                                                           // | || [B.1] DEF_11    ||
            max_line_cols: base.max_line_cols,                                                                       // | || [B.1] DEF_12    ||
            max_external_deps: base.max_external_deps,                                                               // | || [B.1] DEF_13    ||
            require_5block: base.require_5block,                                                                     // | || [B.1] DEF_14    ||
            ascii_only: base.ascii_only,                                                                             // | || [B.1] DEF_15    ||
            fallback_tier: String::new(),                                                                            // | || [B.1] DEF_16    ||
            required_surfaces: Vec::new(),                                                                           // | || [B.1] DEF_17    ||
            expected_floors: 0,                                                                                      // | || [B.1] DEF_18    ||
            expected_headers: 0,                                                                                     // | || [B.1] DEF_19    ||
            limb_mask_pass1: 0,                                                                                      // | || [B.1] DEF_20    ||
            limb_mask_all: 0,                                                                                        // | || [B.1] DEF_21    ||
            readers_mask_all: 0,                                                                                     // | || [B.1] DEF_22    ||
            expected_schema_pairs: 0,                                                                                // | || [B.1] DEF_23    ||
            expected_config_valves: 0,                                                                               // | || [B.1] DEF_24    ||
            expected_error_codes: 0,                                                                                 // | || [B.1] DEF_25    ||
            expected_asm_consts: 0,                                                                                  // | || [B.1] DEF_26    ||
            expected_ctest_probes: 0,                                                                                // | || [B.1] DEF_27    ||
            expected_cmake_modules: 0,                                                                               // | || [B.1] DEF_28    ||
        }                                                                                                            // | || [B.1] DEF_END   ||
    }                                                                                                                // | || [B.1] FN_DEFE   ||
    /**
     * Merges per-Track overrides atop `base` [`RuleSet`] cleanly.
     *
     * # Arguments
     * - `&self`: Parsed per-Track policy supplying ruler and toolchain overrides.
     * - `base`: Global [`RuleSet`] cloned as the merge foundation.
     *
     * # Returns
     * Owned [`RuleSet`] combining `base` defaults with this Track's active overrides.
     *
     * # Panics & Invariants
     * - Never panics; empty `c_standards` or `cpp_standards` keep `base` defaults intact.
     *
     * # Diagnostic & DAR Codes
     * - None emitted directly; produces the effective [`RuleSet`] audited downstream.
     */                                                                                                              // | || [B.1] DOC_EFF   ||
    #[must_use]                                                                                                      // | || [B.1] MU_EFF    ||
    pub fn effective_ruleset(&self, base: &RuleSet) -> RuleSet {                                                     // | || [B.1] FN_EFF    ||
        let mut eff = base.clone();                                                                                  // | || [B.1] EFF_0     ||
        eff.banner_cols = self.banner_cols;                                                                          // | || [B.1] EFF_1     ||
        eff.max_line_cols = self.max_line_cols;                                                                      // | || [B.1] EFF_2     ||
        eff.max_external_deps = self.max_external_deps;                                                              // | || [B.1] EFF_3     ||
        eff.require_5block = self.require_5block;                                                                    // | || [B.1] EFF_4     ||
        eff.ascii_only = self.ascii_only;                                                                            // | || [B.1] EFF_5     ||
        if !self.c_standards.is_empty() { eff.c_standards = self.c_standards.clone(); }                              // | || [B.1] EFF_6     ||
        if !self.cpp_standards.is_empty() { eff.cpp_standards = self.cpp_standards.clone(); }                        // | || [B.1] EFF_7     ||
        eff                                                                                                        // ==| || [B.1] EFF_RET   ||
    }                                                                                                                // | || [B.1] FN_EFFE   ||
}                                                                                                                    // | || [B.1] IMPL_END  ||
/**
 * Parses `<TRACK N>/track.toml` bytes into a [`TrackPolicy`].
 *
 * # Arguments
 * - `raw`: Raw UTF-8 bytes of `<TRACK N>/track.toml`.
 * - `defaults`: Global [`RuleSet`] used to seed omitted per-Track policy fields.
 *
 * # Returns
 * `Ok(TrackPolicy)` populated with `[[layers]]` entries and Track override scalars/lists.
 *
 * # Errors
 * Returns `Err(String)` on invalid UTF-8 (`E-RULE-0502`), malformed arrays, or scalar mismatches.
 *
 * # Panics & Invariants
 * - Never panics; flushes each `[[layers]]` table only when its `path` is non-empty.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0502 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: invalid UTF-8 input.
 * - `[E-RULE-0503 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: malformed layer or field token.
 */                                                                                                                  // | || [B.1] DOC_PT    ||
pub fn parse_track_policy_toml(raw: &[u8], defaults: &RuleSet) -> Result<TrackPolicy, String> {                      // | || [B.1] FN_PT     ||
    let mut pol = TrackPolicy::defaults_from(defaults);                                                              // | || [B.1] PT_0      ||
    let mut active_layer_seq: Option<usize> = None;                                                                  // | || [B.1] PT_1      ||
    let mut cur_layer = TrackLayer {                                                                                 // | || [B.1] PT_2      ||
        name: String::new(), path: String::new(), rank: 0, allowed_dependencies: Vec::new(),                         // | || [B.1] PT_3      ||
    };                                                                                                               // | || [B.1] PT_4      ||
    for entry in parse_toml_entries(raw)? {                                                                          // | || [B.1] PT_5      ||
        let sec = entry.section.as_str();                                                                            // | || [B.1] PT_6      ||
        let key = entry.key.as_str();                                                                                // | || [B.1] PT_7      ||
        if sec == "layers" {                                                                                         // | || [B.1] PT_8      ||
            if active_layer_seq != Some(entry.table_seq) {                                                           // | || [B.1] PT_9      ||
                if active_layer_seq.is_some() && !cur_layer.path.is_empty() {                                        // | || [B.1] PT_10     ||
                    pol.layers.push(cur_layer.clone());                                                              // | || [B.1] PT_11     ||
                }                                                                                                    // | || [B.1] PT_12     ||
                active_layer_seq = Some(entry.table_seq);                                                            // | || [B.1] PT_13     ||
                cur_layer = TrackLayer {                                                                             // | || [B.1] PT_14     ||
                    name: String::new(),                                                                             // | || [B.1] PT_15A    ||
                    path: String::new(),                                                                             // | || [B.1] PT_15B    ||
                    rank: 0,                                                                                         // | || [B.1] PT_15C    ||
                    allowed_dependencies: Vec::new(),                                                                // | || [B.1] PT_15D    ||
                };                                                                                                   // | || [B.1] PT_16     ||
            }                                                                                                        // | || [B.1] PT_17     ||
            match key {                                                                                              // | || [B.1] PT_18     ||
                "name" => cur_layer.name = expect_scalar(&entry.val, key)?.to_string(),                              // | || [B.1] PT_19     ||
                "path" => cur_layer.path = expect_scalar(&entry.val, key)?.to_string(),                              // | || [B.1] PT_20     ||
                "rank" => {                                                                                          // | || [B.1] PT_21A    ||
                    cur_layer.rank = parse_usize_field(expect_scalar(&entry.val, key)?, key)? as u8;                 // | || [B.1] PT_21B    ||
                }                                                                                                    // | || [B.1] PT_21E    ||
                "allowed_dependencies" => {                                                                          // | || [B.1] PT_22A    ||
                    cur_layer.allowed_dependencies = expect_list(&entry.val, key)?;                                  // | || [B.1] PT_22B    ||
                }                                                                                                    // | || [B.1] PT_22E    ||
                _ => {}                                                                                              // | || [B.1] PT_23     ||
            }                                                                                                        // | || [B.1] PT_24     ||
            continue;                                                                                                // | || [B.1] PT_25     ||
        }                                                                                                            // | || [B.1] PT_26     ||
        apply_track_policy_kv(&mut pol, sec, key, &entry.val)?;                                                      // | || [B.1] PT_27     ||
    }                                                                                                                // | || [B.1] PT_28     ||
    if active_layer_seq.is_some() && !cur_layer.path.is_empty() {                                                    // | || [B.1] PT_29     ||
        pol.layers.push(cur_layer);                                                                                  // | || [B.1] PT_30     ||
    }                                                                                                                // | || [B.1] PT_31     ||
    Ok(pol)                                                                                                          // | || [B.1] PT_RET    ||
}                                                                                                                    // | || [B.1] FN_PTE    ||
/**
 * Applies one decoded `(section, key, val)` tuple onto [`TrackPolicy`].
 *
 * # Arguments
 * - `pol`: Mutable [`TrackPolicy`] receiving the decoded field update.
 * - `sec`: Active TOML or `.frame` section identifier (`"track"`, `"toolchains"`, etc.).
 * - `key`: Key name (including inline dotted keys like `"limb_masks.all"`).
 * - `val`: Decoded [`TomlVal`] scalar or string-list payload.
 *
 * # Returns
 * `Ok(())` when the field applies cleanly or is an ignored metadata key.
 *
 * # Errors
 * Returns `Err(String)` when scalar/list expectations or integer/boolean conversions fail.
 *
 * # Panics & Invariants
 * - Never panics; shared by both `parse_track_policy_toml` and `parse_track_policy_frame`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0503 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: malformed Track policy scalar/list.
 */                                                                                                                  // | || [B.1] DOC_AP    ||
fn apply_track_policy_kv(                                                                                            // | || [B.1] FN_AP     ||
    pol: &mut TrackPolicy,                                                                                           // | || [B.1] AP_P1     ||
    sec: &str,                                                                                                       // | || [B.1] AP_P2     ||
    key: &str,                                                                                                       // | || [B.1] AP_P3     ||
    val: &TomlVal,                                                                                                   // | || [B.1] AP_P4     ||
) -> Result<(), String> {                                                                                            // | || [B.1] AP_RET    ||
    match (sec, key) {                                                                                               // | || [B.1] AP_M      ||
        ("track", "id") => pol.track_id = expect_scalar(val, key)?.to_string(),                                      // | || [B.1] AP_01     ||
        ("track", "cargo_manifest") => pol.cargo_manifest = expect_scalar(val, key)?.to_string(),                    // | || [B.1] AP_02     ||
        ("track", "primary_doc") => pol.primary_doc = expect_scalar(val, key)?.to_string(),                          // | || [B.1] AP_03     ||
        ("track", "python_allowed") => {                                                                             // | || [B.1] AP_04A    ||
            pol.python_allowed = parse_bool_field(expect_scalar(val, key)?, key)?;                                   // | || [B.1] AP_04B    ||
        }                                                                                                            // | || [B.1] AP_04E    ||
        ("track", "fallback_tier") => pol.fallback_tier = expect_scalar(val, key)?.to_string(),                      // | || [B.1] AP_05     ||
        ("toolchains", "c_standards") => pol.c_standards = expect_list(val, key)?,                                   // | || [B.1] AP_06     ||
        ("toolchains", "cpp_compat_standards") => pol.cpp_standards = expect_list(val, key)?,                        // | || [B.1] AP_07     ||
        ("toolchains", "header_dirs") => {                                                                           // | || [B.1] AP_08A    ||
            pol.header_dirs = expect_list(val, key)?;                                                                // | || [B.1] AP_08B    ||
            pol.has_explicit_header_dirs = true;                                                                     // | || [B.1] AP_08C    ||
        }                                                                                                            // | || [B.1] AP_08E    ||
        ("filesystem", "data_dirs") => pol.data_dirs = expect_list(val, key)?,                                       // | || [B.1] AP_09     ||
        ("filesystem", "required_surfaces") | ("contracts", "required_surfaces") => {                                // | || [B.1] AP_10A    ||
            pol.required_surfaces = expect_list(val, key)?;                                                          // | || [B.1] AP_10B    ||
        }                                                                                                            // | || [B.1] AP_10E    ||
        ("include_house", "expected_floors") => {                                                                    // | || [B.1] AP_11A    ||
            pol.expected_floors = parse_usize_field(expect_scalar(val, key)?, key)?;                                 // | || [B.1] AP_11B    ||
        }                                                                                                            // | || [B.1] AP_11E    ||
        ("include_house", "expected_headers") => {                                                                   // | || [B.1] AP_12A    ||
            pol.expected_headers = parse_usize_field(expect_scalar(val, key)?, key)?;                                // | || [B.1] AP_12B    ||
        }                                                                                                            // | || [B.1] AP_12E    ||
        ("include_house", "limb_mask_pass1" | "limb_masks.pass1") => {                                               // | || [B.1] AP_13A    ||
            pol.limb_mask_pass1 = parse_usize_field(expect_scalar(val, key)?, key)?;                                 // | || [B.1] AP_13B    ||
        }                                                                                                            // | || [B.1] AP_13E    ||
        ("include_house", "limb_mask_all" | "limb_masks.all") => {                                                   // | || [B.1] AP_14A    ||
            pol.limb_mask_all = parse_usize_field(expect_scalar(val, key)?, key)?;                                   // | || [B.1] AP_14B    ||
        }                                                                                                            // | || [B.1] AP_14E    ||
        ("include_house", "readers_mask_all" | "limb_masks.readers") => {                                            // | || [B.1] AP_15A    ||
            pol.readers_mask_all = parse_usize_field(expect_scalar(val, key)?, key)?;                                // | || [B.1] AP_15B    ||
        }                                                                                                            // | || [B.1] AP_15E    ||
        ("contracts", "expected_schema_pairs") => {                                                                  // | || [B.1] AP_16A    ||
            pol.expected_schema_pairs = parse_usize_field(expect_scalar(val, key)?, key)?;                           // | || [B.1] AP_16B    ||
        }                                                                                                            // | || [B.1] AP_16E    ||
        ("contracts", "expected_config_valves") => {                                                                 // | || [B.1] AP_17A    ||
            pol.expected_config_valves = parse_usize_field(expect_scalar(val, key)?, key)?;                          // | || [B.1] AP_17B    ||
        }                                                                                                            // | || [B.1] AP_17E    ||
        ("contracts", "expected_error_codes") => {                                                                   // | || [B.1] AP_18A    ||
            pol.expected_error_codes = parse_usize_field(expect_scalar(val, key)?, key)?;                            // | || [B.1] AP_18B    ||
        }                                                                                                            // | || [B.1] AP_18E    ||
        ("contracts", "expected_asm_consts") => {                                                                    // | || [B.1] AP_19A    ||
            pol.expected_asm_consts = parse_usize_field(expect_scalar(val, key)?, key)?;                             // | || [B.1] AP_19B    ||
        }                                                                                                            // | || [B.1] AP_19E    ||
        ("contracts", "expected_ctest_probes") => {                                                                  // | || [B.1] AP_20A    ||
            pol.expected_ctest_probes = parse_usize_field(expect_scalar(val, key)?, key)?;                           // | || [B.1] AP_20B    ||
        }                                                                                                            // | || [B.1] AP_20E    ||
        ("cmake_house", "expected_modules") => {                                                                     // | || [B.1] AP_21A    ||
            pol.expected_cmake_modules = parse_usize_field(expect_scalar(val, key)?, key)?;                          // | || [B.1] AP_21B    ||
        }                                                                                                            // | || [B.1] AP_21E    ||
        ("audit.invariants", "structural_banner_cols") => {                                                          // | || [B.1] AP_22A    ||
            pol.banner_cols = parse_usize_field(expect_scalar(val, key)?, key)?;                                     // | || [B.1] AP_22B    ||
        }                                                                                                            // | || [B.1] AP_22E    ||
        ("audit.invariants", "max_line_cols") => {                                                                   // | || [B.1] AP_23A    ||
            pol.max_line_cols = parse_usize_field(expect_scalar(val, key)?, key)?;                                   // | || [B.1] AP_23B    ||
        }                                                                                                            // | || [B.1] AP_23E    ||
        ("audit.invariants", "max_external_rust_deps") => {                                                          // | || [B.1] AP_24A    ||
            pol.max_external_deps = parse_usize_field(expect_scalar(val, key)?, key)?;                               // | || [B.1] AP_24B    ||
        }                                                                                                            // | || [B.1] AP_24E    ||
        ("audit.invariants", "require_5block") => {                                                                  // | || [B.1] AP_25A    ||
            pol.require_5block = parse_bool_field(expect_scalar(val, key)?, key)?;                                   // | || [B.1] AP_25B    ||
        }                                                                                                            // | || [B.1] AP_25E    ||
        ("audit.invariants", "ascii_only") => {                                                                      // | || [B.1] AP_26A    ||
            pol.ascii_only = parse_bool_field(expect_scalar(val, key)?, key)?;                                       // | || [B.1] AP_26B    ||
        }                                                                                                            // | || [B.1] AP_26E    ||
        _ => {}                                                                                                      // | || [B.1] AP_OT     ||
    }                                                                                                                // | || [B.1] AP_ME     ||
    Ok(())                                                                                                           // | || [B.1] AP_OK     ||
}                                                                                                                    // | || [B.1] FN_APE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Shaped `.frame` Statement Decoder & `parse_track_policy_frame` | Z=0 FRAME PARSER ]---------+ || [B.2] FRAME_POL ||
// || | DOC: WHAT - Unwraps `<SHAPE>`, `::`, `&!`, and inline `{ ... }` rows in `track.frame` using `common::vault`.    | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Enables exact 1:1 `parse_track_policy_toml == parse_track_policy_frame` Track parity verification.  | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Folds multiline `.frame` rows and dispatches every decoded pair into `apply_track_policy_kv`.       | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Shaped Frame Helpers & `parse_track_policy_frame` ([MIN/REQ]) ]------------------------------------ | || [B.2.1] FRM_FN  ||
// || | - - [ Group B.2.1.a: Shape Unwrap, Clause Split, Layer Row Parser & Frame Walker ] - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
/**
 * Returns `true` if `s` contains `op` prior to any string quote or array bracket.
 *
 * # Arguments
 * - `s`: Trimmed `.frame` statement slice to inspect.
 * - `op`: Operator token (`":="`, `"=>"`, or `"=:"`) searched in the prefix.
 *
 * # Returns
 * `true` when `op` appears before the first `"` or `[` character, else `false`.
 *
 * # Panics & Invariants
 * - Never panics; slices strictly on valid UTF-8 character boundary returned by `str::find`.
 *
 * # Diagnostic & DAR Codes
 * - None emitted directly; internal helper for `.frame` statement boundary detection.
 */                                                                                                                  // | || [B.2] DOC_OP    ||
fn has_top_level_op(s: &str, op: &str) -> bool {                                                                     // | || [B.2] FN_OP     ||
    let prefix_end = s.find(['"', '[']).unwrap_or(s.len());                                                          // | || [B.2] OP_0      ||
    s[..prefix_end].contains(op)                                                                                     // | || [B.2] OP_RET    ||
}                                                                                                                    // | || [B.2] FN_OPE    ||
/**
 * Strips leading uppercase `<SHAPE>` tags and balanced outer containers (`[]`, `<>`, `{}`).
 *
 * # Arguments
 * - `raw`: Raw `.frame` statement or clause slice.
 *
 * # Returns
 * Borrowed inner slice with leading shape tags and outer wrapper delimiters removed.
 *
 * # Panics & Invariants
 * - Never panics; leaves non-binding `[...]` slices intact so layer rows remain parseable.
 *
 * # Diagnostic & DAR Codes
 * - None emitted directly; internal normalizer for `split_frame_clauses` and `flush_*`.
 */                                                                                                                  // | || [B.2] DOC_UNW   ||
fn unwrap_frame_container(raw: &str) -> &str {                                                                       // | || [B.2] FN_UNW    ||
    let mut s = raw.trim();                                                                                          // | || [B.2] UNW_0     ||
    loop {                                                                                                           // | || [B.2] UNW_1     ||
        if let Some(gt) = s.strip_prefix('<').and_then(|rest| rest.find('>')) {                                      // | || [B.2] UNW_2     ||
            let tag = &s[1..=gt];                                                                                    // | || [B.2] UNW_3     ||
            let after = s[gt + 2..].trim_start();                                                                    // | || [B.2] UNW_4     ||
            let is_shape = !tag.is_empty()                                                                           // | || [B.2] UNW_5     ||
                && tag.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_');                   // | || [B.2] UNW_6     ||
            if is_shape && !after.is_empty() {                                                                       // | || [B.2] UNW_7     ||
                s = after;                                                                                           // | || [B.2] UNW_8     ||
                continue;                                                                                            // | || [B.2] UNW_9     ||
            }                                                                                                        // | || [B.2] UNW_10    ||
        }                                                                                                            // | || [B.2] UNW_11    ||
        let next = if let Some(inner) = s.strip_prefix('[').and_then(|t| t.strip_suffix(']')) {                      // | || [B.2] UNW_12    ||
            let trimmed = inner.trim();                                                                              // | || [B.2] UNW_13    ||
            if trimmed.contains(":=") || trimmed.contains("=>") { trimmed } else { break; }                          // | || [B.2] UNW_14    ||
        } else if let Some(inner) = s.strip_prefix('<').and_then(|t| t.strip_suffix('>')) {                          // | || [B.2] UNW_15    ||
            inner.trim()                                                                                             // | || [B.2] UNW_16    ||
        } else if let Some(inner) = s.strip_prefix('{').and_then(|t| t.strip_suffix('}')) {                          // | || [B.2] UNW_17    ||
            inner.trim()                                                                                             // | || [B.2] UNW_18    ||
        } else {                                                                                                     // | || [B.2] UNW_19    ||
            break;                                                                                                   // | || [B.2] UNW_20    ||
        };                                                                                                           // | || [B.2] UNW_21    ||
        s = next;                                                                                                    // | || [B.2] UNW_22    ||
    }                                                                                                                // | || [B.2] UNW_23    ||
    s                                                                                                                // | || [B.2] UNW_RET   ||
}                                                                                                                    // | || [B.2] FN_UNWE   ||
/**
 * Splits a `.frame` statement outside quotes, inner arrays, and inline braces on `::` and `&!`.
 *
 * # Arguments
 * - `stmt`: Folded `.frame` statement string to split into independent assignment clauses.
 *
 * # Returns
 * `Vec<String>` of unwrapped non-empty clauses in left-to-right order.
 *
 * # Panics & Invariants
 * - Never panics; respects quote escapes plus nested `[...]` and `{...}` depths.
 *
 * # Diagnostic & DAR Codes
 * - None emitted directly; feeds individual binding clauses into `flush_frame_statement`.
 */                                                                                                                  // | || [B.2] DOC_SPC   ||
fn split_frame_clauses(stmt: &str) -> Vec<String> {                                                                  // | || [B.2] FN_SPC    ||
    let unwrapped = unwrap_frame_container(stmt);                                                                    // | || [B.2] SPC_0     ||
    let bytes = unwrapped.as_bytes();                                                                                // | || [B.2] SPC_1     ||
    let mut out = Vec::new();                                                                                        // | || [B.2] SPC_2     ||
    let mut in_dquote = false;                                                                                       // | || [B.2] SPC_3     ||
    let mut in_squote = false;                                                                                       // | || [B.2] SPC_4     ||
    let mut depth = 0usize;                                                                                          // | || [B.2] SPC_5     ||
    let mut brace_depth = 0usize;                                                                                    // | || [B.2] SPC_6     ||
    let mut start = 0usize;                                                                                          // | || [B.2] SPC_7     ||
    let mut i = 0usize;                                                                                              // | || [B.2] SPC_8     ||
    while i < bytes.len() {                                                                                          // | || [B.2] SPC_9     ||
        let b = bytes[i];                                                                                            // | || [B.2] SPC_10    ||
        if b == b'"' && !in_squote && (i == 0 || bytes[i - 1] != b'\\') {                                            // | || [B.2] SPC_11    ||
            in_dquote = !in_dquote;                                                                                  // | || [B.2] SPC_12    ||
            i += 1;                                                                                                  // | || [B.2] SPC_13    ||
            continue;                                                                                                // | || [B.2] SPC_14    ||
        }                                                                                                            // | || [B.2] SPC_15    ||
        if b == b'\'' && !in_dquote {                                                                                // | || [B.2] SPC_16    ||
            in_squote = !in_squote;                                                                                  // | || [B.2] SPC_17    ||
            i += 1;                                                                                                  // | || [B.2] SPC_18    ||
            continue;                                                                                                // | || [B.2] SPC_19    ||
        }                                                                                                            // | || [B.2] SPC_20    ||
        if !in_dquote && !in_squote {                                                                                // | || [B.2] SPC_21    ||
            if b == b'[' {                                                                                           // | || [B.2] SPC_22    ||
                depth += 1;                                                                                          // | || [B.2] SPC_23    ||
            } else if b == b']' && depth > 0 {                                                                       // | || [B.2] SPC_24    ||
                depth -= 1;                                                                                          // | || [B.2] SPC_25    ||
            } else if b == b'{' {                                                                                    // | || [B.2] SPC_26    ||
                brace_depth += 1;                                                                                    // | || [B.2] SPC_27    ||
            } else if b == b'}' && brace_depth > 0 {                                                                 // | || [B.2] SPC_28    ||
                brace_depth -= 1;                                                                                    // | || [B.2] SPC_29    ||
            } else if depth == 0 && brace_depth == 0 && i + 1 < bytes.len() {                                        // | || [B.2] SPC_30    ||
                let pair = &bytes[i..i + 2];                                                                         // | || [B.2] SPC_31    ||
                if pair == b"::" || pair == b"&!" {                                                                  // | || [B.2] SPC_32    ||
                    let seg = unwrap_frame_container(&unwrapped[start..i]);                                          // | || [B.2] SPC_33    ||
                    if !seg.is_empty() { out.push(seg.to_string()); }                                                // | || [B.2] SPC_34    ||
                    i += 2;                                                                                          // | || [B.2] SPC_35    ||
                    start = i;                                                                                       // | || [B.2] SPC_36    ||
                    continue;                                                                                        // | || [B.2] SPC_37    ||
                }                                                                                                    // | || [B.2] SPC_38    ||
            }                                                                                                        // | || [B.2] SPC_39    ||
        }                                                                                                            // | || [B.2] SPC_40    ||
        i += 1;                                                                                                      // | || [B.2] SPC_41    ||
    }                                                                                                                // | || [B.2] SPC_42    ||
    let tail = unwrap_frame_container(&unwrapped[start..]);                                                          // | || [B.2] SPC_43    ||
    if !tail.is_empty() { out.push(tail.to_string()); }                                                              // | || [B.2] SPC_44    ||
    out                                                                                                              // | || [B.2] SPC_RET   ||
}                                                                                                                    // | || [B.2] FN_SPCE   ||
/**
 * Returns `true` when `body` begins a new `.frame` binding or composite shape row.
 *
 * # Arguments
 * - `body`: Trimmed inner-room text of a single `.frame` line.
 *
 * # Returns
 * `true` if a top-level `:=`, `=>`, or `=:` operator appears on `body`, else `false`.
 *
 * # Panics & Invariants
 * - Never panics; continuation lines returning `false` fold onto the pending statement buffer.
 *
 * # Diagnostic & DAR Codes
 * - None emitted directly; drives multiline statement folding in `parse_track_policy_frame`.
 */                                                                                                                  // | || [B.2] DOC_NEW   ||
fn starts_new_frame_stmt(body: &str) -> bool {                                                                       // | || [B.2] FN_NEW    ||
    let unwrapped = unwrap_frame_container(body);                                                                    // | || [B.2] NEW_0     ||
    let stripped = unwrapped.trim_start_matches(['[', '<', '{', ' ']);                                               // | || [B.2] NEW_1     ||
    has_top_level_op(stripped, ":=")                                                                                 // | || [B.2] NEW_2     ||
        || has_top_level_op(stripped, "=>")                                                                          // | || [B.2] NEW_3     ||
        || has_top_level_op(stripped, "=:")                                                                          // | || [B.2] NEW_4     ||
}                                                                                                                    // | || [B.2] FN_NEWE   ||
/**
 * Finds index of matching `]` outside quoted strings inside a `[...]` slice.
 *
 * # Arguments
 * - `s`: Slice starting with `[` to scan for its balanced closing `]`.
 *
 * # Returns
 * `Some(byte_index)` of the matching closing `]`, or `None` when brackets are unclosed.
 *
 * # Panics & Invariants
 * - Never panics; tracks nested `[...]` depth while ignoring quoted brackets.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0503 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: callers fail on `None`.
 */                                                                                                                  // | || [B.2] DOC_FCB   ||
fn find_closing_bracket(s: &str) -> Option<usize> {                                                                  // | || [B.2] FN_FCB    ||
    let bytes = s.as_bytes();                                                                                        // | || [B.2] FCB_0     ||
    let mut in_dquote = false;                                                                                       // | || [B.2] FCB_1     ||
    let mut in_squote = false;                                                                                       // | || [B.2] FCB_2     ||
    let mut depth = 0usize;                                                                                          // | || [B.2] FCB_3     ||
    let mut i = 0usize;                                                                                              // | || [B.2] FCB_4     ||
    while i < bytes.len() {                                                                                          // | || [B.2] FCB_5     ||
        if bytes[i] == b'"' && !in_squote && (i == 0 || bytes[i - 1] != b'\\') {                                     // | || [B.2] FCB_6     ||
            in_dquote = !in_dquote;                                                                                  // | || [B.2] FCB_7     ||
        } else if bytes[i] == b'\'' && !in_dquote {                                                                  // | || [B.2] FCB_8     ||
            in_squote = !in_squote;                                                                                  // | || [B.2] FCB_9     ||
        } else if !in_dquote && !in_squote {                                                                         // | || [B.2] FCB_10    ||
            if bytes[i] == b'[' {                                                                                    // | || [B.2] FCB_11    ||
                depth += 1;                                                                                          // | || [B.2] FCB_12    ||
            } else if bytes[i] == b']' && depth > 0 {                                                                // | || [B.2] FCB_13    ||
                depth -= 1;                                                                                          // | || [B.2] FCB_14    ||
                if depth == 0 { return Some(i); }                                                                    // | || [B.2] FCB_15    ||
            }                                                                                                        // | || [B.2] FCB_16    ||
        }                                                                                                            // | || [B.2] FCB_17    ||
        i += 1;                                                                                                      // | || [B.2] FCB_18    ||
    }                                                                                                                // | || [B.2] FCB_19    ||
    None                                                                                                             // | || [B.2] FCB_RET   ||
}                                                                                                                    // | || [B.2] FN_FCBE   ||
/**
 * Extracts scalar or string-list RHS from a `.frame` `:=` statement, stripping trailing asides.
 *
 * # Arguments
 * - `raw_rhs`: Right-hand side slice following `:=` inside a `.frame` clause.
 *
 * # Returns
 * `Ok(TomlVal)` decoded as either a quoted/bare scalar or a parsed `[...]` string list.
 *
 * # Errors
 * Returns `Err(String)` on unterminated `"..."` / `'...'` string or `[...]` array literals.
 *
 * # Panics & Invariants
 * - Never panics; stops bare scalars cleanly at whitespace, `(`, `<`, `|`, or `}`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0503 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: malformed `.frame` value literal.
 */                                                                                                                  // | || [B.2] DOC_FV    ||
fn parse_frame_value(raw_rhs: &str) -> Result<TomlVal, String> {                                                     // | || [B.2] FN_FV     ||
    let t = raw_rhs.trim();                                                                                          // | || [B.2] FV_0      ||
    if let Some(rest) = t.strip_prefix('"') {                                                                        // | || [B.2] FV_1      ||
        let bytes = rest.as_bytes();                                                                                 // | || [B.2] FV_2      ||
        let mut i = 0usize;                                                                                          // | || [B.2] FV_3      ||
        while i < bytes.len() {                                                                                      // | || [B.2] FV_4      ||
            if bytes[i] == b'"' && (i == 0 || bytes[i - 1] != b'\\') {                                               // | || [B.2] FV_5      ||
                return Ok(TomlVal::Scalar(rest[..i].to_string()));                                                   // | || [B.2] FV_6      ||
            }                                                                                                        // | || [B.2] FV_7      ||
            i += 1;                                                                                                  // | || [B.2] FV_8      ||
        }                                                                                                            // | || [B.2] FV_9      ||
        return Err("Unterminated string literal inside track.frame".to_string());                                    // | || [B.2] FV_10     ||
    }                                                                                                                // | || [B.2] FV_11     ||
    if let Some(rest) = t.strip_prefix('\'') {                                                                       // | || [B.2] FV_12     ||
        if let Some(end) = rest.find('\'') {                                                                         // | || [B.2] FV_13     ||
            return Ok(TomlVal::Scalar(rest[..end].to_string()));                                                     // | || [B.2] FV_14     ||
        }                                                                                                            // | || [B.2] FV_15     ||
        return Err("Unterminated literal string inside track.frame".to_string());                                    // | || [B.2] FV_16     ||
    }                                                                                                                // | || [B.2] FV_17     ||
    if t.starts_with('[') {                                                                                          // | || [B.2] FV_18     ||
        let end = find_closing_bracket(t)                                                                            // | || [B.2] FV_19     ||
            .ok_or_else(|| "Unterminated array literal inside track.frame".to_string())?;                            // | || [B.2] FV_20     ||
        return Ok(TomlVal::List(parse_toml_string_array(&t[..=end])?));                                              // | || [B.2] FV_21     ||
    }                                                                                                                // | || [B.2] FV_22     ||
    let scalar = t                                                                                                   // | || [B.2] FV_23     ||
        .split(|c: char| c.is_whitespace() || c == '(' || c == '<' || c == '|' || c == '}')                          // | || [B.2] FV_24     ||
        .next()                                                                                                      // | || [B.2] FV_25     ||
        .unwrap_or("");                                                                                              // | || [B.2] FV_26     ||
    Ok(TomlVal::Scalar(scalar.to_string()))                                                                          // | || [B.2] FV_RET    ||
}                                                                                                                    // | || [B.2] FN_FVE    ||
/**
 * Parses one `[rank] name <--[!] [ deps... ] ( path: "..." )` row from `track.frame`.
 *
 * # Arguments
 * - `row`: Folded `[layers]` row text extracted from `track.frame`.
 *
 * # Returns
 * `Ok(TrackLayer)` holding parsed `name`, `path`, `rank`, and `allowed_dependencies`.
 *
 * # Errors
 * Returns `Err(String)` when rank brackets, `<--` arrow, dependency array, or `path:` is invalid.
 *
 * # Panics & Invariants
 * - Never panics; validates rank as unsigned integer and `path:` as a scalar string.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0503 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: malformed layer row syntax.
 */                                                                                                                  // | || [B.2] DOC_LR    ||
fn parse_frame_layer_row(row: &str) -> Result<TrackLayer, String> {                                                  // | || [B.2] FN_LR     ||
    let rank_end = row                                                                                               // | || [B.2] LR_0      ||
        .find(']')                                                                                                   // | || [B.2] LR_1      ||
        .ok_or_else(|| format!("Malformed layer rank in track.frame: '{row}'"))?;                                    // | || [B.2] LR_2      ||
    let rank = parse_usize_field(&row[1..rank_end], "rank")? as u8;                                                  // | || [B.2] LR_3      ||
    let rest = row[rank_end + 1..].trim();                                                                           // | || [B.2] LR_4      ||
    let (name_raw, rhs) = rest                                                                                       // | || [B.2] LR_5      ||
        .split_once("<--")                                                                                           // | || [B.2] LR_6      ||
        .ok_or_else(|| format!("Missing '<--' flow arrow in layer row: '{row}'"))?;                                  // | || [B.2] LR_7      ||
    let rhs_t = rhs.strip_prefix('!').unwrap_or(rhs).trim();                                                         // | || [B.2] LR_8      ||
    let arr_end = find_closing_bracket(rhs_t)                                                                        // | || [B.2] LR_9      ||
        .ok_or_else(|| format!("Malformed layer dependency list in track.frame: '{row}'"))?;                         // | || [B.2] LR_10     ||
    let allowed_dependencies = parse_toml_string_array(&rhs_t[..=arr_end])?;                                         // | || [B.2] LR_11     ||
    let after = &rhs_t[arr_end + 1..];                                                                               // | || [B.2] LR_12     ||
    let path_rhs = if let Some(p_idx) = after.find("path:") {                                                        // | || [B.2] LR_13     ||
        after[p_idx + "path:".len()..].trim()                                                                        // | || [B.2] LR_14     ||
    } else if let Some(p_idx) = after.find("path :=") {                                                              // | || [B.2] LR_15     ||
        after[p_idx + "path :=".len()..].trim()                                                                      // | || [B.2] LR_16     ||
    } else {                                                                                                         // | || [B.2] LR_17     ||
        return Err(format!("Missing '( path: \"...\" )' in layer row: '{row}'"));                                    // | || [B.2] LR_18     ||
    };                                                                                                               // | || [B.2] LR_19     ||
    let path = match parse_frame_value(path_rhs)? {                                                                  // | || [B.2] LR_20     ||
        TomlVal::Scalar(s) => s,                                                                                     // | || [B.2] LR_21     ||
        TomlVal::List(_) => return Err(format!("Expected scalar path in layer row: '{row}'")),                       // | || [B.2] LR_22     ||
    };                                                                                                               // | || [B.2] LR_23     ||
    Ok(TrackLayer { name: name_raw.trim().to_string(), path, rank, allowed_dependencies })                           // | || [B.2] LR_RET    ||
}                                                                                                                    // | || [B.2] FN_LRE    ||
/**
 * Flushes a folded `.frame` logical statement into `pol`, supporting shaped `::` and `&!` cells.
 *
 * # Arguments
 * - `pol`: Mutable [`TrackPolicy`] updated with parsed layer or key-value fields.
 * - `sec`: Active `+==[section]` name from `track.frame`.
 * - `stmt`: Complete folded statement string to decode and apply.
 *
 * # Returns
 * `Ok(())` when the statement is empty, passive `=:`, or applies cleanly onto `pol`.
 *
 * # Errors
 * Returns `Err(String)` when layer row decoding, value parsing, or field assignment fails.
 *
 * # Panics & Invariants
 * - Never panics; expands inline `{ k := v }` tables into dotted keys matching TOML semantics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0503 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: malformed statement or layer row.
 */                                                                                                                  // | || [B.2] DOC_FL    ||
fn flush_frame_statement(pol: &mut TrackPolicy, sec: &str, stmt: &str) -> Result<(), String> {                       // | || [B.2] FN_FL     ||
    let s = stmt.trim();                                                                                             // | || [B.2] FL_0      ||
    if s.is_empty() { return Ok(()); }                                                                               // | || [B.2] FL_1      ||
    if sec == "layers" && s.starts_with('[') {                                                                       // | || [B.2] FL_2      ||
        pol.layers.push(parse_frame_layer_row(s)?);                                                                  // | || [B.2] FL_3      ||
        return Ok(());                                                                                               // | || [B.2] FL_4      ||
    }                                                                                                                // | || [B.2] FL_5      ||
    if !s.contains(":=") && s.contains("=:") { return Ok(()); }                                                      // | || [B.2] FL_6      ||
    for clause in split_frame_clauses(s) {                                                                           // | || [B.2] FL_7      ||
        let c = unwrap_frame_container(&clause);                                                                     // | || [B.2] FL_8      ||
        if let Some((lhs, rhs)) = c.split_once(":=") && has_top_level_op(c, ":=") {                                  // | || [B.2] FL_9      ||
            let key = lhs.trim();                                                                                    // | || [B.2] FL_10     ||
            if !key.starts_with('@') {                                                                               // | || [B.2] FL_11     ||
                let trimmed_rhs = rhs.trim();                                                                        // | || [B.2] FL_12     ||
                if let Some(after_open) = trimmed_rhs.strip_prefix('{')                                              // | || [B.2] FL_13     ||
                    && let Some(close_idx) = after_open.rfind('}')                                                   // | || [B.2] FL_14     ||
                {                                                                                                    // | || [B.2] FL_15     ||
                    let inner = &after_open[..close_idx];                                                            // | || [B.2] FL_16     ||
                    for pair in split_top_level_inline_pairs(inner) {                                                // | || [B.2] FL_17     ||
                        let sub = pair.trim();                                                                       // | || [B.2] FL_18     ||
                        if let Some((subk, subv)) =                                                                  // | || [B.2] FL_19     ||
                            sub.split_once(":=").or_else(|| sub.split_once('='))                                     // | || [B.2] FL_20     ||
                        {                                                                                            // | || [B.2] FL_21     ||
                            let dotted = format!("{key}.{}", subk.trim());                                           // | || [B.2] FL_22     ||
                            let val = parse_frame_value(subv)?;                                                      // | || [B.2] FL_23     ||
                            apply_track_policy_kv(pol, sec, &dotted, &val)?;                                         // | || [B.2] FL_24     ||
                        }                                                                                            // | || [B.2] FL_25     ||
                    }                                                                                                // | || [B.2] FL_26     ||
                } else {                                                                                             // | || [B.2] FL_27     ||
                    let val = parse_frame_value(trimmed_rhs)?;                                                       // | || [B.2] FL_28     ||
                    apply_track_policy_kv(pol, sec, key, &val)?;                                                     // | || [B.2] FL_29     ||
                }                                                                                                    // | || [B.2] FL_30     ||
            }                                                                                                        // | || [B.2] FL_31     ||
        }                                                                                                            // | || [B.2] FL_32     ||
    }                                                                                                                // | || [B.2] FL_33     ||
    Ok(())                                                                                                           // | || [B.2] FL_OK     ||
}                                                                                                                    // | || [B.2] FN_FLE    ||
/**
 * Parses `<TRACK N>/track.frame` bytes into a [`TrackPolicy`] matching `track.toml`.
 *
 * # Arguments
 * - `raw`: Raw UTF-8 bytes of `<TRACK N>/track.frame`.
 * - `defaults`: Global [`RuleSet`] providing fallback values and vault column width (`vault_cols`).
 *
 * # Returns
 * `Ok(TrackPolicy)` decoded identically to its paired `track.toml` contract.
 *
 * # Errors
 * Returns `Err(String)` on invalid UTF-8 (`E-RULE-0502`), bad layer rows, or scalar mismatches.
 *
 * # Panics & Invariants
 * - Never panics; strips Sovereign vault gutters via `crate::common::vault` before folding rows.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0502 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: invalid UTF-8 input.
 * - `[E-RULE-0503 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: malformed layer or binding syntax.
 */                                                                                                                  // | || [B.2] DOC_PF    ||
pub fn parse_track_policy_frame(raw: &[u8], defaults: &RuleSet) -> Result<TrackPolicy, String> {                     // | || [B.2] FN_PF     ||
    let text = std::str::from_utf8(raw).map_err(|e| format!("Invalid UTF-8 track.frame: {e}"))?;                     // | || [B.2] PF_0      ||
    let mut pol = TrackPolicy::defaults_from(defaults);                                                              // | || [B.2] PF_1      ||
    let mut section = String::new();                                                                                 // | || [B.2] PF_2      ||
    let mut pending = String::new();                                                                                 // | || [B.2] PF_3      ||
    for line in text.lines() {                                                                                       // | || [B.2] PF_4      ||
        let trimmed = line.trim();                                                                                   // | || [B.2] PF_5      ||
        if let Some(rest) = trimmed.strip_prefix("+==[") {                                                           // | || [B.2] PF_6      ||
            flush_frame_statement(&mut pol, &section, &pending)?;                                                    // | || [B.2] PF_7      ||
            pending.clear();                                                                                         // | || [B.2] PF_8      ||
            if let Some(end) = rest.find(']') { section = rest[..end].trim().to_string(); }                          // | || [B.2] PF_9      ||
            continue;                                                                                                // | || [B.2] PF_10     ||
        }                                                                                                            // | || [B.2] PF_11     ||
        let is_div = trimmed.starts_with("+==")                                                                      // | || [B.2] PF_12A    ||
            || trimmed.starts_with("+--")                                                                            // | || [B.2] PF_12B    ||
            || trimmed.starts_with("||")                                                                             // | || [B.2] PF_12C    ||
            || trimmed.starts_with("| BLOCK ");                                                                      // | || [B.2] PF_12D    ||
        if is_div {                                                                                                  // | || [B.2] PF_13     ||
            flush_frame_statement(&mut pol, &section, &pending)?;                                                    // | || [B.2] PF_14     ||
            pending.clear();                                                                                         // | || [B.2] PF_15     ||
            continue;                                                                                                // | || [B.2] PF_16     ||
        }                                                                                                            // | || [B.2] PF_17     ||
        let room_slice = if is_supported_vault_width(line.len(), defaults.vault_cols) {                              // | || [B.2] PF_18     ||
            let p = vault_pillar_idx_for_width(line.len());                                                          // | || [B.2] PF_19     ||
            let r = vault_room_right_idx_for_width(line.len());                                                      // | || [B.2] PF_20     ||
            if line.as_bytes().get(p..p + 2) == Some(b"||") {                                                        // | || [B.2] PF_21     ||
                line[..=r].trim_end().strip_suffix('|').unwrap_or(&line[..r]).trim()                                 // | || [B.2] PF_22     ||
            } else {                                                                                                 // | || [B.2] PF_23     ||
                line.trim()                                                                                          // | || [B.2] PF_24     ||
            }                                                                                                        // | || [B.2] PF_25     ||
        } else {                                                                                                     // | || [B.2] PF_26     ||
            trimmed                                                                                                  // | || [B.2] PF_27     ||
        };                                                                                                           // | || [B.2] PF_28     ||
        let body = room_slice.strip_prefix('|').unwrap_or(room_slice).trim();                                        // | || [B.2] PF_29     ||
        if body.is_empty() { continue; }                                                                             // | || [B.2] PF_30     ||
        let starts_new = if section == "layers" {                                                                    // | || [B.2] PF_31     ||
            let clean = body.trim_start_matches(['<', '{', ' ']);                                                    // | || [B.2] PF_32A    ||
            body.starts_with('[') || has_top_level_op(clean, "=:")                                                   // | || [B.2] PF_32     ||
        } else {                                                                                                     // | || [B.2] PF_33     ||
            starts_new_frame_stmt(body)                                                                              // | || [B.2] PF_34     ||
        };                                                                                                           // | || [B.2] PF_35     ||
        if starts_new {                                                                                              // | || [B.2] PF_36     ||
            flush_frame_statement(&mut pol, &section, &pending)?;                                                    // | || [B.2] PF_37     ||
            pending = body.to_string();                                                                              // | || [B.2] PF_38     ||
        } else if !pending.is_empty() {                                                                              // | || [B.2] PF_39     ||
            pending.push(' ');                                                                                       // | || [B.2] PF_40     ||
            pending.push_str(body);                                                                                  // | || [B.2] PF_41     ||
        }                                                                                                            // | || [B.2] PF_42     ||
    }                                                                                                                // | || [B.2] PF_43     ||
    flush_frame_statement(&mut pol, &section, &pending)?;                                                            // | || [B.2] PF_44     ||
    Ok(pol)                                                                                                          // | || [B.2] PF_RET    ||
}                                                                                                                    // | || [B.2] FN_PFE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Track Policy Safety & Layer Evaluator | Z=0 EVALUATOR ]---------------------------------------+ || [B.3] EVALUATOR ||
// || | DOC: WHAT - Evaluates a [`TrackPolicy`] for zero-Python law, non-empty ID & layer sanity (`E-RULE-0501..0504`). | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Enforces the Four-Language Line (`python_allowed == false`) before Track audits execute.            | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Pure read-only check returning `(TrackPolicyStatus, Option<OmniDiagCode>)`.                         | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: TrackPolicy Structural Safety Evaluator ([STD]) ]-------------------------------------------------- | || [B.3.1] EVAL_FN ||
// || | - - [ Group B.3.1.a: Zero-Python, ID & Layer-Path Validator ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
/**
 * Evaluates a [`TrackPolicy`] against Four-Language and layer-integrity invariants.
 *
 * # Arguments
 * - `pol`: Borrowed [`TrackPolicy`] record to classify.
 *
 * # Returns
 * Tuple `(TrackPolicyStatus, Option<OmniDiagCode>)` pairing quad-state verdict with any DAR code.
 *
 * # Panics & Invariants
 * - Never panics; pure read-only check prioritizing Four-Language `python_allowed` halt first.
 * - Empty `layers` with valid `track_id` and `python_allowed == false` classifies as `Await`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0504 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `python_allowed == true`.
 * - `[E-RULE-0503 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: empty `track_id` or layer field.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub fn eval_track_policy_status(pol: &TrackPolicy) -> (TrackPolicyStatus, Option<OmniDiagCode>) {                    // | || [B.3] FN_EV     ||
    if pol.python_allowed {                                                                                          // | || [B.3] EV_P0     ||
        return (TrackPolicyStatus::Halt, Some(DIAG_RULE_TRACK_POLICY_HALT));                                         // | || [B.3] EV_P1     ||
    }                                                                                                                // | || [B.3] EV_PE     ||
    if pol.track_id.is_empty()                                                                                       // | || [B.3] EV_L0     ||
        || pol.layers.iter().any(|l| l.name.is_empty() || l.path.is_empty())                                         // | || [B.3] EV_L1     ||
    {                                                                                                                // | || [B.3] EV_L2     ||
        return (TrackPolicyStatus::Rollback, Some(DIAG_RULE_TRACK_MALFORMED_LAYER));                                 // | || [B.3] EV_L3     ||
    }                                                                                                                // | || [B.3] EV_LE     ||
    if pol.layers.is_empty() {                                                                                       // | || [B.3] EV_A0     ||
        return (TrackPolicyStatus::Await, None);                                                                     // | || [B.3] EV_A1     ||
    }                                                                                                                // | || [B.3] EV_AE     ||
    (TrackPolicyStatus::Proceed, None)                                                                             // ==| || [B.3] EV_OK     ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Turns each Track's `track.toml` and `track.frame` into one checked blueprint cleanly.  : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Houses `TrackPolicy` defaults/merge, `parse_track_policy_toml`, shaped `.frame`  : || [B.4] INTERMED  ||
// ||   :   folding, and `eval_track_policy_status` consuming `crate::common::vault` directly with zero cycles.         : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-4E (`0x10`) leaf enforcing `python_allowed == false`      : || [B.4] ENGINE    ||
// ||   :   (`E-RULE-0504`) and exact `track.toml == track.frame` equivalence ahead of Track 8 auditors.                : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | archetype=operational | subsystems=3 | zero_deps=true                    : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri | schema_tier=standard                         : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ subsections=3 | groups=3                                                                      : || [B.4] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [Z:+1] 4x4 FRACTAL QA | AUDIT --> CLOSING | Rung-4E Policy QA    | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Calipers | [A.2] Self-Audit | [A.3] Triad | [A.4] Tests | [A.5] Proof | [A.6]    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: Audit Index & Rung-4E Track Policy QA Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 INDEX ]----------+ || [A.0] QA MAP    ||
// || | - [A.1]   [VERIFY]   Calipers    : 7 compile-time assertions (Rev 5, `0x10`, downward seals, 20B & 16B PODs).   | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Self-Audit  : Non-destructive `track_policy_self_audit` proving 0..=7 & `.frame` parity.   | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `track_policy_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP`.          | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Unit Suite  : 4-section inline `#[cfg(test)]` suite covering shaped `.frame` & Proof Sheet.| || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `track_policy_proof_sheet` (16B POD, 1x eval, `0x10` relay).      | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & verified `@audit_contract` (`AUDIT --> CLOSING`).         | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Compile-Time Calipers & Downward Seal Locks | Z=0 STATIC ASSERTS ]----------------+ || [A.1] CALIPERS  ||
// || | DOC: WHAT - Locks Rev 5, baton `0x10`, max Track `7`, downward leaf seals, 20B Card & 16B ProofSheet PODs.      | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Any ABI shift or unsealed lower rung breaks compilation before tests run.                           | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Seven compile-time `const _: () = assert!(...)` calipers + `track_policy_static_proof`.             | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static ABI, Baton & Downward Seal Calipers ([MIN/REQ]) ]------------------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Seven Compile-Time Layout & Seal Locks ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(TRACK_POLICY_REV == 5);                                                                        // | || [A.1] SA_REV    ||
const _: () = assert!(TRACK_POLICY_BATON_BIT == 0x10);                                                               // | || [A.1] SA_BTN    ||
const _: () = assert!(MAX_TRACK_NUMBER == 7);                                                                        // | || [A.1] SA_MAX    ||
const _: () = assert!(ERROR_SEALED == 1 && VAULT_SEALED == 1);                                                       // | || [A.1] SA_R12    ||
const _: () = assert!(SCHEMA_SEALED == 1 && BUILTIN_SEALED == 1 && TOML_LOADER_SEALED == 1);                         // | || [A.1] SA_4ABC   ||
const _: () = assert!(core::mem::size_of::<TrackPolicyFlightCard>() == 20);                                          // | || [A.1] SA_FC20   ||
const _: () = assert!(core::mem::size_of::<TrackPolicyProofSheet>() == 16);                                        // ==| || [A.1] SA_PS16   ||
/**
 * Compile-time proof gate returning `true` when all static calipers for `rules::track_policy` hold.
 *
 * # Arguments
 * - None; inspects Rev 5, baton `0x10`, and downward `ERROR`/`VAULT`/`SCHEMA`/`BUILTIN`/`TOML`.
 *
 * # Returns
 * `true` iff every compile-time caliper for Rung-4E `rules::track_policy` holds.
 *
 * # Panics & Invariants
 * - Pure `const fn`; never panics; matches the 7 Block 4 `A.1` static assertions.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0504 | Tryte5 243/0xF3 Halt | NULL:HALT]`: tripped if `false`.
 */                                                                                                                  // | || [A.1] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.1] MU_SP     ||
pub const fn track_policy_static_proof() -> bool {                                                                   // | || [A.1] FN_SP     ||
    TRACK_POLICY_REV == 5 && TRACK_POLICY_BATON_BIT == 0x10 && ERROR_SEALED == 1                                     // | || [A.1] SP_1      ||
        && VAULT_SEALED == 1 && SCHEMA_SEALED == 1 && BUILTIN_SEALED == 1 && TOML_LOADER_SEALED == 1               // ==| || [A.1] SP_RET    ||
}                                                                                                                    // | || [A.1] FN_SPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Non-Destructive Track Policy Self-Audit | Z=0 SELF_AUDIT ]----------------------+ || [A.2] SELF_AUD  ||
// || | DOC: WHAT - Verifies Track range `0..=7` and minimal `.frame` extraction in pure memory.                        | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Track policy parsing works cleanly before Track auditors consume `track.toml`/`frame`.     | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Pure O(1) in-memory probe with zero filesystem I/O and zero global mutation.                        | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive In-Memory Track Policy Self-Audit ([MIN/REQ]) ]------------------------------------ | || [A.2.1] PROBES  ||
// || | - - [ Group A.2.1.a: Track Number Bounds & Frame Layer Extraction Probe ] - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * Verifies track-range bounds and `.frame` policy extraction for `rules::track_policy`.
 *
 * # Arguments
 * - None; runs pure in-memory checks on `0..=7` bounds and minimal `track.frame` decoding.
 *
 * # Returns
 * `Ok(())` when all Rung-4E track-policy invariants pass cleanly.
 *
 * # Errors
 * Returns `Err(&'static str)` tagged `E-RULE-0501`, `0503`, or `0504` if any probe drifts.
 *
 * # Panics & Invariants
 * - Never panics; strictly non-destructive with zero filesystem I/O or global mutation.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0501 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: track range guard drifted.
 * - `[E-RULE-0503 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: `.frame` layer extraction failed.
 * - `[E-RULE-0504 | Tryte5 243/0xF3 Halt | NULL:HALT]`: decoded policy fields drifted.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn track_policy_self_audit() -> Result<(), &'static str> {                                                       // | || [A.2] FN_SA     ||
    if !track_policy_static_proof()                                                                                  // | || [A.2] SA_C0     ||
        || !is_valid_track_number(0)                                                                                 // | || [A.2] SA_C1     ||
        || !is_valid_track_number(7)                                                                                 // | || [A.2] SA_C2     ||
        || is_valid_track_number(8)                                                                                  // | || [A.2] SA_C3     ||
    {                                                                                                                // | || [A.2] SA_CB     ||
        return Err("rules::track_policy self-audit failed: track range drifted (E-RULE-0501)");                      // | || [A.2] SA_ERR    ||
    }                                                                                                                // | || [A.2] SA_CE     ||
    let base = RuleSet::builtin_rev5();                                                                              // | || [A.2] SA_B      ||
    let sample = concat!(                                                                                            // | || [A.2] SA_S0     ||
        "+==[ track ]==+\n| id := \"probe\"\n| python_allowed := false\n",                                           // | || [A.2] SA_S1     ||
        "+==[ layers ]==+\n| [0] data <-- [] ( path: \"data\" )\n"                                                   // | || [A.2] SA_S2     ||
    );                                                                                                               // | || [A.2] SA_SE     ||
    let Ok(fpol) = parse_track_policy_frame(sample.as_bytes(), &base) else {                                         // | || [A.2] SA_FP     ||
        return Err("rules::track_policy self-audit failed: frame extraction drifted (E-RULE-0503)");                 // | || [A.2] SA_E2     ||
    };                                                                                                               // | || [A.2] SA_FPE    ||
    if fpol.track_id != "probe" || fpol.layers.len() != 1 {                                                          // | || [A.2] SA_CHK    ||
        return Err("rules::track_policy self-audit failed: frame fields drifted (E-RULE-0504)");                     // | || [A.2] SA_E3     ||
    }                                                                                                                // | || [A.2] SA_CHKE   ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Signal Triad Gate & DAR Map | AUDIT --> CLOSING ]-----------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `track_policy_triad_gate` over `Option<&TrackPolicy>` and pins 4-Signal Quad + `DAR_MAP`.      | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) on `python_allowed = true` or self-audit trip before releasing `0x10`.        | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `track_policy_self_audit()` then evaluates `pol` or returns `Proceed` on `None`.              | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Track Policy Signal Triad Gate & DAR Map ([STD]) ]------------------------------------------------- | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: Triad Interlock & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/**
 * Runs the `rules::track_policy` Signal Triad gate over an optional [`TrackPolicy`].
 *
 * # Arguments
 * - `pol`: Optional [`TrackPolicy`] evaluated after `track_policy_self_audit` clears.
 *
 * # Returns
 * Quad-state [`TrackPolicyStatus`] (`Halt`, `Rollback`, `Await`, or `Proceed`).
 *
 * # Panics & Invariants
 * - Never panics; fails closed to `Halt` when self-audit fails or `python_allowed == true`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0503 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: malformed layer -> `Rollback`.
 * - `[E-RULE-0504 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Python flag or audit trip -> `Halt`.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn track_policy_triad_gate(pol: Option<&TrackPolicy>) -> TrackPolicyStatus {                                     // | || [A.3] FN_TG     ||
    if track_policy_self_audit().is_err() {                                                                          // | || [A.3] TG_SA     ||
        return TrackPolicyStatus::Halt;                                                                              // | || [A.3] TG_HALT   ||
    }                                                                                                                // | || [A.3] TG_SAE    ||
    match pol {                                                                                                      // | || [A.3] TG_M      ||
        Some(p) => eval_track_policy_status(p).0,                                                                    // | || [A.3] TG_SOME   ||
        None => TrackPolicyStatus::Proceed,                                                                          // | || [A.3] TG_NONE   ||
    }                                                                                                              // ==| || [A.3] TG_ME     ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Rung-4E Track Policy Signal Semantics               | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=20B_16B_seals@R20 | A.2=policy_self_audit@R10 | A.3=triad_gate@R15 | A.4=unit_suite@R5           | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Four-Section Inline Track Policy Unit Suite | Z=0 UNIT_TESTS ]--------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Runs 4 inline tests covering shaped `.frame == .toml` parity, Python halt & Proof Sheet PODs.       | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms `v0.2` Track 0/7 policy contracts and `E-RULE-0501..0504` hold cleanly.                    | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]`; pure in-memory bytes plus real Track 7 pair check.          | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Inline Track Policy Unit Tests ([STD]) ]---------------------------------------------- | || [A.4.1] UNIT_MOD||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] CLIPPY    ||
mod tests {                                                                                                          // | || [A.4] MOD_OPEN  ||
    use super::*;                                                                                                    // | || [A.4] USE_SUPER ||
    /**
     * Sec 1 Always Pass (`B.1`/`B.2`): proves 1:1 `track.toml == track.frame` shaped parity.
     *
     * # Arguments
     * - None; parses equivalent `v0.2` Track 0 contracts in TOML and shaped `.frame` formats.
     *
     * # Returns
     * `()` when both parsers produce identical [`TrackPolicy`] structs and limb masks.
     *
     * # Panics & Invariants
     * - Panics via `unwrap`/`assert_eq!` only if TOML-to-Frame parity or hex masks regress.
     *
     * # Diagnostic & DAR Codes
     * - Verifies clean `+1:PROCEED` decoding (`0` faults across `[E-RULE-0501..0504]`).
     */                                                                                                              // | || [A.4] T1_DOC    ||
    #[test]                                                                                                          // | || [A.4] T1_ATTR   ||
    fn test_track_policy_sec1_always_pass_toml_merge_and_frame_parity() {                                            // | || [A.4] SEC1_PASS ||
        let base = RuleSet::builtin_rev5();                                                                          // | || [A.4] T1_BASE   ||
        let toml_v02 = concat!(                                                                                      // | || [A.4] T1_T0     ||
            "[track]\nid = 'track_0'\nfallback_tier = 'TIER_MIN'\npython_allowed = false\n",                         // | || [A.4] T1_T1     ||
            "[include_house]\nexpected_floors = 7\nexpected_headers = 103\n",                                        // | || [A.4] T1_T2     ||
            "limb_masks = { pass1 = 0x003F, all = 0xFFFF, readers = 0x0001_FFFF }\n",                                // | || [A.4] T1_T3     ||
            "[contracts]\nrequired_surfaces = ['track.toml', 'track.frame']\n",                                      // | || [A.4] T1_T4     ||
            "expected_schema_pairs = 40\nexpected_config_valves = 307\n",                                            // | || [A.4] T1_T5     ||
            "expected_error_codes = 599\nexpected_asm_consts = 142\nexpected_ctest_probes = 117\n",                  // | || [A.4] T1_T6     ||
            "[cmake_house]\nexpected_modules = 7\n"                                                                  // | || [A.4] T1_T7     ||
        );                                                                                                           // | || [A.4] T1_TE     ||
        let frame_v02 = concat!(                                                                                     // | || [A.4] T1_F0     ||
            "+==[ track ]==+\n",                                                                                     // | || [A.4] T1_F1     ||
            "|   <CUBE> [ id := 'track_0' :: fallback_tier := 'TIER_MIN' ]\n",                                       // | || [A.4] T1_F2     ||
            "|   python_allowed := false\n",                                                                         // | || [A.4] T1_F3     ||
            "+==[ include_house ]==+\n",                                                                             // | || [A.4] T1_F4     ||
            "|   <RECTANGLE> [ expected_floors := 7 :: expected_headers := 103 ]\n",                                 // | || [A.4] T1_F5     ||
            "|   <VALVE> limb_masks := { pass1 := 0x003F, ",                                                         // | || [A.4] T1_F6     ||
            "all := 0xFFFF, readers := 0x0001_FFFF }\n",                                                             // | || [A.4] T1_F7     ||
            "+==[ contracts ]==+\n",                                                                                 // | || [A.4] T1_F8     ||
            "|   required_surfaces := [ 'track.toml', 'track.frame' ]\n",                                            // | || [A.4] T1_F9     ||
            "|   [ expected_schema_pairs := 40 :: expected_config_valves := 307 ]\n",                                // | || [A.4] T1_F10    ||
            "|   [ expected_error_codes := 599 :: expected_asm_consts := 142 ]\n",                                   // | || [A.4] T1_F11    ||
            "|   expected_ctest_probes := 117\n",                                                                    // | || [A.4] T1_F12    ||
            "+==[ cmake_house ]==+\n|   expected_modules := 7\n"                                                     // | || [A.4] T1_F13    ||
        );                                                                                                           // | || [A.4] T1_FE     ||
        let p_toml = parse_track_policy_toml(toml_v02.as_bytes(), &base).unwrap();                                   // | || [A.4] T1_PT     ||
        let p_frame = parse_track_policy_frame(frame_v02.as_bytes(), &base).unwrap();                                // | || [A.4] T1_PF     ||
        assert_eq!(p_toml, p_frame);                                                                                 // | || [A.4] T1_EQ     ||
        assert_eq!(p_toml.limb_mask_pass1, 0x003F);                                                                  // | || [A.4] T1_M1     ||
        assert_eq!(p_toml.limb_mask_all, 0xFFFF);                                                                    // | || [A.4] T1_M2     ||
        assert_eq!(p_toml.readers_mask_all, 0x0001_FFFF);                                                            // | || [A.4] T1_M3     ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Sec 2 Never Fail (`B.1`..`B.3`): rejects `python_allowed = true`, bad UTF-8, layers, `8`.
     *
     * # Arguments
     * - None; probes Four-Language halt, invalid UTF-8 frame, broken layer row, and Track `8`.
     *
     * # Returns
     * `()` when every fault path returns `Halt`, `Err`, or `false` as specified.
     *
     * # Panics & Invariants
     * - Panics via `assert!` only if forbidden Python or malformed Track input passes.
     *
     * # Diagnostic & DAR Codes
     * - Exercises `[E-RULE-0501..0504 | Tryte5 243..251]` fault localization directly.
     */                                                                                                              // | || [A.4] T2_DOC    ||
    #[test]                                                                                                          // | || [A.4] T2_ATTR   ||
    fn test_track_policy_sec2_never_fail_rejects_python_and_malformed_layers() {                                     // | || [A.4] SEC2_FAIL ||
        let base = RuleSet::builtin_rev5();                                                                          // | || [A.4] T2_B      ||
        let mut bad_py = TrackPolicy::defaults_from(&base);                                                          // | || [A.4] T2_P0     ||
        bad_py.python_allowed = true;                                                                                // | || [A.4] T2_P1     ||
        let exp_h = (TrackPolicyStatus::Halt, Some(DIAG_RULE_TRACK_POLICY_HALT));                                    // | || [A.4] T2_P2     ||
        assert_eq!(eval_track_policy_status(&bad_py), exp_h);                                                        // | || [A.4] T2_P3     ||
        assert!(parse_track_policy_frame(&[0xFF, 0xFE], &base).is_err());                                            // | || [A.4] T2_U      ||
        assert!(parse_track_policy_frame(b"+==[ layers ]==+\n| [0] broken\n", &base).is_err());                      // | || [A.4] T2_L      ||
        assert!(!is_valid_track_number(8));                                                                          // | || [A.4] T2_R      ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Sec 3 Invariants (`B.1`): verifies explicit empty `header_dirs` and `effective_ruleset`.
     *
     * # Arguments
     * - None; parses Track 7 override TOML and checks merged `max_line_cols` and `c_standards`.
     *
     * # Returns
     * `()` when explicit empty `header_dirs` and effective ruleset overrides match cleanly.
     *
     * # Panics & Invariants
     * - Panics via `unwrap`/`assert!` only if override merging or explicit-dir flags regress.
     *
     * # Diagnostic & DAR Codes
     * - Confirms clean merge behavior with zero faults across `[E-RULE-0501..0504]`.
     */                                                                                                              // | || [A.4] T3_DOC    ||
    #[test]                                                                                                          // | || [A.4] T3_ATTR   ||
    fn test_track_policy_sec3_invariants_shaped_frame_and_effective_merge() {                                        // | || [A.4] SEC3_INV  ||
        let base = RuleSet::builtin_rev5();                                                                          // | || [A.4] T3_B      ||
        let raw = concat!(                                                                                           // | || [A.4] T3_R0     ||
            "[track]\nid = \"track_7\"\npython_allowed = false\n",                                                   // | || [A.4] T3_R1     ||
            "[toolchains]\nc_standards = [\"c11\", \"c23\"]\nheader_dirs = []\n",                                    // | || [A.4] T3_R2     ||
            "[[layers]]\nname = \"rules\"\nrank = 0\npath = \"validator/rules\"\n",                                  // | || [A.4] T3_R3     ||
            "[audit.invariants]\nmax_line_cols = 96\n"                                                               // | || [A.4] T3_R4     ||
        );                                                                                                           // | || [A.4] T3_RE     ||
        let pol = parse_track_policy_toml(raw.as_bytes(), &base).unwrap();                                           // | || [A.4] T3_P      ||
        assert!(pol.has_explicit_header_dirs && pol.header_dirs.is_empty());                                         // | || [A.4] T3_HD     ||
        let eff = pol.effective_ruleset(&base);                                                                      // | || [A.4] T3_EFF    ||
        assert_eq!(eff.max_line_cols, 96);                                                                           // | || [A.4] T3_COL    ||
        assert_eq!(eff.c_standards, vec!["c11", "c23"]);                                                             // | || [A.4] T3_CS     ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Sec 4 Emergence (`A.5`/`C.1`..`C.4`): verifies 16B Proof Sheet, 20B card, and commit gate.
     *
     * # Arguments
     * - None; builds a 1-layer policy and runs Proof Sheet, flight card, projectors, and commit.
     *
     * # Returns
     * `()` when baton `0x10` and `"CLEAR:PROCEED"` emerge end to end across Blocks 4 and 5.
     *
     * # Panics & Invariants
     * - Panics via `assert!` only if Proof Sheet, rail label, or commit gate invariants break.
     *
     * # Diagnostic & DAR Codes
     * - Confirms `0` escalations (`[T-RULE-0500]`) and full baton relay (`0x10`).
     */                                                                                                              // | || [A.4] T4_DOC    ||
    #[test]                                                                                                          // | || [A.4] T4_ATTR   ||
    fn test_track_policy_sec4_emergence_proof_sheet_and_commit_gate() {                                              // | || [A.4] SEC4_EMER ||
        let base = RuleSet::builtin_rev5();                                                                          // | || [A.4] T4_B      ||
        let mut pol = TrackPolicy::defaults_from(&base);                                                             // | || [A.4] T4_P0     ||
        pol.layers.push(TrackLayer {                                                                                 // | || [A.4] T4_P1     ||
            name: "rules".to_string(), path: "validator/rules".to_string(),                                          // | || [A.4] T4_P2     ||
            rank: 0, allowed_dependencies: Vec::new(),                                                               // | || [A.4] T4_P3     ||
        });                                                                                                          // | || [A.4] T4_P4     ||
        let card = track_policy_flight_card(Some(&pol));                                                             // | || [A.4] T4_CARD   ||
        let ps = track_policy_proof_sheet(Some(&pol));                                                               // | || [A.4] T4_PS     ||
        assert!(track_policy_self_audit().is_ok());                                                                  // | || [A.4] T4_SA     ||
        assert!(is_track_policy_ready() && track_policy_status() == "READY");                                        // | || [A.4] T4_RDY    ||
        assert_eq!(ps.validity, 1);                                                                                  // | || [A.4] T4_VAL    ||
        assert_eq!(ps.earned_baton >> 16, TRACK_POLICY_BATON_BIT);                                                   // | || [A.4] T4_BTN    ||
        assert_eq!(project_track_policy_rail_label(&card), "CLEAR:PROCEED");                                         // | || [A.4] T4_RAIL   ||
        assert!(can_commit_track_policy_card(&card));                                                                // | || [A.4] T4_CAN    ||
        assert_eq!(commit_track_policy(&pol), Ok(TRACK_POLICY_BATON_BIT));                                           // | || [A.4] T4_CMT    ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Track Policy Proof Sheet Synthesizer (1x Evaluation) | Z=0 PROOF SYNTHESIS ]--------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `TrackPolicyProofSheet` once (`1x`), interlocking on downward sealed leaves.        | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Releases `TRACK_POLICY_BATON_BIT = 0x10` upward to `src/rules/mod.rs` strictly on safe policies.    | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates Sec 1..4 in one pass; withholds `earned_baton == 0` with `501..=504` on any fault.        | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Track Policy Proof Sheet Synthesizer ([STD]) ]--------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: Section Verdicts, Executable `track_policy_proof_sheet` & 0x10 Relay ] - - - - - - - - -   | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates all 4 proof sections once (`1x`) and synthesizes [`TrackPolicyProofSheet`].
 *
 * # Arguments
 * - `pol`: Optional [`TrackPolicy`] probed in Sec 3 (`None` runs nominal baseline probe).
 *
 * # Returns
 * 16-byte [`TrackPolicyProofSheet`] carrying `TRACK_POLICY_BATON_BIT` (`0x10`) when sound.
 *
 * # Panics & Invariants
 * - Never panics; withholds `earned_baton = 0` and stamps `escalation_code` (`501..=504`) on err.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0501..0504 | Tryte5 243..251]`: encoded in `escalation_code` on fault.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn track_policy_proof_sheet(pol: Option<&TrackPolicy>) -> TrackPolicyProofSheet {                                // | || [A.5] FN_PS     ||
    let sec1: i8 = if track_policy_static_proof() { 1 } else { -2 };                                                 // | || [A.5] PS_S1     ||
    let sec2: i8 = if track_policy_self_audit().is_ok() { 1 } else { -2 };                                           // | || [A.5] PS_S2     ||
    let (s3_stat, diag) = match pol {                                                                                // | || [A.5] PS_S3A    ||
        Some(p) if sec1 > 0 && sec2 > 0 => eval_track_policy_status(p),                                              // | || [A.5] PS_S3B    ||
        None if sec1 > 0 && sec2 > 0 => (TrackPolicyStatus::Proceed, None),                                          // | || [A.5] PS_S3C    ||
        _ => (TrackPolicyStatus::Halt, Some(DIAG_RULE_TRACK_POLICY_HALT)),                                           // | || [A.5] PS_S3D    ||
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
        DIAG_RULE_TRACK_POLICY_HALT.subcode                                                                          // | || [A.5] PS_E5     ||
    };                                                                                                               // | || [A.5] PS_EE     ||
    let earned_baton: u32 = if validity > 0 && t4 >= 0 {                                                             // | || [A.5] PS_B0     ||
        (TRACK_POLICY_BATON_BIT << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                               // ==| || [A.5] PS_B1     ||
    } else {                                                                                                         // | || [A.5] PS_B2     ||
        0                                                                                                            // | || [A.5] PS_B3     ||
    };                                                                                                               // | || [A.5] PS_BE     ||
    TrackPolicyProofSheet {                                                                                          // | || [A.5] PS_LIT    ||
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
// ||   : For Everyday Builders: Confirms every Track's `.toml` and `.frame` blueprints agree and stay Python-free.     : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs 7 compile-time calipers, `track_policy_self_audit`, Signal Triad,          : || [A.6] INTERMED  ||
// ||   :   DAR_MAP, 4-section inline tests, and `track_policy_proof_sheet` covering `v0.2` Track 0/7 shaped frames.    : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-4E (`0x10`) DAR bench interlocking on `VAULT`, `SCHEMA`, `BUILTIN` : || [A.6] ENGINE    ||
// ||   :   and `TOML_LOADER`, releasing `TRACK_POLICY_BATON_BIT` upward strictly on valid non-Python Track policies.   : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    [MIN/REQ] Policy Card   : Sandwich `track_policy_flight_card`, readiness & status probes.     | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] Projectors    : Double-Rail, Tryte5 & DiagTag projectors + 4 safe-stop exits.       | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Module Seal   : `TRACK_POLICY_MODULE_ID`, `TRACK_POLICY_SEALED` & A.5 Proof ref.    | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate   : `can_commit_track_policy_card`, `commit_track_policy` & contract.   | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rd: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.         | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Track Policy Flight Card & Readiness Probes | Z=0 EXEC ]-----------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs `track_policy_proof_sheet` once (`1x`), populates 20B `TrackPolicyFlightCard` & readiness.     | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Exposes one O(1) readiness handshake for `src/rules/mod.rs` and upper Track auditors.               | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Delegates cleanly to Block 4 probes without duplicating parsing work.                               | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Track Policy Flight Card & Readiness Port ([MIN/REQ]) ]-------------------------------------------- | || [C.1.1] EXEC    ||
// || | - - [ Group C.1.1.a: 20B Flight Card Synthesis & Readiness Probes ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Populates a 20-byte stack [`TrackPolicyFlightCard`] by running [`track_policy_proof_sheet`].
 *
 * # Arguments
 * - `pol`: Optional [`TrackPolicy`] reference evaluated once to capture layer count and width.
 *
 * # Returns
 * A fixed 20-byte `#[repr(C)]` [`TrackPolicyFlightCard`] holding Rev 5, `TRACK_POLICY_BATON_BIT`
 * (`0x10`) when earned, layer/column telemetry, rails, and projected Tryte5 sentinel trunk.
 *
 * # Panics & Invariants
 * Never panics. Delegates evaluation strictly once (`1x`) to Block 4 [`track_policy_proof_sheet`].
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0500 | Tryte5 Proceed (246)]`: Valid policy with zero Python and `>= 1` layers.
 * - `[I-RULE-0500 | Tryte5 Await (245)]`: Valid policy with zero layers or `None` (`0x10` held).
 * - `[E-RULE-0501 | Tryte5 TrapBounds (249)]`: Track ID or width out of bounds (`subcode = 501`).
 * - `[E-RULE-0502 | Tryte5 TrapParityCrc (251)]`: Non-UTF-8 or frame mismatch (`subcode = 502`).
 * - `[E-RULE-0503 | Tryte5 Rollback (244)]`: Invalid layer descriptor (`subcode = 503`).
 * - `[E-RULE-0504 | Tryte5 Halt (243)]`: `python_allowed = true` or self-audit trip (`504`).
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn track_policy_flight_card(pol: Option<&TrackPolicy>) -> TrackPolicyFlightCard {                                // | || [C.1] FN_FC     ||
    let ps = track_policy_proof_sheet(pol);                                                                          // | || [C.1] FC_PS     ||
    let (layers, cols) = match pol {                                                                                 // | || [C.1] FC_M0     ||
        Some(p) => (p.layers.len() as u32, p.max_line_cols as u32),                                                  // | || [C.1] FC_M1     ||
        None => (0, 100),                                                                                            // | || [C.1] FC_M2     ||
    };                                                                                                               // | || [C.1] FC_ME     ||
    let trunk = match ps.escalation_code {                                                                           // | || [C.1] FC_T0     ||
        0 if ps.t4_verdict == 1 => Tryte5Trunk::Proceed as u8,                                                       // | || [C.1] FC_T1     ||
        0 => Tryte5Trunk::Await as u8,                                                                               // | || [C.1] FC_T2     ||
        501 => Tryte5Trunk::TrapBounds as u8,                                                                        // | || [C.1] FC_T3     ||
        502 => Tryte5Trunk::TrapParityCrc as u8,                                                                     // | || [C.1] FC_T4     ||
        503 => Tryte5Trunk::Rollback as u8,                                                                          // | || [C.1] FC_T5     ||
        _ => Tryte5Trunk::Halt as u8,                                                                                // | || [C.1] FC_T6     ||
    };                                                                                                               // | || [C.1] FC_TE     ||
    TrackPolicyFlightCard {                                                                                          // | || [C.1] FC_LIT    ||
        interface_rev: TRACK_POLICY_REV,                                                                             // | || [C.1] FC_REV    ||
        baton_bit: if ps.earned_baton != 0 { TRACK_POLICY_BATON_BIT } else { 0 },                                    // | || [C.1] FC_BTN    ||
        layer_count: layers,                                                                                         // | || [C.1] FC_LYR    ||
        max_line_cols: cols,                                                                                         // | || [C.1] FC_COL    ||
        macro_cpi: ps.sec2_validate,                                                                                 // | || [C.1] FC_MC     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_MS     ||
        tryte5_trunk: trunk,                                                                                         // | || [C.1] FC_TRK    ||
        reserved: 0,                                                                                                 // | || [C.1] FC_PAD    ||
    }                                                                                                                // | || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Reports whether `rules::track_policy` passes [`track_policy_self_audit`] cleanly.
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `true` when [`track_policy_self_audit`] returns `Ok(())`; `false` on any self-audit failure.
 *
 * # Panics & Invariants
 * Never panics. Non-destructive in-memory probe with zero filesystem I/O.
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0500 | Tryte5 Proceed (246)]`: `true` when Rung-4E track policy self-audit clears.
 * - `[E-RULE-0504 | Tryte5 Halt (243)]`: `false` when self-audit detects Four-Language drift.
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_track_policy_ready() -> bool {                                                                             // | || [C.1] FN_RDY    ||
    track_policy_self_audit().is_ok()                                                                                // | || [C.1] RDY_B     ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/**
 * Returns a human-readable readiness label for Rung-4E track policy diagnostics.
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `"READY"` when [`is_track_policy_ready`] returns `true`, otherwise `"UNAVAILABLE"`.
 *
 * # Panics & Invariants
 * Never panics. Allocates zero heap memory and returns a static string slice.
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0500 | Tryte5 Proceed (246)]`: `"READY"` when Rung-4E track policy is operational.
 * - `[E-RULE-0504 | Tryte5 Halt (243)]`: `"UNAVAILABLE"` when self-audit fails closed.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn track_policy_status() -> &'static str {                                                                       // | || [C.1] FN_STS    ||
    if is_track_policy_ready() { "READY" } else { "UNAVAILABLE" }                                                    // | || [C.1] STS_B     ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Live Track Policy Projectors | Z=0 PROJECT ]-----------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `TrackPolicyFlightCard` onto 4 exits, Double-Rail, Tryte5 & `E-RULE-050*` tag.             | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe stopping enforces Four-Language boundaries before any Track policy commits `0x10`.             | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Const projectors walk `Closing <-- Audit <-- Body` onto rails, Tryte5 & `E-RULE-050*` tags.         | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exits & Projection Functions ([MIN/REQ]) ]--------------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits, Double-Rail Label, Tryte5 & DiagTag ] - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Track policy valid, zero Python & layers declared -> `T-RULE-0500` )                | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Valid policy with zero layers held calmly -> `I-RULE-0500` )                        | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Out-of-range Track, UTF-8, or bad layer -> `E-RULE-0501..0503` -> Closing <-- Audit)| || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( `python_allowed = true` or self-audit trip -> `E-RULE-0504`, fail-closed halt )     | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects a [`TrackPolicyFlightCard`] onto its Double-Rail `Macro CPI- : Micro -SI` label.
 *
 * # Arguments
 * - `card`: Reference to a 20-byte [`TrackPolicyFlightCard`] synthesized by Block 5 `[C.1]`.
 *
 * # Returns
 * One of `"TRIP:HALT"`, `"THROW:ROLLBACK"`, `"CLEAR:AWAIT"`, or `"CLEAR:PROCEED"`.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics. Checks fail-closed halt states before rollback, await, proceed.
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0500 | Tryte5 Proceed (246)]`: `"CLEAR:PROCEED"` when macro and micro rails clear.
 * - `[I-RULE-0500 | Tryte5 Await (245)]`: `"CLEAR:AWAIT"` on valid zero-layer policies.
 * - `[E-RULE-0501..0503 | Tryte5 Rollback (244)]`: `"THROW:ROLLBACK"` on bounds/UTF-8/layer fault.
 * - `[E-RULE-0504 | Tryte5 Halt (243)]`: `"TRIP:HALT"` on `python_allowed` or self-audit trip.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_track_policy_rail_label(card: &TrackPolicyFlightCard) -> &'static str {                         // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= (TrackPolicyStatus::Halt as i8) {                                     // | || [C.2] PRL_H     ||
        "TRIP:HALT"                                                                                                  // | || [C.2] PRL_HR    ||
    } else if card.micro_si == (TrackPolicyStatus::Rollback as i8) {                                                 // | || [C.2] PRL_R     ||
        "THROW:ROLLBACK"                                                                                             // | || [C.2] PRL_RR    ||
    } else if card.micro_si == (TrackPolicyStatus::Await as i8) {                                                    // | || [C.2] PRL_A     ||
        "CLEAR:AWAIT"                                                                                                // | || [C.2] PRL_AR    ||
    } else {                                                                                                         // | || [C.2] PRL_P     ||
        "CLEAR:PROCEED"                                                                                            // ==| || [C.2] PRL_PR    ||
    }                                                                                                                // | || [C.2] PRL_END   ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Projects a [`TrackPolicyFlightCard`] onto its Tryte5 sentinel trunk byte (`243..=255`).
 *
 * # Arguments
 * - `card`: Reference to a 20-byte [`TrackPolicyFlightCard`] produced by Rung-4E closing probes.
 *
 * # Returns
 * The raw `u8` Tryte5 trunk value stored in `card.tryte5_trunk` (`243..=255`).
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics and performs zero side effects.
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0500 | Tryte5 Proceed (246)]`: `246` on verified zero-Python track policy.
 * - `[I-RULE-0500 | Tryte5 Await (245)]`: `245` on valid zero-layer policy.
 * - `[E-RULE-0501..0504 | Tryte5 243..=251]`: Fault trunk matching bounds, UTF-8, layer, or halt.
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_track_policy_tryte5(card: &TrackPolicyFlightCard) -> u8 {                                       // | || [C.2] FN_PT5    ||
    card.tryte5_trunk                                                                                              // ==| || [C.2] PT5_RET   ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
/**
 * Projects a [`TrackPolicyFlightCard`] onto its canonical Rung-4E diagnostic tag string.
 *
 * # Arguments
 * - `card`: Reference to a 20-byte [`TrackPolicyFlightCard`] carrying rails and Tryte5 trunk.
 *
 * # Returns
 * A static tag string among `"E-RULE-0504"`, `"E-RULE-0501"`, `"E-RULE-0502"`, `"E-RULE-0503"`,
 * `"I-RULE-0500"`, or `"T-RULE-0500"`.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics. Prioritizes fail-closed halt (`E-RULE-0504`) before fault trunks.
 *
 * # Diagnostic & DAR Codes
 * - `[E-RULE-0504 | Tryte5 Halt (243)]`: Returned on `python_allowed = true` or self-audit trip.
 * - `[E-RULE-0501 | Tryte5 TrapBounds (249)]`: Returned for out-of-range Track ID or width.
 * - `[E-RULE-0502 | Tryte5 TrapParityCrc (251)]`: Returned for invalid UTF-8 or frame mismatch.
 * - `[E-RULE-0503 | Tryte5 Rollback (244)]`: Returned for invalid layer declarations.
 * - `[I-RULE-0500 | Tryte5 Await (245)]`: Returned when `micro_si == Await`.
 * - `[T-RULE-0500 | Tryte5 Proceed (246)]`: Returned when all Rung-4E policy gates clear.
 */                                                                                                                  // | || [C.2] DOC_PDT   ||
#[must_use]                                                                                                          // | || [C.2] MU_PDT    ||
pub const fn project_track_policy_diag_tag(card: &TrackPolicyFlightCard) -> &'static str {                           // | || [C.2] FN_PDT    ||
    if card.macro_cpi <= 0 || card.micro_si <= (TrackPolicyStatus::Halt as i8) {                                     // | || [C.2] PDT_H0    ||
        "E-RULE-0504"                                                                                                // | || [C.2] PDT_H1    ||
    } else if card.tryte5_trunk == (Tryte5Trunk::TrapBounds as u8) {                                                 // | || [C.2] PDT_B0    ||
        "E-RULE-0501"                                                                                                // | || [C.2] PDT_B1    ||
    } else if card.tryte5_trunk == (Tryte5Trunk::TrapParityCrc as u8) {                                              // | || [C.2] PDT_U0    ||
        "E-RULE-0502"                                                                                                // | || [C.2] PDT_U1    ||
    } else if card.tryte5_trunk == (Tryte5Trunk::Rollback as u8) {                                                   // | || [C.2] PDT_L0    ||
        "E-RULE-0503"                                                                                                // | || [C.2] PDT_L1    ||
    } else if card.micro_si == (TrackPolicyStatus::Await as i8) {                                                    // | || [C.2] PDT_W0    ||
        "I-RULE-0500"                                                                                                // | || [C.2] PDT_W1    ||
    } else {                                                                                                         // | || [C.2] PDT_OK0   ||
        "T-RULE-0500"                                                                                              // ==| || [C.2] PDT_OK1   ||
    }                                                                                                                // | || [C.2] PDT_END   ||
}                                                                                                                    // | || [C.2] FN_PDTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Identity Seal & Earned Joint Baton | Z=0 RECORD ]-----------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Locks `TRACK_POLICY_MODULE_ID` and compile-time `TRACK_POLICY_SEALED` (`1`) for `rules/mod`.        | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Lets `rules/mod.rs` and upper Track auditors verify Rung 4E in O(1) without redundant re-climbs.    | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Public const module ID and seal flag bound directly to Block 4 `A.5` Proof Sheet discipline.        | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Identity & O(1) Seal Flag ([STD]) ]--------------------------------------------------------- | || [C.3.1] RECORD  ||
// || | - - [ Group C.3.1.a: Identity Seal, Earned Flag & Proof Sheet Anchor ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
/**
 * Canonical dot-separated module identity for `rules::track_policy`.
 *
 * # Value & Invariants
 * Fixed to `"omnicode.track7.validator.omnicheck.rules.track_policy"` matching Block 1 `@id`.
 * Never empty; bound at compile time to Block 5 `[C.3]` identity sealing.
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0500 | Tryte5 Proceed (246)]`: Stable telemetry identifier for Rung-4E policy logs.
 */                                                                                                                  // | || [C.3] DOC_ID    ||
pub const TRACK_POLICY_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.rules.track_policy";                 // ==| || [C.3] SEAL_ID   ||
/**
 * O(1) earned joint seal flag certifying Rung-4E `rules::track_policy` closure (`1`).
 *
 * # Value & Invariants
 * Compile-time constant `1u32` consumed by `rules/mod.rs` and upper Track auditors to verify
 * Rung-4E closure in O(1) without redundant re-climbs.
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0500 | Tryte5 Proceed (246)]`: `1` certifies Rung-4E `0x10` joint seal is active.
 * - `[E-RULE-0004 | Tryte5 Halt (243)]`: Hub compile-time caliper fails if this seal is not `1`.
 */                                                                                                                  // | || [C.3] DOC_SL    ||
pub const TRACK_POLICY_SEALED: u32 = 1;                                                                            // ==| || [C.3] SEALED=1  ||
// || | proof_sheet_ref : Block 4 A.5 `track_policy_proof_sheet` (16B POD; earned_baton >> 16 == 0x10)                  | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Track Policy Commit Gate & Closing Contract | Z=0 COMMIT ]-----------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces `can_commit_track_policy_card` and `commit_track_policy` on non-faulted policies.          | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees Python-allowing or malformed Track policies never earn the Rung-4E `0x10` baton.         | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Validates card revision, `0x10` baton, and T4 polarity before releasing `TRACK_POLICY_BATON_BIT`.   | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Atomic Policy Commit Predicates & Contract ([STD]) ]----------------------------------------------- | || [C.4.1] COMMIT  ||
// || | - - [ Group C.4.1.a: Non-Faulted Baton Commit & Closing Contract ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Verifies whether `card` satisfies the Rung-4E Commit Law before releasing `0x10`.
 *
 * # Arguments
 * - `card`: Reference to a 20-byte [`TrackPolicyFlightCard`] under commit evaluation.
 *
 * # Returns
 * `true` strictly when `interface_rev == TRACK_POLICY_REV`, `baton_bit == TRACK_POLICY_BATON_BIT`,
 * `macro_cpi > 0`, and `micro_si >= 0`; otherwise `false`.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics. Refuses both `-1:ROLLBACK` and `NULL:HALT` cards fail-closed.
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0500 | Tryte5 Proceed (246)]`: `true` on `+1:PROCEED` (`micro_si == 1`).
 * - `[I-RULE-0500 | Tryte5 Await (245)]`: `true` on calm `0:AWAIT` (`micro_si == 0`).
 * - `[E-RULE-0501..0504 | Tryte5 243..=251]`: `false` on any rollback or halt card.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_track_policy_card(card: &TrackPolicyFlightCard) -> bool {                                    // | || [C.4] FN_CAN    ||
    card.interface_rev == TRACK_POLICY_REV                                                                           // | || [C.4] CAN_1     ||
        && card.baton_bit == TRACK_POLICY_BATON_BIT                                                                  // | || [C.4] CAN_2     ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_3     ||
        && card.micro_si >= 0                                                                                      // ==| || [C.4] CAN_4     ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Evaluates `pol` and commits `TRACK_POLICY_BATON_BIT` (`0x10`) strictly when the card clears.
 *
 * # Arguments
 * - `pol`: Reference to the [`TrackPolicy`] under Four-Language and bounds commit verification.
 *
 * # Returns
 * `Ok(TRACK_POLICY_BATON_BIT)` (`0x10`) when [`can_commit_track_policy_card`] returns `true`.
 *
 * # Errors
 * Returns `Err(&'static str)` with the canonical `E-RULE-0501..0504` diagnostic tag string from
 * [`project_track_policy_diag_tag`] whenever the commit gate blocks.
 *
 * # Panics & Invariants
 * Never panics. Synthesizes a fresh [`TrackPolicyFlightCard`] via [`track_policy_flight_card`].
 *
 * # Diagnostic & DAR Codes
 * - `[T-RULE-0500 | Tryte5 Proceed (246)]`: `Ok(0x10)` on verified zero-Python track policies.
 * - `[I-RULE-0500 | Tryte5 Await (245)]`: `Ok(0x10)` on valid zero-layer policies held at rest.
 * - `[E-RULE-0501..0503 | Tryte5 Rollback (244)]`: Bounds, UTF-8, or layer defect rejected cleanly.
 * - `[E-RULE-0504 | Tryte5 Halt (243)]`: `python_allowed = true` or self-audit trip blocks commit.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub fn commit_track_policy(pol: &TrackPolicy) -> Result<u32, &'static str> {                                         // | || [C.4] FN_CMT    ||
    let card = track_policy_flight_card(Some(pol));                                                                  // | || [C.4] CMT_C     ||
    if can_commit_track_policy_card(&card) {                                                                         // | || [C.4] CMT_IF    ||
        Ok(card.baton_bit)                                                                                           // | || [C.4] CMT_OK    ||
    } else {                                                                                                         // | || [C.4] CMT_EL    ||
        Err(project_track_policy_diag_tag(&card))                                                                    // | || [C.4] CMT_ERR   ||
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
// ||   : For Everyday Builders: Closes per-Track policy loading cleanly so every Track folder stays aligned with Rev 5.: || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Ties `TrackLayer`, `TrackPolicy`, `parse_track_policy_{toml,frame}`, Proof Sheet,: || [C.5] INTERMED  ||
// ||   :   and `commit_track_policy` behind `TRACK_POLICY_SEALED == 1` (`0x10`) for `src/rules/mod.rs`.                : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-4E (`0x10`) closure interlocking on `VAULT`, `SCHEMA`, `BUILTIN`,  : || [C.5] ENGINE    ||
// ||   :   and `TOML_LOADER`, feeding verified Track policies upward to Track 8 auditors without upward edges.         : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Track policy parsed, zero-Python & `.toml == .frame` clear (`0x10`).       : || [C.5] WIT_P     ||
// ||   : - witness_await    (0:AWAIT)     : Valid Track policy with zero declared layers held calmly (`I-RULE-0500`).  : || [C.5] WIT_A     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Reverse walk Closing <-- Audit localizes drift (`E-RULE-0501..0503`).      : || [C.5] WIT_R     ||
// ||   : - witness_halt     (NULL:HALT)   : `python_allowed = true` or self-audit trip locks leaf (`E-RULE-0504`).     : || [C.5] WIT_H     ||
// ||   : @scripture_third_key Deuteronomy 2:15 (open:WEB) [C20.94[0-000]]                                              : || [C.5] 3RD_KEY   ||
// ||   :   "Moreover the hand of Yahweh was against them, to destroy them from the midst of the camp, until they were  : || [C.5] 3RD_TXT   ||
// ||   :    consumed."                                                                                                 : || [C.5] 3RD_TXT2  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
