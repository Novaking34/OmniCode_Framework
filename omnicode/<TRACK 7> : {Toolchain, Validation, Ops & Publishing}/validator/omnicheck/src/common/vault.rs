// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 7 Rung 2D Vault Geometry Scanners | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/common/vault.rs                                                          | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.common.vault                                                 | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung 2D - Option A Vault Geometry, Code Rail, Zone & Open-Border Scanners                | || [M.2] LAYER     ||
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
// || | @role          Host Sovereign 143+1 Vault Rulers, Rail Zones, Relief-Decor & Open-Border Scanners               | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-2D Vault Geometry Leaf)                      | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(L) single-line inspection; O(1) pillar math, zone weights & Proof Sheet                        | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=80 Golden | IDEAL=100 Active / 143 Hull | MAX=143+1 LF = 144 B              | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: common/mod.rs | below: error, ascii, lex | consumers: contracts, core, fmt, auditors     | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Zero upward imports (`crate::error` + `super::{ascii,lex}` only; zero dependency on `core`).  | || [M.6] INVAR 2   ||
// || |                3. Enforces exact 143-col/140-col pillar alignment, zone weights & open-border tag geometry.     | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Ezekiel 42:16                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "He measured the east side with the measuring reed, five hundred reeds, with the measuring reed round       : || [Z:-1] KJV_TXT  ||
// ||   :    about."                                                                                                    : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web Revelation 21:18                                                                               : || [Z:-1] WEB (+1) ||
// ||   :   "The construction of its wall was jasper. The city was pure gold, like pure glass."                         : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C88.184[+-+00]] (Ezekiel 42:16) | [C127.223[++-+0]] (Revelation 21:18) dual-witness coords    : || [Z:-1] ANCHOR   ||
// ||   : @principle     Exact measuring reeds govern Sovereign Vault walls, pillars, and open-border beams             : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:28d157ea66a1669cf33dabf2:a555b175493481cc98a3ba400a00f7374c88806fd7b0c46a      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Measures every Sovereign frame wall, pillar, column zone, and open-border doc beam   : || [M.8] HUMAN     ||
// ||   :     with one shared measuring reed so formatters and validators always agree on exact widths.                 : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Owns vault/tablet/adoc/md rulers, `CodeRailMarker`, `ColumnZoneMetrics`,       : || [M.8] INTERMED  ||
// ||   :     `contains_z_compact`, `strip_metadata_line_decor`, open-border taggers & `is_md_v2_seal_exempt_line`.     : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Zero-dep Rung-2D (`0x08`) leaf chaining `ERROR_SEALED`, `ASCII_SEALED`: || [M.8] ENGINE    ||
// ||   :     and `LEX_SEALED`, erasing sideways `fmt -> auditors::metadata` and upward `vault -> core` imports.        : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, bounded Rust ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.      : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Sovereign Vault Geometry Axioms   | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Mod Doc | O.2 Firewall | O.3 Pins | O.4 Types & PODs | O.5 Model | O.6 Gate     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Rung-2D Vault Geometry Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]----------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Zero-dep Rung-2D Option A vault, rail-zone & open-border ontology (`O.1..O.6`).   | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc       : Multi-line `/*! ... */` docs mapping `E-CORE-0801..0804` codes.     | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Downward Firewall    : Strictly Rung-1 `error` + Rung-2A/2C `ascii`/`lex` imports only.    | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Vault & Zone Rulers  : `143`/`140`/`100`/`112` widths, pillar cols & 5 asymmetric weights. | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Types, PODs & Codes  : `CodeRailMarker`, `ColumnZoneMetrics`, 20B/16B PODs & `0801..0804`. | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Documentation & Rung-2D Diagnostic Charter | Z=0 THRESHOLD ]------------------------------------+ || [O.1] CRATE_DOC ||
// || | DOC: WHAT - Documents Sovereign 143+1 vault rulers, code rails, column zones, open-border seams & `0801..0804`. | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Centralizes every geometric constant and line-decor predicate beneath `contracts`, `core` & `fmt`.  | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Uses Option A multi-line docstring window (`/*!` .. ` */` on rail) keeping `cargo doc` clean.       | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Option A Module Rustdoc ([MIN/REQ]) ]------------------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Inner Module Documentation & Rung-2D Diagnostic Map ] - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Shared Rung-2D Option A Sovereign Vault rulers, rail-zone metrics, and open-border scanners.
 *
 * ### For Everyday Builders & Non-Programmers
 * Holds the exact rulers for `143`-column Sovereign code frames, `100`-column documentation
 * beams, right-hand hotlink gutters, and Markdown `OMNI-SEAL-V2` lines.
 *
 * ### For Systems Programmers & CPI-SI DAR Agents
 * Stands as Rung `2D` (`VAULT_BATON_BIT = 0x08`) strictly downward on Rung `1` (`crate::error`),
 * Rung `2A` (`super::ascii`), and Rung `2C` (`super::lex`). Removes upward `vault -> core` and
 * sideways `fmt -> auditors::metadata` imports across the crate DAG.
 *
 * ### Module Diagnostic & DAR Codes
 * - `[E-CORE-0801 | Tryte5 249/0xF9 TrapBounds    | -1:ROLLBACK]`: Line exceeds vault hull width.
 * - `[E-CORE-0802 | Tryte5 249/0xF9 TrapBounds    | -1:ROLLBACK]`: Active code cuts into gutter.
 * - `[E-CORE-0803 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Framed line missing pillar rail.
 * - `[E-CORE-0804 | Tryte5 243/0xF3 Halt          | NULL:HALT]`: Downward seal or self-audit trip.
 */                                                                                                                  // | || [O.1] MOD_DOC   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Downward-Only Import Firewall | Z=0 FIREWALL ]---------------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits strictly Rung-1 `crate::error` and Rung-2A/2C `super::{ascii,lex}` bindings.                 | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Rung 2D acyclic and strictly below `contracts.rs`, `core.rs`, `fmt/`, and all `auditors/`.    | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports inside `O.2.1` with zero leakage into Blocks 3, 4, or 5.                     | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Sealed Rung-1 & Rung-2A/2C Imports ([MIN/REQ]) ]--------------------------------------------------- | || [O.2.1] CORE_FW ||
// || | - - [ Group O.2.1.a: Error Trunks & Downward Rung-2A/2C Baton Bindings ] - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
use crate::error::{ERROR_SEALED, Tryte5Trunk};                                                                       // | || [O.2] USE_ERR   ||
use super::ascii::{ASCII_SEALED, ascii_static_proof};                                                                // | || [O.2] USE_ASC   ||
use super::lex::{LEX_SEALED, lex_static_proof};                                                                    // ==| || [O.2] USE_LEX   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Vault, Tablet, Open-Border & Asymmetric Zone Rulers | Z=0 PINS ]-----------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Option A `143+1`, transitional `140`, `.tablet` `100`, `.adoc`/`.md` & asymmetric zone pins.  | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Single source of geometric truth re-exported by `core.rs` and consumed directly by `fmt/` & rules.  | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Pinned statically in Block 4 `A.1` const assertions alongside downward Rung 1/2A/2C seals.          | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Interface Revision, Baton Bit & Vault/Tablet Column Coordinates ([MIN/REQ]) ]---------------------- | || [O.3.1] VLT_PIN ||
// || | - - [ Group O.3.1.a: Rev 5, Baton 0x08, Tablet 100 & Sovereign 143/140 Pillars ] - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * Interface revision pin for `common::vault` (`Rev 5`).
 *
 * # Value & Invariants
 * - Fixed at `5` (`u32`), checked compile-time in Block 4 `A.1` and stamped onto every
 *   [`VaultFlightCard::rev`] before Block 5 `C.4` [`can_commit_vault_card`] clears commit.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0804 | Tryte5 243/0xF3 Halt | NULL:HALT]`: stamped rev drift or self-audit trip.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const VAULT_REV: u32 = 5;                                                                                      // ==| || [PIN] REV=5     ||
/**
 * Earned child baton bit assigned to Rung-2D `common::vault` inside `src/common/mod.rs` (`0x08`).
 *
 * # Value & Invariants
 * - Single-bit power-of-two mask (`0x08`), disjoint from sibling Rung-2A..2C/2E leaf bits
 *   and released only when [`VaultProofSheet`] certifies validity.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0804 | Tryte5 243/0xF3 Halt | NULL:HALT]`: withheld to `0` on self-audit fault.
 */                                                                                                                  // | || [O.3] DOC_BTN   ||
pub const VAULT_BATON_BIT: u32 = 0x08;                                                                             // ==| || [PIN] BATON=08  ||
/**
 * Maximum Markdown Block 1 `@scripture_seal OMNI-SEAL-V2:` line width ceiling (`112` cols).
 *
 * # Value & Invariants
 * - Fixed at `112` (`usize`), accommodating fixed-length V2 seal lines inside `<= 100`-col
 *   open-border Markdown files via [`is_md_v2_seal_exempt_line`].
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0801 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: line width exceeds ceiling.
 */                                                                                                                  // | || [O.3] DOC_MDV2  ||
pub const MD_V2_SEAL_MAX_COLS: usize = 112;                                                                        // ==| || [PIN] MDV2=112  ||
/**
 * Exact line length required on every row of a legacy `100`-col `.tablet` vault.
 *
 * # Value & Invariants
 * - Fixed at `100` (`usize`), strictly `> TABLET_PILLAR_COL` (`77`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0801 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: `.tablet` hull width drift.
 */                                                                                                                  // | || [O.3] DOC_TVC   ||
pub const TABLET_VAULT_COLS: usize = 100;                                                                            // | || [PIN] TVC=100   ||
/**
 * One-based column index of the central pillar inside a `100`-col `.tablet` vault (`77`).
 *
 * # Value & Invariants
 * - Fixed at `77` (`usize`), strictly `> TABLET_ROOM_RIGHT_COL` (`75`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0803 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: pillar alignment drift.
 */                                                                                                                  // | || [O.3] DOC_TPC   ||
pub const TABLET_PILLAR_COL: usize = 77;                                                                             // | || [PIN] TPC=77    ||
/**
 * One-based left outer column index of an Inner Room inside a `.tablet` vault (`3`).
 *
 * # Value & Invariants
 * - Fixed at `3` (`usize`), strictly `< TABLET_ROOM_RIGHT_COL` (`75`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0803 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: inner-room rail drift.
 */                                                                                                                  // | || [O.3] DOC_TRL   ||
pub const TABLET_ROOM_LEFT_COL: usize = 3;                                                                           // | || [PIN] TRL=3     ||
/**
 * One-based right outer column index of an Inner Room inside a `.tablet` vault (`75`).
 *
 * # Value & Invariants
 * - Fixed at `75` (`usize`), exactly `TABLET_PILLAR_COL - 2`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0803 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: inner-room right rail drift.
 */                                                                                                                  // | || [O.3] DOC_TRR   ||
pub const TABLET_ROOM_RIGHT_COL: usize = 75;                                                                         // | || [PIN] TRR=75    ||
/**
 * Transitional legacy Sovereign Vellum Vault column width (`140` cols).
 *
 * # Value & Invariants
 * - Fixed at `140` (`usize`), recognized by [`is_supported_vault_width`] for `-1:OUTDATED`
 *   compatibility before Option A `143`-col promotion.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0801 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: unsupported hull width.
 */                                                                                                                  // | || [O.3] DOC_LVC   ||
pub const LEGACY_VAULT_COLS: usize = 140;                                                                            // | || [PIN] LVC=140   ||
/**
 * One-based starting column of the Pillar inside transitional `140`-col frames (`120`).
 *
 * # Value & Invariants
 * - Fixed at `120` (`usize`), corresponding to 0-based byte offset `119`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0803 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: legacy pillar misalignment.
 */                                                                                                                  // | || [O.3] DOC_LPC   ||
pub const LEGACY_VAULT_PILLAR_COL: usize = 120;                                                                      // | || [PIN] LPC=120   ||
/**
 * Option A Sovereign Vellum Vault visible column width (`143` + `1` LF = `144` B).
 *
 * # Value & Invariants
 * - Fixed at `143` (`usize`), locking `144`-byte (`12^2`) physical lines across all active
 *   code, schema, and build files.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0801 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: line overflows `143` cols.
 */                                                                                                                  // | || [O.3] DOC_SVC   ||
pub const SOVEREIGN_VAULT_COLS: usize = 143;                                                                       // ==| || [PIN] SVC=143   ||
/**
 * One-based starting column of the Pillar inside Option A `143`-col frames (`cols 123..124`).
 *
 * # Value & Invariants
 * - Fixed at `123` (`usize`), corresponding to 0-based byte offset `122` returned by
 *   [`vault_pillar_idx_for_width`].
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0803 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: missing or shifted pillar.
 */                                                                                                                  // | || [O.3] DOC_SPC   ||
pub const SOVEREIGN_PILLAR_COL: usize = 123;                                                                       // ==| || [PIN] SPC=123   ||
/**
 * One-based right rail column of Inner Room inside Option A `143`-col frames (`Lucas L(10)=121`).
 *
 * # Value & Invariants
 * - Fixed at `121` (`usize`), strictly `SOVEREIGN_PILLAR_COL - 2`, matching 0-based index `120`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0803 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: inner-room right rail drift.
 */                                                                                                                  // | || [O.3] DOC_SRR   ||
pub const SOVEREIGN_ROOM_RIGHT_COL: usize = 121;                                                                   // ==| || [PIN] SRR=121   ||
// || | - - [ Group O.3.1.b: Code Zone Lanes, Open-Border Beams & Asymmetric Score Weights ] - - - - - - - - - - - - -  | || [GRP] O.3.1.b   ||
/**
 * Golden code column ceiling (`1..=80` cols) carrying `+1` asymmetric zone weight.
 *
 * # Value & Invariants
 * - Fixed at `80` (`usize`), strictly `< CODE_RISKY_MAX_COLS` (`100`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0802 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: zone boundary baseline.
 */                                                                                                                  // | || [O.3] DOC_CGC   ||
pub const CODE_GOLDEN_COLS: usize = 80;                                                                              // | || [PIN] CGC=80    ||
/**
 * Risky-but-valid code column ceiling (`81..=100` cols) carrying neutral `0` zone weight.
 *
 * # Value & Invariants
 * - Fixed at `100` (`usize`), separating clean Option A code from `Zone3:Refactor` lines.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0802 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: active code exceeds `100` cols.
 */                                                                                                                  // | || [O.3] DOC_CRC   ||
pub const CODE_RISKY_MAX_COLS: usize = 100;                                                                          // | || [PIN] CRC=100   ||
/**
 * One-based gap column (`122`, 0-based offset `121`) directly before the central pillar gutter.
 *
 * # Value & Invariants
 * - Fixed at `122` (`usize`), strictly `SOVEREIGN_PILLAR_COL - 1`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0802 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: active code cuts into gutter.
 */                                                                                                                  // | || [O.3] DOC_GSC   ||
pub const GUTTER_START_COL: usize = 122;                                                                             // | || [PIN] GSC=122   ||
/**
 * Standard line ceiling for modern AsciiDoc (`.adoc`) open-border documents (`100`).
 *
 * # Value & Invariants
 * - Fixed at `100` (`usize`), paired with [`ADOC_CEILING_COLS`].
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0801 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: `.adoc` width exceeds `100`.
 */                                                                                                                  // | || [O.3] DOC_AMC   ||
pub const ADOC_MAX_LINE_COLS: usize = 100;                                                                           // | || [PIN] AMC=100   ||
/**
 * Legacy extended line ceiling retained for unwrapped legacy `.adoc` prose/tables (`1024`).
 *
 * # Value & Invariants
 * - Fixed at `1024` (`usize`), used strictly for `-1:OUTDATED` untagged `.adoc` archives.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0801 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: legacy `.adoc` exceeds `1024`.
 */                                                                                                                  // | || [O.3] DOC_LAM   ||
pub const LEGACY_ADOC_MAX_LINE_COLS: usize = 1024;                                                                   // | || [PIN] LAM=1024  ||
/**
 * Canonical open-border ceiling/floor width (`100`-col tagged beams) for modern `.adoc` files.
 *
 * # Value & Invariants
 * - Fixed at `100` (`usize`), enforced by [`is_tagged_open_border_adoc_open`] and close checks.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0801 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: `.adoc` beam width mismatch.
 */                                                                                                                  // | || [O.3] DOC_ACC   ||
pub const ADOC_CEILING_COLS: usize = 100;                                                                            // | || [PIN] ACC=100   ||
/**
 * Standard line ceiling for modern Markdown (`.md`) open-border documents (`100`).
 *
 * # Value & Invariants
 * - Fixed at `100` (`usize`), paired with [`MD_CEILING_COLS`] and [`MD_V2_SEAL_MAX_COLS`].
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0801 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: `.md` width exceeds `100`.
 */                                                                                                                  // | || [O.3] DOC_MMC   ||
pub const MD_MAX_LINE_COLS: usize = 100;                                                                             // | || [PIN] MMC=100   ||
/**
 * Canonical open-border ceiling/floor width (`100`-col HTML-comment seams) for modern `.md`.
 *
 * # Value & Invariants
 * - Fixed at `100` (`usize`), enforced by [`is_tagged_open_border_md_open`] and close checks.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0801 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: `.md` beam width mismatch.
 */                                                                                                                  // | || [O.3] DOC_MCC   ||
pub const MD_CEILING_COLS: usize = 100;                                                                              // | || [PIN] MCC=100   ||
/**
 * Asymmetric zone score weight for Golden (`1..=80`) active code lines (`+1`).
 *
 * # Value & Invariants
 * - Fixed at `1` (`i64`); the sole positive weight inside
 *   [`ColumnZoneMetrics::asymmetric_score_100`].
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0804 | Tryte5 243/0xF3 Halt | NULL:HALT]`: weight ordering verified in self-audit.
 */                                                                                                                  // | || [O.3] DOC_ZWG   ||
pub const ZONE_WEIGHT_GOLDEN: i64 = 1;                                                                               // | || [PIN] ZWG=+1    ||
/**
 * Asymmetric zone score weight for RiskyValid (`81..=100`) active code lines (`0`).
 *
 * # Value & Invariants
 * - Fixed at `0` (`i64`); neutral weight between Golden (`+1`) and RefactorOptimize (`-4`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0804 | Tryte5 243/0xF3 Halt | NULL:HALT]`: weight ordering verified in self-audit.
 */                                                                                                                  // | || [O.3] DOC_ZWR   ||
pub const ZONE_WEIGHT_RISKY: i64 = 0;                                                                                // | || [PIN] ZWR=0     ||
/**
 * Asymmetric zone score weight for RefactorOptimize (`101..=max`) lines (`-4`).
 *
 * # Value & Invariants
 * - Fixed at `-4` (`i64`); advisory negative weight driving narrow readable code lines.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0802 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: adjacent to gutter-cut zone.
 */                                                                                                                  // | || [O.3] DOC_ZWF   ||
pub const ZONE_WEIGHT_REFACTOR: i64 = -4;                                                                            // | || [PIN] ZWF=-4    ||
/**
 * Asymmetric zone score weight for GutterCut code-into-gutter lines (`-15`).
 *
 * # Value & Invariants
 * - Fixed at `-15` (`i64`); heavy penalty when active code collides with right-hand hotlinks.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0802 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: active code cuts into gutter.
 */                                                                                                                  // | || [O.3] DOC_ZWC   ||
pub const ZONE_WEIGHT_GUTTER_CUT: i64 = -15;                                                                         // | || [PIN] ZWC=-15   ||
/**
 * Asymmetric zone score weight for framed lines overflowing `vault_cols` (`-25`).
 *
 * # Value & Invariants
 * - Fixed at `-25` (`i64`); steepest penalty strictly below [`ZONE_WEIGHT_GUTTER_CUT`].
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0801 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: framed hull overflow.
 */                                                                                                                  // | || [O.3] DOC_ZWO   ||
pub const ZONE_WEIGHT_OVERFLOW: i64 = -25;                                                                         // ==| || [PIN] ZWO=-25   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Rail/Zone Ontology, 20B Flight Card, 16B Proof Sheet & Diagnostic Presets | Z=0 ONTOLOGY ]-------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `CodeRailMarker`, `ColumnZone`, `ColumnZoneMetrics`, `VaultStatus`, PODs & `0801..0804`.    | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Gives `core.rs`, `fmt/zones.rs`, and all auditors exact zero-float zone scoring & DAR fault codes.  | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `O.4.1` defines rail/zone types; `O.4.2` locks T4 status, PODs & `crate::error` `0801..0804`.       | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Option A Code Rail Marker & Column-Zone Telemetry Types ([MIN/REQ]) ]------------------------------ | || [O.4.1] RAIL_ZN ||
// || | - - [ Group O.4.1.a: `CodeRailMarker`, `ColumnZone` & `ColumnZoneMetrics` ] - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
/**
 * Option A active-code rail separator tokens pairing source with right-gutter hotlinks.
 *
 * # Variants
 * - `SlashPin2`, `SlashPin1`, `SlashStd`: C/C++/Rust/Go slash-comment rail tokens.
 * - `HashPin2`, `HashPin1`, `HashStd`: TOML/CMake/Makefile/Shell/Slate hash-comment rail tokens.
 * - `FramePipe`: raw `.frame` pipe rail token (single pipe, space, double-pipe pillar).
 *
 * # Invariants
 * - Every marker ends with the 2-pipe Sovereign Pillar aligned at `pillar_idx`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0802 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: code intrudes into rail token.
 * - `[E-CORE-0803 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: malformed or shifted rail.
 */                                                                                                                  // | || [O.4] DOC_CRM   ||
#[derive(Debug, Clone, Copy, PartialEq, Eq)]                                                                         // | || [O.4] CRM_DRV   ||
pub enum CodeRailMarker {                                                                                            // | || [O.4] CRM_DEF   ||
    /**
     * Rust/C double-pinned ABI rail (slash + `==|` + pillar, len 9; max 114 code cols at 143).
     */                                                                                                              // | || [O.4] CRM_D1    ||
    SlashPin2,                                                                                                       // | || [O.4] CRM_V1    ||
    /**
     * Rust/C single-pinned rail (slash + `=|` + pillar, len 8; max 115 code cols at 143).
     */                                                                                                              // | || [O.4] CRM_D2    ||
    SlashPin1,                                                                                                       // | || [O.4] CRM_V2    ||
    /**
     * Rust/C standard framed rail (slash + `|` + pillar, len 7; max 116 code cols at 143).
     */                                                                                                              // | || [O.4] CRM_D3    ||
    SlashStd,                                                                                                        // | || [O.4] CRM_V3    ||
    /**
     * TOML/CMake/Slate double-pinned rail (hash + `==|` + pillar, len 8; max 115 cols at 143).
     */                                                                                                              // | || [O.4] CRM_D4    ||
    HashPin2,                                                                                                        // | || [O.4] CRM_V4    ||
    /**
     * TOML/CMake/Slate single-pinned rail (hash + `=|` + pillar, len 7; max 116 cols at 143).
     */                                                                                                              // | || [O.4] CRM_D5    ||
    HashPin1,                                                                                                        // | || [O.4] CRM_V5    ||
    /**
     * TOML/CMake/Slate standard rail (hash + `|` + pillar, len 6; max 117 code cols at 143).
     */                                                                                                              // | || [O.4] CRM_D6    ||
    HashStd,                                                                                                         // | || [O.4] CRM_V6    ||
    /**
     * Raw `.frame` pipe rail (`|` + space + pillar, len 4; max 119 code cols at 143).
     */                                                                                                              // | || [O.4] CRM_D7    ||
    FramePipe,                                                                                                       // | || [O.4] CRM_V7    ||
    /**
     * NASM double-pinned ABI rail (`;` + `==|` + pillar, len 8; max 115 code cols at 143).
     */                                                                                                              // | || [O.4] CRM_D8    ||
    SemiPin2,                                                                                                        // | || [O.4] CRM_V8    ||
    /**
     * NASM single-pinned rail (`;` + `=|` + pillar, len 7; max 116 code cols at 143).
     */                                                                                                              // | || [O.4] CRM_D9    ||
    SemiPin1,                                                                                                        // | || [O.4] CRM_V9    ||
    /**
     * NASM standard framed rail (`;` + `|` + pillar, len 6; max 117 code cols at 143).
     */                                                                                                              // | || [O.4] CRM_D10   ||
    SemiStd,                                                                                                         // | || [O.4] CRM_V10   ||
    /**
     * GAS/LD C-block double-pinned rail (C-block open + `==|` + pillar, len 9; C-block close).
     */                                                                                                              // | || [O.4] CRM_D11   ||
    CBlockPin2,                                                                                                      // | || [O.4] CRM_V11   ||
    /**
     * GAS/LD C-block single-pinned rail (C-block open + `=|` + pillar, len 8; C-block close).
     */                                                                                                              // | || [O.4] CRM_D12   ||
    CBlockPin1,                                                                                                      // | || [O.4] CRM_V12   ||
    /**
     * GAS/LD C-block standard rail (C-block open + `|` + pillar, len 7; C-block close).
     */                                                                                                              // | || [O.4] CRM_D13   ||
    CBlockStd,                                                                                                       // | || [O.4] CRM_V13   ||
}                                                                                                                    // | || [O.4] CRM_END   ||
impl CodeRailMarker {                                                                                                // | || [O.4] CRM_IMP   ||
    /**
     * Returns the literal framed rail marker token for this variant.
     *
     * # Arguments
     * - `self`: Rail marker variant (`Slash*`, `Hash*`, `Semi*`, `CBlock*`, or `FramePipe`).
     *
     * # Returns
     * - Static 7-bit ASCII rail string terminating with the 2-pipe Sovereign Pillar.
     *
     * # Panics & Invariants
     * - Never panics; pure `const fn`, `O(1)` exhaustive match.
     *
     * # Diagnostic & DAR Codes
     * - `[E-CORE-0803 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: pillar token check.
     */                                                                                                              // | || [O.4] CRM_AS_D  ||
    #[must_use]                                                                                                      // | || [O.4] CRM_AS_M  ||
    pub const fn as_str(self) -> &'static str {                                                                      // | || [O.4] CRM_AS_F  ||
        match self {                                                                                                 // | || [O.4] CRM_AS_B  ||
            Self::SlashPin2 => "// ==| ||",                                                                          // | || [O.4] CRM_A1    ||
            Self::SlashPin1 => "// =| ||",                                                                           // | || [O.4] CRM_A2    ||
            Self::SlashStd => "// | ||",                                                                             // | || [O.4] CRM_A3    ||
            Self::HashPin2 => "# ==| ||",                                                                            // | || [O.4] CRM_A4    ||
            Self::HashPin1 => "# =| ||",                                                                             // | || [O.4] CRM_A5    ||
            Self::HashStd => "# | ||",                                                                               // | || [O.4] CRM_A6    ||
            Self::FramePipe => "| ||",                                                                               // | || [O.4] CRM_A7    ||
            Self::SemiPin2 => "; ==| ||",                                                                            // | || [O.4] CRM_A8    ||
            Self::SemiPin1 => "; =| ||",                                                                             // | || [O.4] CRM_A9    ||
            Self::SemiStd => "; | ||",                                                                               // | || [O.4] CRM_A10   ||
            Self::CBlockPin2 => "/* ==| ||",                                                                         // | || [O.4] CRM_A11   ||
            Self::CBlockPin1 => "/* =| ||",                                                                          // | || [O.4] CRM_A12   ||
            Self::CBlockStd => "/* | ||",                                                                            // | || [O.4] CRM_A13   ||
        }                                                                                                            // | || [O.4] CRM_AS_E  ||
    }                                                                                                                // | || [O.4] CRM_AS_X  ||
    /**
     * Returns the right-hand outer closing wall expected after the 17-column gutter label.
     *
     * # Arguments
     * - `self`: Active rail marker variant.
     *
     * # Returns
     * - C-block closing wall (double-pipe + star-slash) for `CBlock*`; double-pipe otherwise.
     *
     * # Panics & Invariants
     * - Never panics; pure `const fn`, `O(1)`.
     *
     * # Diagnostic & DAR Codes
     * - `[E-CORE-0803 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: right wall check.
     */                                                                                                              // | || [O.4] CRM_CW_D  ||
    #[must_use]                                                                                                      // | || [O.4] CRM_CW_M  ||
    pub const fn closing_wall(self) -> &'static str {                                                                // | || [O.4] CRM_CW_F  ||
        match self {                                                                                                 // | || [O.4] CRM_CW_B  ||
            Self::CBlockPin2 | Self::CBlockPin1 | Self::CBlockStd => "|| */",                                        // | || [O.4] CRM_CW1   ||
            _ => "||",                                                                                               // | || [O.4] CRM_CW2   ||
        }                                                                                                            // | || [O.4] CRM_CW_E  ||
    }                                                                                                                // | || [O.4] CRM_CW_X  ||
    /**
     * Computes maximum active-code columns permitted before colliding into `pillar_idx`.
     *
     * # Arguments
     * - `self`: Active rail marker variant determining token width (`4..=9` bytes).
     * - `pillar_idx`: Zero-based byte offset of the Sovereign Pillar (`122` at `143` cols).
     *
     * # Returns
     * - Maximum code column ceiling (`usize`) leaving a 1-space breathing gap before rail.
     *
     * # Panics & Invariants
     * - Never panics; uses `saturating_sub` for all small `pillar_idx` inputs.
     *
     * # Diagnostic & DAR Codes
     * - `[E-CORE-0802 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: code exceeds ceiling.
     */                                                                                                              // | || [O.4] CRM_MC_D  ||
    #[must_use]                                                                                                      // | || [O.4] CRM_MC_M  ||
    pub const fn max_code_cols_for_pillar(self, pillar_idx: usize) -> usize {                                        // | || [O.4] CRM_MC_F  ||
        ((pillar_idx + 2).saturating_sub(self.as_str().len())).saturating_sub(1)                                   // ==| || [O.4] CRM_MC_B  ||
    }                                                                                                                // | || [O.4] CRM_MC_X  ||
}                                                                                                                    // | || [O.4] CRM_IMPE  ||
/**
 * Column zone classification along an Option A `143`-column code card.
 *
 * # Variants
 * - `Golden`: `1..=80` cols (`+1` weight).
 * - `RiskyValid`: `81..=100` cols (`0` weight).
 * - `RefactorOptimize`: `101..=max_code` cols (`-4` advisory weight).
 * - `GutterCut`: `> max_code` cols (`-15` weight).
 * - `HullOverflow`: `> vault_cols` (`-25` weight).
 *
 * # Invariants
 * - Partitions every framed code row into exactly one ordered hygiene zone.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0801 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: `HullOverflow`.
 * - `[E-CORE-0802 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: `GutterCut`.
 */                                                                                                                  // | || [O.4] DOC_CZ    ||
#[derive(Debug, Clone, Copy, PartialEq, Eq)]                                                                         // | || [O.4] CZ_DRV    ||
pub enum ColumnZone {                                                                                                // | || [O.4] CZ_DEF    ||
    /**
     * Zone 1 (`1..=80`): golden narrow code lane (`+1` weight).
     */                                                                                                              // | || [O.4] CZ_D1     ||
    Golden,                                                                                                          // | || [O.4] CZ_V1     ||
    /**
     * Zone 2 (`81..=100`): risky-but-valid code lane (`0` weight).
     */                                                                                                              // | || [O.4] CZ_D2     ||
    RiskyValid,                                                                                                      // | || [O.4] CZ_V2     ||
    /**
     * Zone 3 (`101..=max_code`): refactor/optimize advisory zone (`-4` weight).
     */                                                                                                              // | || [O.4] CZ_D3     ||
    RefactorOptimize,                                                                                                // | || [O.4] CZ_V3     ||
    /**
     * Zone 4 (`> max_code`): cuts into OmniCode hotlink gutter (`-15` weight).
     */                                                                                                              // | || [O.4] CZ_D4     ||
    GutterCut,                                                                                                       // | || [O.4] CZ_V4     ||
    /**
     * Zone 5 (`> vault_cols`): overflows framed Option A width (`-25` weight).
     */                                                                                                              // | || [O.4] CZ_D5     ||
    HullOverflow,                                                                                                    // | || [O.4] CZ_V5     ||
}                                                                                                                    // | || [O.4] CZ_END    ||
/**
 * Aggregated column-zone telemetry and deterministic integer `[-100, +100]` hygiene score.
 *
 * # Fields
 * - `golden`, `risky_valid`, `refactor_optimize`, `gutter_cut`, `hull_overflow`: per-zone counts.
 *
 * # Invariants
 * - Zero floating-point arithmetic; `asymmetric_score_100` clamps strictly to `-100..=100`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0801 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: `hull_overflow > 0`.
 * - `[E-CORE-0802 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: `gutter_cut > 0`.
 */                                                                                                                  // | || [O.4] DOC_CZM   ||
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]                                                                // | || [O.4] CZM_DRV   ||
pub struct ColumnZoneMetrics {                                                                                       // | || [O.4] CZM_DEF   ||
    /**
     * Active code lines resting inside the `1..=80` golden zone.
     */                                                                                                              // | || [O.4] CZM_F1    ||
    pub golden: usize,                                                                                               // | || [O.4] CZM_V1    ||
    /**
     * Active code lines resting inside the `81..=100` risky-but-valid zone.
     */                                                                                                              // | || [O.4] CZM_F2    ||
    pub risky_valid: usize,                                                                                          // | || [O.4] CZM_V2    ||
    /**
     * Active code lines inside `101..=max_code` flagged for refactor review.
     */                                                                                                              // | || [O.4] CZM_F3    ||
    pub refactor_optimize: usize,                                                                                    // | || [O.4] CZM_V3    ||
    /**
     * Active code lines cutting into the OmniCode hotlink gutter.
     */                                                                                                              // | || [O.4] CZM_F4    ||
    pub gutter_cut: usize,                                                                                           // | || [O.4] CZM_V4    ||
    /**
     * Framed lines overflowing canonical Option A width.
     */                                                                                                              // | || [O.4] CZM_F5    ||
    pub hull_overflow: usize,                                                                                        // | || [O.4] CZM_V5    ||
}                                                                                                                    // | || [O.4] CZM_END   ||
impl ColumnZoneMetrics {                                                                                             // | || [O.4] CZM_IMP   ||
    /**
     * Returns the total classified code lines contributing to the asymmetric score.
     *
     * # Arguments
     * - `self`: Reference to accumulated zone counters.
     *
     * # Returns
     * - Sum of all five [`ColumnZone`] line counts (`usize`).
     *
     * # Panics & Invariants
     * - Pure `const fn`, `O(1)`; sums realistic source line counts without heap allocation.
     *
     * # Diagnostic & DAR Codes
     * - `[E-CORE-0804 | Tryte5 243/0xF3 Halt | NULL:HALT]`: zero-total guard checked below.
     */                                                                                                              // | || [O.4] CZM_TD    ||
    #[must_use]                                                                                                      // | || [O.4] CZM_TM    ||
    pub const fn total(&self) -> usize {                                                                             // | || [O.4] CZM_TF    ||
        self.golden                                                                                                  // | || [O.4] CZM_T1    ||
            + self.risky_valid                                                                                       // | || [O.4] CZM_T2    ||
            + self.refactor_optimize                                                                                 // | || [O.4] CZM_T3    ||
            + self.gutter_cut                                                                                        // | || [O.4] CZM_T4    ||
            + self.hull_overflow                                                                                     // | || [O.4] CZM_T5    ||
    }                                                                                                                // | || [O.4] CZM_TE    ||
    /**
     * Records one [`ColumnZone`] line observation into the matching bucket.
     *
     * # Arguments
     * - `self`: Mutable telemetry accumulator.
     * - `zone`: Observed [`ColumnZone`] classification for a framed code row.
     *
     * # Returns
     * - `()` after incrementing the matching counter by `1`.
     *
     * # Panics & Invariants
     * - Never panics on realistic file sizes; `O(1)` exhaustive match over all 5 zones.
     *
     * # Diagnostic & DAR Codes
     * - `[E-CORE-0801 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: `HullOverflow` bucket.
     * - `[E-CORE-0802 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: `GutterCut` bucket.
     */                                                                                                              // | || [O.4] CZM_RD    ||
    pub fn record(&mut self, zone: ColumnZone) {                                                                     // | || [O.4] CZM_RF    ||
        match zone {                                                                                                 // | || [O.4] CZM_RM    ||
            ColumnZone::Golden => self.golden += 1,                                                                  // | || [O.4] CZM_R1    ||
            ColumnZone::RiskyValid => self.risky_valid += 1,                                                         // | || [O.4] CZM_R2    ||
            ColumnZone::RefactorOptimize => self.refactor_optimize += 1,                                             // | || [O.4] CZM_R3    ||
            ColumnZone::GutterCut => self.gutter_cut += 1,                                                           // | || [O.4] CZM_R4    ||
            ColumnZone::HullOverflow => self.hull_overflow += 1,                                                     // | || [O.4] CZM_R5    ||
        }                                                                                                            // | || [O.4] CZM_RME   ||
    }                                                                                                                // | || [O.4] CZM_RE    ||
    /**
     * Computes deterministic asymmetric integer gauge in `[-100, +100]` (`-1.00..+1.00` x100).
     *
     * # Arguments
     * - `self`: Accumulated [`ColumnZoneMetrics`] snapshot.
     *
     * # Returns
     * - Clamped signed score (`i8`) in `-100..=100`, or `0` when `total() == 0`.
     *
     * # Panics & Invariants
     * - Never panics; guards against division by zero and uses pure `i64` integer math.
     *
     * # Diagnostic & DAR Codes
     * - `[E-CORE-0801 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: weighted `-25` per line.
     * - `[E-CORE-0802 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: weighted `-15` per line.
     */                                                                                                              // | || [O.4] CZM_SD    ||
    #[must_use]                                                                                                      // | || [O.4] CZM_SM    ||
    pub const fn asymmetric_score_100(&self) -> i8 {                                                                 // | || [O.4] CZM_SF    ||
        let total = self.total();                                                                                    // | || [O.4] CZM_S0    ||
        if total == 0 { return 0; }                                                                                  // | || [O.4] CZM_S1    ||
        let raw = (self.golden as i64) * ZONE_WEIGHT_GOLDEN                                                          // | || [O.4] CZM_S2    ||
            + (self.risky_valid as i64) * ZONE_WEIGHT_RISKY                                                          // | || [O.4] CZM_S3    ||
            + (self.refactor_optimize as i64) * ZONE_WEIGHT_REFACTOR                                                 // | || [O.4] CZM_S4    ||
            + (self.gutter_cut as i64) * ZONE_WEIGHT_GUTTER_CUT                                                      // | || [O.4] CZM_S5    ||
            + (self.hull_overflow as i64) * ZONE_WEIGHT_OVERFLOW;                                                    // | || [O.4] CZM_S6    ||
        let scaled = (raw * 100) / (total as i64);                                                                   // | || [O.4] CZM_S7    ||
        if scaled > 100 { 100 } else if scaled < -100 { -100 } else { scaled as i8 }                               // ==| || [O.4] CZM_S8    ||
    }                                                                                                                // | || [O.4] CZM_SE    ||
    /**
     * Formats deterministic fixed-point asymmetric gauge string without floating point.
     *
     * # Arguments
     * - `self`: Accumulated [`ColumnZoneMetrics`] snapshot.
     *
     * # Returns
     * - Pure 7-bit ASCII summary `"{s:+}({sign}{whole}.{frac:02}) [G:.. R:.. F:.. C:.. O:..]"`.
     *
     * # Panics & Invariants
     * - Never panics; uses `i16::unsigned_abs` to avoid `i8::MIN` overflow hazards.
     *
     * # Diagnostic & DAR Codes
     * - `[E-CORE-0801..0802 | Tryte5 249/0xF9 TrapBounds]`: reflected via `C:` and `O:` counts.
     */                                                                                                              // | || [O.4] CZM_GD    ||
    #[must_use]                                                                                                      // | || [O.4] CZM_GM    ||
    pub fn format_gauge(&self) -> String {                                                                           // | || [O.4] CZM_GF    ||
        let s = self.asymmetric_score_100();                                                                         // | || [O.4] CZM_G0    ||
        let sign = if s < 0 { '-' } else { '+' };                                                                    // | || [O.4] CZM_G1    ||
        let abs = i16::from(s).unsigned_abs();                                                                       // | || [O.4] CZM_G2    ||
        let whole = abs / 100;                                                                                       // | || [O.4] CZM_G3    ||
        let frac = abs % 100;                                                                                        // | || [O.4] CZM_G4    ||
        format!(                                                                                                     // | || [O.4] CZM_G5    ||
            "{s:+}({sign}{whole}.{frac:02}) [G:{} R:{} F:{} C:{} O:{}]",                                             // | || [O.4] CZM_G6    ||
            self.golden,                                                                                             // | || [O.4] CZM_G7A   ||
            self.risky_valid,                                                                                        // | || [O.4] CZM_G7B   ||
            self.refactor_optimize,                                                                                  // | || [O.4] CZM_G7C   ||
            self.gutter_cut,                                                                                         // | || [O.4] CZM_G7D   ||
            self.hull_overflow,                                                                                      // | || [O.4] CZM_G7E   ||
        )                                                                                                            // | || [O.4] CZM_G8    ||
    }                                                                                                                // | || [O.4] CZM_GE    ||
}                                                                                                                    // | || [O.4] CZM_IMPE  ||
// || | ---[ O.4.2: Quad-State VaultStatus, 20B/16B PODs & Diagnostic Re-Exports ([STD]) ]----------------------------  | || [O.4.2] PODS    ||
// || | - - [ Group O.4.2.a: VaultStatus, VaultFlightCard (20B), VaultProofSheet (16B) & `E-CORE-0801..0804` ] - - - -  | || [GRP] O.4.2.a   ||
/**
 * Quad-state T4 outcome governing `common::vault` frame-geometry inspection.
 *
 * # Variants
 * - `Proceed (+1)`: line fits cleanly inside Option A `vault_cols` without cutting the gutter.
 * - `Await (0)`: optional line absent (`None`) resting calmly at `Tryte5 245`.
 * - `Rollback (-1)`: hull overflow, gutter cut, or missing/shifted pillar rail.
 * - `Halt (-2)`: downward seal or self-audit invariant tripped closed.
 *
 * # ABI & Memory Layout
 * - `#[repr(i8)]`, exact size `1` byte, alignment `1` (pinned in Block 4 `A.1`).
 *
 * # Invariants
 * - Discriminants match the universal Track 0 T4 lattice (`+1`, `0`, `-1`, `-2`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0801 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: hull width overflow.
 * - `[E-CORE-0802 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: active code cuts gutter.
 * - `[E-CORE-0803 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: missing/shifted pillar.
 * - `[E-CORE-0804 | Tryte5 243/0xF3 Halt | NULL:HALT]`: downward seal or self-audit trip.
 */                                                                                                                  // | || [O.4] DOC_VST   ||
#[repr(i8)]                                                                                                          // | || [O.4] VST_REPR  ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] VST_DRV   ||
pub enum VaultStatus {                                                                                               // | || [O.4] VST_DEF   ||
    /**
     * Vault or open-border line fits exact column bounds cleanly (`+1:PROCEED`).
     */                                                                                                              // | || [O.4] VST_D1    ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /**
     * Optional line absent resting calmly at standby (`0:AWAIT`).
     */                                                                                                              // | || [O.4] VST_D2    ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /**
     * Hull overflow (`0801`), gutter cut (`0802`), or bad pillar (`0803`) (`-1:ROLLBACK`).
     */                                                                                                              // | || [O.4] VST_D3    ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /**
     * Downward seal or self-audit invariant tripped fail-closed (`0804`, `NULL:HALT`).
     */                                                                                                              // | || [O.4] VST_D4    ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] VST_END   ||
/**
 * Fixed 20-byte `#[repr(C)]` zero-padding Flight Card POD emitted by Block 5 `C.1`.
 *
 * # Fields
 * - `rev`, `baton_mask`, `line_cols`: ABI rev (`5`), earned baton (`0x08`), line width bytes.
 * - `dar_code`, `zone_code`, `tryte5_trunk`: DAR subcode (`0 | 801..=804`), zone `0..=5`, tag.
 * - `macro_cpi`, `micro_si`, `is_sovereign`, `reserved`: dual-rail T4 verdicts, sov flag, pad.
 *
 * # ABI & Memory Layout
 * - `#[repr(C)]`, exact size `20` bytes, alignment `4`, zero hidden padding:
 *   `4 + 4 + 4 + 2 + 1 + 1 + 1 + 1 + 1 + 1 = 20` bytes (pinned statically in Block 4 `A.1`).
 *
 * # Invariants
 * - `baton_mask == VAULT_BATON_BIT` iff `macro_cpi == 1 && micro_si >= 0 && dar_code == 0`.
 * - `reserved` is always `0`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0801..0804 | Tryte5 243..251]`: carried in `dar_code` and `tryte5_trunk`.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct VaultFlightCard {                                                                                         // | || [O.4] FC_DEF    ||
    /**
     * Interface revision stamped by preflight (`VAULT_REV == 5`).
     */                                                                                                              // | || [O.4] FC_F1     ||
    pub rev: u32,                                                                                                    // | || [POD] REV       ||
    /**
     * Earned Rung-2D baton (`VAULT_BATON_BIT = 0x08`) when `>= 0:AWAIT`, else `0x00`.
     */                                                                                                              // | || [O.4] FC_F2     ||
    pub baton_mask: u32,                                                                                             // | || [POD] BATON     ||
    /**
     * Observed line width in bytes (`0` when absent).
     */                                                                                                              // | || [O.4] FC_F3     ||
    pub line_cols: u32,                                                                                              // | || [POD] COLS      ||
    /**
     * Module DAR subcode (`0` when clean, or `801..=804` matching `E-CORE-0801..0804`).
     */                                                                                                              // | || [O.4] FC_F4     ||
    pub dar_code: u16,                                                                                               // | || [POD] DAR_CODE  ||
    /**
     * Zone index (`0` unframed, `1` Golden, `2` Risky, `3` Refactor, `4` Gutter, `5` Over).
     */                                                                                                              // | || [O.4] FC_F5     ||
    pub zone_code: u8,                                                                                               // | || [POD] ZONE      ||
    /**
     * Active Track 0 Tryte5 sentinel trunk byte (`243..=255`).
     */                                                                                                              // | || [O.4] FC_F6     ||
    pub tryte5_trunk: u8,                                                                                            // | || [POD] TRYTE5    ||
    /**
     * Macro `CPI-` ground clarity (`+1` clear, `-2` tripwire).
     */                                                                                                              // | || [O.4] FC_F7     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /**
     * Micro `-SI` verdict (`+1/0/-1/-2` matching [`VaultStatus`]).
     */                                                                                                              // | || [O.4] FC_F8     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /**
     * Sovereign hull flag (`1` when line matches Sovereign vault or framed code row, else `0`).
     */                                                                                                              // | || [O.4] FC_F9     ||
    pub is_sovereign: u8,                                                                                            // | || [POD] SOV       ||
    /**
     * Explicit zero alignment pad byte locking exact 20-byte C-ABI size (`0`).
     */                                                                                                              // | || [O.4] FC_F10    ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Rung-2D Proof Sheet POD synthesized in Block 4 `A.5`.
 *
 * # Fields
 * - `earned_baton`, `criteria_mask`, `escalation_code`: baton word, 4-bit mask, DAR subcode.
 * - `sec1_verify..sec4_emerge`: individual Block 4 section verdicts (`+1/0/-1/-2`).
 * - `validity`, `soundness`, `t4_verdict`, `reserved`: monotone lattice summary and zero pad.
 *
 * # ABI & Memory Layout
 * - `#[repr(C)]`, exact size `16` bytes, alignment `4`, zero hidden padding:
 *   `4 + 2 + 2 + 8*1 = 16` bytes (pinned statically in Block 4 `A.1`).
 *
 * # Invariants
 * - `earned_baton == 0` whenever `validity <= 0` or `t4_verdict < 0`.
 * - `t4_verdict == min(sec1_verify, sec2_validate, sec3_triad, sec4_emerge)`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0801..0804 | Tryte5 243..251]`: surfaced in `escalation_code` on fault.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct VaultProofSheet {                                                                                         // | || [O.4] PS_DEF    ||
    /**
     * Earned Rung-2D baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
     */                                                                                                              // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /**
     * Four-bit pass mask across Sec 1..Sec 4 (`0x000F` when all 4 sections hold).
     */                                                                                                              // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /**
     * Zero when clean, else Rung-2D DAR subcode (`801`, `802`, `803`, or `804`).
     */                                                                                                              // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /**
     * Section 1 static caliper and downward baton verdict (`+1` or `-2`).
     */                                                                                                              // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /**
     * Section 2 non-destructive self-audit verdict (`+1` or `-2`).
     */                                                                                                              // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /**
     * Section 3 live vault-geometry verdict (`+1`, `0`, `-1`, or `-2`).
     */                                                                                                              // | || [O.4] PS_F6     ||
    pub sec3_triad: i8,                                                                                              // | || [POD] PS_S3     ||
    /**
     * Section 4 emergent readiness invariant verdict (`+1`, `0`, `-1`, or `-2`).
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
     * Explicit zero alignment tail locking exact 16-byte C-ABI size (`0`).
     */                                                                                                              // | || [O.4] PS_F11    ||
    pub reserved: u8,                                                                                                // | || [POD] PS_PAD    ||
}                                                                                                                  // ==| || [POD] END_PS    ||
/**
 * Re-exports the canonical Rung-2D `common::vault` diagnostic codes from Rung 1 `crate::error`.
 *
 * # Diagnostic & DAR Codes
 * - `DIAG_VAULT_HULL_OVERFLOW`: `[E-CORE-0801 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`
 * - `DIAG_VAULT_GUTTER_CUT`: `[E-CORE-0802 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`
 * - `DIAG_VAULT_BAD_PILLAR`: `[E-CORE-0803 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`
 * - `DIAG_VAULT_SELF_AUDIT`: `[E-CORE-0804 | Tryte5 243/0xF3 Halt | NULL:HALT]`
 */                                                                                                                  // | || [O.4] DOC_801   ||
pub use crate::error::{                                                                                              // | || [O.4] D801_1    ||
    DIAG_VAULT_BAD_PILLAR, DIAG_VAULT_GUTTER_CUT, DIAG_VAULT_HULL_OVERFLOW,                                          // | || [O.4] D801_2    ||
    DIAG_VAULT_SELF_AUDIT,                                                                                           // | || [O.4] D801_3    ||
};                                                                                                                 // ==| || [O.4] D804_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Keeps frame walls, column zones, and doc beams aligned across every OmniCode file.     : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Centralizes pillar math, `CodeRailMarker`, `ColumnZoneMetrics`, decor strippers, : || [O.5] INTERMED  ||
// ||   :   and tagged open-border scanners beneath `contracts.rs`, `core.rs`, `fmt/`, and all framework auditors.      : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-2D (`0x08`) leaf chaining Rung 1/2A/2C seals, providing   : || [O.5] ENGINE    ||
// ||   :   100% deterministic integer zone telemetry and 20B/16B PODs with zero floating-point arithmetic.             : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | repr_c=true | zero_unsafe=true                      : || [O.6] POSTURE   ||
// ||   : @intake_posture+ no_leak=true | audience=tri | schema_tier=standard | subsections=5 | groups=6                : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Vault, Rail & Open-Border Cogs            | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Hull & Decor | [B.2] Code Rails | [B.3] Open-Border & Eval | [B.4] WHY/Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION ]---------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] Hull & Decor      : Width/pillar math, banner/vault checks, Z-compact & decor strip| || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Rail & Zone Cogs  : `detect_framed_code_rail`, zone classifier & framed inspector. | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Open-Border/Eval  : `.adoc`/`.md` tag seams, `is_md_v2_seal_exempt_line` & eval.   | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate  : Zero-float, zero-panic vault geometry + honest `@body_contract`| || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Sovereign Hull Geometry, Block Banner & Metadata Decor Strippers | Z=0 HULL ]-----------------+ || [B.1] HULL      ||
// || | DOC: WHAT - Computes Option A/legacy pillar offsets, checks hulls/banners, matches `[Z:..]`, and strips decor.  | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Shared by `contracts.rs`, `core.rs`, `fmt/profiles.rs`, and `auditors/framework/metadata` cleanly.  | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Const column math paired with allocation-light prefix/suffix strippers over raw ASCII slices.       | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Pillar Math, Vault Line Predicates & Decor Strippers ([MIN/REQ]) ]--------------------------------- | || [B.1.1] HULL_FN ||
// || | - - [ Group B.1.1.a: Pillar Geometry, Banner Detection, Z-Compact & Relief-Decor Stripping ] - - - - - - - - -  | || [GRP] B.1.1.a   ||
/**
 * Returns `true` when `len` matches either Option A `vault_cols` (`143`) or `LEGACY_VAULT_COLS`.
 *
 * # Arguments
 * - `len`: Observed visible byte length of a framed vault line (excluding trailing LF).
 * - `vault_cols`: Active Sovereign vault width ceiling (normally [`SOVEREIGN_VAULT_COLS`]).
 *
 * # Returns
 * - `true` iff `len == vault_cols` or `len == LEGACY_VAULT_COLS` (`140`); otherwise `false`.
 *
 * # Panics & Invariants
 * - Never panics; pure `const fn`, `O(1)`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0801 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: unsupported hull line width.
 */                                                                                                                  // | || [B.1] DOC_SW    ||
#[must_use]                                                                                                          // | || [B.1] MU_SW     ||
pub const fn is_supported_vault_width(len: usize, vault_cols: usize) -> bool {                                       // | || [B.1] FN_SW     ||
    len == vault_cols || len == LEGACY_VAULT_COLS                                                                  // ==| || [B.1] SW_RET    ||
}                                                                                                                    // | || [B.1] FN_SWE    ||
/**
 * Returns the 0-based byte offset of the Sovereign Pillar (`122` for `143`, `119` for `140`).
 *
 * # Arguments
 * - `line_len`: Observed visible line length in bytes.
 *
 * # Returns
 * - Zero-based byte index (`usize`) of the two-pipe Sovereign Pillar (`122` for `143`, `119`
 *   for `140`, or `line_len.saturating_sub(21)` for custom widths).
 *
 * # Panics & Invariants
 * - Never panics; pure `const fn`, `O(1)` using saturating subtraction.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0803 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: pillar alignment offset.
 */                                                                                                                  // | || [B.1] DOC_PI    ||
#[must_use]                                                                                                          // | || [B.1] MU_PI     ||
pub const fn vault_pillar_idx_for_width(line_len: usize) -> usize {                                                  // | || [B.1] FN_PI     ||
    if line_len == SOVEREIGN_VAULT_COLS {                                                                            // | || [B.1] PI_143    ||
        122                                                                                                          // | || [B.1] PI_122    ||
    } else if line_len == LEGACY_VAULT_COLS {                                                                        // | || [B.1] PI_140    ||
        119                                                                                                          // | || [B.1] PI_119    ||
    } else {                                                                                                         // | || [B.1] PI_EL     ||
        line_len.saturating_sub(21)                                                                                // ==| || [B.1] PI_SUB    ||
    }                                                                                                                // | || [B.1] PI_END    ||
}                                                                                                                    // | || [B.1] FN_PIE    ||
/**
 * Returns the 0-based byte offset of the Inner Room right rail (`120` at `143`, `117` at `140`).
 *
 * # Arguments
 * - `line_len`: Observed visible vault line length in bytes.
 *
 * # Returns
 * - Zero-based byte offset (`pillar_idx.saturating_sub(2)`) of the inner right rail.
 *
 * # Panics & Invariants
 * - Never panics; pure `const fn`, `O(1)`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0803 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: inner-room rail alignment.
 */                                                                                                                  // | || [B.1] DOC_RR    ||
#[must_use]                                                                                                          // | || [B.1] MU_RR     ||
pub const fn vault_room_right_idx_for_width(line_len: usize) -> usize {                                              // | || [B.1] FN_RR     ||
    vault_pillar_idx_for_width(line_len).saturating_sub(2)                                                         // ==| || [B.1] RR_RET    ||
}                                                                                                                    // | || [B.1] FN_RRE    ||
/**
 * Returns `true` when `line` opens a structural block banner beginning with `marker`.
 *
 * Strips leading comment/vault markers (`///`, `//!`, `//`, C block opener, `<!--`, `*`, `#`, `|`)
 * and tagged open-border wrappers (`===[ ... ]===`) so quoted strings never pose as headers.
 *
 * # Arguments
 * - `line`: Raw source or documentation line slice to inspect.
 * - `marker`: Expected structural banner prefix (e.g., `"BLOCK 1:"`, `"BLOCK 2:"`).
 *
 * # Returns
 * - `true` when the stripped inner heading begins with `marker`; otherwise `false`.
 *
 * # Panics & Invariants
 * - Never panics; zero heap allocation, monotonically shrinks `s` in the strip loop.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0804 | Tryte5 243/0xF3 Halt | NULL:HALT]`: banner detection checked in self-audit.
 */                                                                                                                  // | || [B.1] DOC_BB    ||
#[must_use]                                                                                                          // | || [B.1] MU_BB     ||
pub fn is_block_banner_line(line: &str, marker: &str) -> bool {                                                      // | || [B.1] FN_BB     ||
    let mut s = line.trim();                                                                                         // | || [B.1] BB_S      ||
    loop {                                                                                                           // | || [B.1] BB_LP     ||
        let slash_stripped = if s.starts_with("//") {                                                                // | || [B.1] BB_SL1    ||
            s.trim_start_matches('/').trim_start_matches('!')                                                        // | || [B.1] BB_SL2    ||
        } else {                                                                                                     // | || [B.1] BB_SL3    ||
            s                                                                                                        // | || [B.1] BB_SL4    ||
        };                                                                                                           // | || [B.1] BB_SLE    ||
        let next = slash_stripped                                                                                    // | || [B.1] BB_N1     ||
            .trim_start_matches("<!--")                                                                              // | || [B.1] BB_N2     ||
            .trim_start_matches("/*")                                                                                // | || [B.1] BB_N3     ||
            .trim_start_matches('*')                                                                                 // | || [B.1] BB_N4     ||
            .trim_start_matches(';')                                                                                 // | || [B.1] BB_N4B    ||
            .trim_start_matches('#')                                                                                 // | || [B.1] BB_N5     ||
            .trim_start_matches('|')                                                                                 // | || [B.1] BB_N6     ||
            .trim_start();                                                                                           // | || [B.1] BB_N7     ||
        if next.len() == s.len() { break; }                                                                          // | || [B.1] BB_BRK    ||
        s = next;                                                                                                    // | || [B.1] BB_SET    ||
    }                                                                                                                // | || [B.1] BB_LPE    ||
    if let Some(after_eq) = s.strip_prefix("===[") && after_eq.contains("]===") {                                    // | || [B.1] BB_OB     ||
        s = after_eq.trim_start();                                                                                   // | || [B.1] BB_OB1    ||
    }                                                                                                                // | || [B.1] BB_OBE    ||
    s.starts_with(marker)                                                                                          // ==| || [B.1] BB_RET    ||
}                                                                                                                    // | || [B.1] FN_BBE    ||
/**
 * Strips optional language comment leaders (`///`, `//!`, `//`, `#`, C block opener) cleanly to
 * Sovereign Vellum Vault border geometry (`+===...`, double-pipe walls, inner `|` rails).
 *
 * # Arguments
 * - `line`: Raw line slice from any supported language or schema family.
 *
 * # Returns
 * - Borrowed `&str` trimmed past at most one leading comment prefix and subsequent whitespace.
 *
 * # Panics & Invariants
 * - Never panics; zero heap allocation, `O(line.len())`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0803 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: feeds vault geometry checks.
 */                                                                                                                  // | || [B.1] DOC_SPX   ||
#[must_use]                                                                                                          // | || [B.1] MU_SPX    ||
pub fn strip_vault_comment_prefix(line: &str) -> &str {                                                              // | || [B.1] FN_SPX    ||
    let mut s = line.trim_start();                                                                                   // | || [B.1] SPX_S     ||
    for pfx in ["///", "//!", "//", ";;;", ";;", ";", "#", "/*"] {                                                   // | || [B.1] SPX_LP    ||
        if let Some(rest) = s.strip_prefix(pfx) {                                                                    // | || [B.1] SPX_IF    ||
            s = rest.trim_start();                                                                                   // | || [B.1] SPX_SET   ||
            if pfx == "/*" && let Some(inner) = s.trim_end().strip_suffix("*/") {                                    // | || [B.1] SPX_CB0   ||
                s = inner.trim_end();                                                                                // | || [B.1] SPX_CB1   ||
            }                                                                                                        // | || [B.1] SPX_CBE   ||
            break;                                                                                                   // | || [B.1] SPX_BRK   ||
        }                                                                                                            // | || [B.1] SPX_IFE   ||
    }                                                                                                                // | || [B.1] SPX_LPE   ||
    s                                                                                                              // ==| || [B.1] SPX_RET   ||
}                                                                                                                    // | || [B.1] FN_SPXE   ||
/**
 * Returns `true` when `line` is a bordered Sovereign Vellum Vault line fitting within `vault_cols`.
 *
 * # Arguments
 * - `line`: Raw line slice to classify as a framed vault wall or cap.
 * - `vault_cols`: Maximum permitted framed width (typically `143`).
 *
 * # Returns
 * - `true` when `line.len() <= vault_cols` and its stripped body carries matching `+===..+`,
 *   `+==[..+`, `+---..+`, double-pipe, or single-pipe outer borders; otherwise `false`.
 *
 * # Panics & Invariants
 * - Never panics; zero heap allocation.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0801 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: returns `false` on overflow.
 */                                                                                                                  // | || [B.1] DOC_SVL   ||
#[must_use]                                                                                                          // | || [B.1] MU_SVL    ||
pub fn is_sovereign_vault_line(line: &str, vault_cols: usize) -> bool {                                              // | || [B.1] FN_SVL    ||
    if line.len() > vault_cols { return false; }                                                                     // | || [B.1] SVL_LEN   ||
    let body = strip_vault_comment_prefix(line);                                                                     // | || [B.1] SVL_B     ||
    (body.starts_with("+===") && body.ends_with('+'))                                                                // | || [B.1] SVL_C1    ||
        || (body.starts_with("+==[") && body.ends_with('+'))                                                         // | || [B.1] SVL_C2    ||
        || (body.starts_with("+---") && body.ends_with('+'))                                                         // | || [B.1] SVL_C3    ||
        || (body.starts_with("||") && body.ends_with("||"))                                                          // | || [B.1] SVL_C4    ||
        || (body.starts_with('|') && body.ends_with('|'))                                                          // ==| || [B.1] SVL_C5    ||
}                                                                                                                    // | || [B.1] FN_SVLE   ||
/**
 * Returns `true` when `line` is a wide Sovereign hull cap (`+===...===+`) exceeding `max_cols`.
 *
 * # Arguments
 * - `line`: Raw line slice inspected for a Sovereign outer hull cap.
 * - `max_cols`: Standard prose/code ceiling (typically `100`).
 * - `vault_cols`: Sovereign framed hull width ceiling (typically `143`).
 *
 * # Returns
 * - `true` iff `max_cols < line.len() <= vault_cols` and the stripped body is a `+===...===+`
 *   hull cap wider than `max_cols`; otherwise `false`.
 *
 * # Panics & Invariants
 * - Never panics; zero heap allocation.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0801 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: rejects caps `> vault_cols`.
 */                                                                                                                  // | || [B.1] DOC_SWC   ||
#[must_use]                                                                                                          // | || [B.1] MU_SWC    ||
pub fn is_sovereign_wide_cap(line: &str, max_cols: usize, vault_cols: usize) -> bool {                               // | || [B.1] FN_SWC    ||
    let b = strip_vault_comment_prefix(line);                                                                        // | || [B.1] SWC_B     ||
    line.len() <= vault_cols                                                                                         // | || [B.1] SWC_C1    ||
        && line.len() > max_cols                                                                                     // | || [B.1] SWC_C2    ||
        && b.starts_with("+===")                                                                                     // | || [B.1] SWC_C3    ||
        && b.ends_with('+')                                                                                          // | || [B.1] SWC_C4    ||
        && b.len() > max_cols                                                                                      // ==| || [B.1] SWC_C5    ||
}                                                                                                                    // | || [B.1] FN_SWCE   ||
/**
 * Checks compact bracketed gutter elevation tokens like `[Z:+1]` alongside `Z=+1`.
 *
 * # Arguments
 * - `line`: Raw line slice inspected for a bracketed Z-elevation tag.
 * - `z_marker`: Canonical elevation marker using `=` (e.g., `"Z=+1"`, `"Z=0"`, `"Z=-1"`).
 *
 * # Returns
 * - `true` when `line` contains `[<z_marker with '=' replaced by ':'>]`; otherwise `false`.
 *
 * # Panics & Invariants
 * - Never panics; allocates one small formatted bracket token.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0804 | Tryte5 243/0xF3 Halt | NULL:HALT]`: elevation token check verified in audit.
 */                                                                                                                  // | || [B.1] DOC_ZC    ||
#[must_use]                                                                                                          // | || [B.1] MU_ZC     ||
pub fn contains_z_compact(line: &str, z_marker: &str) -> bool {                                                      // | || [B.1] FN_ZC     ||
    let bracketed = format!("[{}]", z_marker.replace('=', ":"));                                                     // | || [B.1] ZC_FMT    ||
    line.contains(&bracketed)                                                                                      // ==| || [B.1] ZC_RET    ||
}                                                                                                                    // | || [B.1] FN_ZCE    ||
/**
 * Strips language comment leaders, right-hand Outer Gutter after the pillar, and concentric
 * Vault wall characters (`|`, `:`) to expose clean text inside any relief chamber.
 *
 * # Arguments
 * - `line`: Raw line slice from a Sovereign vault chamber (Z=+1, Z=0, or Z=-1).
 * - `vault_cols`: Active Sovereign vault hull width (`143`).
 *
 * # Returns
 * - Owned `String` containing trimmed inner payload text free of comment and wall decor.
 *
 * # Panics & Invariants
 * - Never panics; guards all slice indices with `.get(...)` and monotonically trims walls.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0803 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: handles missing pillar cleanly.
 */                                                                                                                  // | || [B.1] DOC_SMD   ||
#[must_use]                                                                                                          // | || [B.1] MU_SMD    ||
pub fn strip_metadata_line_decor(line: &str, vault_cols: usize) -> String {                                          // | || [B.1] FN_SMD    ||
    let body = strip_vault_comment_prefix(line);                                                                     // | || [B.1] SMD_B     ||
    let left_court = if is_supported_vault_width(line.len(), vault_cols) {                                           // | || [B.1] SMD_W0    ||
        let is_cblock = line.trim_start().starts_with("/*") && line.trim_end().ends_with("*/");                      // | || [B.1] SMD_CB    ||
        let p = if is_cblock {                                                                                       // | || [B.1] SMD_P0    ||
            vault_pillar_idx_for_width(line.len()).saturating_sub(3)                                                 // | || [B.1] SMD_P1    ||
        } else {                                                                                                     // | || [B.1] SMD_P2    ||
            vault_pillar_idx_for_width(line.len())                                                                   // | || [B.1] SMD_P     ||
        };                                                                                                           // | || [B.1] SMD_PE0   ||
        if let Some(pillar) = line.get(p..p + 2) && (pillar == "||" || pillar == "+=") {                             // | || [B.1] SMD_PC    ||
            strip_vault_comment_prefix(&line[..p])                                                                   // | || [B.1] SMD_PL    ||
        } else {                                                                                                     // | || [B.1] SMD_PE    ||
            body                                                                                                     // | || [B.1] SMD_PB    ||
        }                                                                                                            // | || [B.1] SMD_PCE   ||
    } else if body.ends_with("||")                                                                                   // | || [B.1] SMD_F0    ||
        && (body.starts_with("||") || body.starts_with('|') || line.contains("| ||"))                                // | || [B.1] SMD_F1    ||
        && body.len() > 75                                                                                           // | || [B.1] SMD_F2    ||
    {                                                                                                                // | || [B.1] SMD_F3    ||
        let prefix = &body[..body.len() - 2];                                                                        // | || [B.1] SMD_F4    ||
        if let Some(rel) = prefix.rfind("||") && rel >= 70 {                                                         // | || [B.1] SMD_F5    ||
            prefix[..rel].trim_end()                                                                                 // | || [B.1] SMD_F6    ||
        } else {                                                                                                     // | || [B.1] SMD_F7    ||
            body                                                                                                     // | || [B.1] SMD_F8    ||
        }                                                                                                            // | || [B.1] SMD_F9    ||
    } else {                                                                                                         // | || [B.1] SMD_EL    ||
        body                                                                                                         // | || [B.1] SMD_ELB   ||
    };                                                                                                               // | || [B.1] SMD_WE    ||
    let mut s = left_court.trim();                                                                                   // | || [B.1] SMD_S0    ||
    loop {                                                                                                           // | || [B.1] SMD_LP    ||
        let before = s;                                                                                              // | || [B.1] SMD_BEF   ||
        s = s.trim_start_matches('|').trim_start_matches(':').trim_start();                                          // | || [B.1] SMD_L     ||
        s = s.trim_end_matches('|').trim_end_matches(':').trim_end();                                                // | || [B.1] SMD_R     ||
        if s.len() == before.len() { break; }                                                                        // | || [B.1] SMD_BRK   ||
    }                                                                                                                // | || [B.1] SMD_LPE   ||
    s.to_string()                                                                                                  // ==| || [B.1] SMD_RET   ||
}                                                                                                                    // | || [B.1] FN_SMDE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Framed Active-Code Rail & Column-Zone Inspection Cogs | Z=0 RAIL_ZONES ]--------------------+ || [B.2] RAILS     ||
// || | DOC: WHAT - Splits Option A code rails, classifies 5 column zones, and validates framed code rows cleanly.      | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Powers both `core.rs` hygiene passes and `fmt/zones.rs` telemetry with one authoritative classifier.| || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Searches 7 rail tokens from right to left and compares active length against `pillar_idx` ceilings. | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Framed Code Rail Splitter & Zone Inspector ([MIN/REQ]) ]------------------------------------------- | || [B.2.1] RAIL_FN ||
// || | - - [ Group B.2.1.a: `detect_framed_code_rail`, `classify_framed_code_zone` & `inspect_framed_code_line` ] - -  | || [GRP] B.2.1.a   ||
/**
 * Splits a framed line into `(active_code_prefix, CodeRailMarker, right_gutter_label)`.
 *
 * # Arguments
 * - `line`: Raw source or schema line inspected for an Option A right-hand rail marker.
 *
 * # Returns
 * - `Some((prefix, marker, gutter))` when a recognized [`CodeRailMarker`] separates `prefix`
 *   from a single right-gutter hotlink slot ending in double-pipe walls; otherwise `None`.
 *
 * # Panics & Invariants
 * - Never panics; zero heap allocation, searches rail markers right-to-left deterministically.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0803 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: missing or malformed rail.
 */                                                                                                                  // | || [B.2] DOC_DFR   ||
#[must_use]                                                                                                          // | || [B.2] MU_DFR    ||
pub fn detect_framed_code_rail(line: &str) -> Option<(&str, CodeRailMarker, &str)> {                                 // | || [B.2] FN_DFR    ||
    const MARKERS: [CodeRailMarker; 12] = [                                                                          // | || [B.2] DFR_M0    ||
        CodeRailMarker::SlashPin2,                                                                                   // | || [B.2] DFR_M1    ||
        CodeRailMarker::SlashPin1,                                                                                   // | || [B.2] DFR_M2    ||
        CodeRailMarker::SlashStd,                                                                                    // | || [B.2] DFR_M3    ||
        CodeRailMarker::HashPin2,                                                                                    // | || [B.2] DFR_M4    ||
        CodeRailMarker::HashPin1,                                                                                    // | || [B.2] DFR_M5    ||
        CodeRailMarker::HashStd,                                                                                     // | || [B.2] DFR_M6    ||
        CodeRailMarker::SemiPin2,                                                                                    // | || [B.2] DFR_M7    ||
        CodeRailMarker::SemiPin1,                                                                                    // | || [B.2] DFR_M8    ||
        CodeRailMarker::SemiStd,                                                                                     // | || [B.2] DFR_M9    ||
        CodeRailMarker::CBlockPin2,                                                                                  // | || [B.2] DFR_M10   ||
        CodeRailMarker::CBlockPin1,                                                                                  // | || [B.2] DFR_M11   ||
        CodeRailMarker::CBlockStd,                                                                                   // | || [B.2] DFR_M12   ||
    ];                                                                                                               // | || [B.2] DFR_ME    ||
    for marker in MARKERS {                                                                                          // | || [B.2] DFR_LP    ||
        let tok = marker.as_str();                                                                                   // | || [B.2] DFR_TOK   ||
        if let Some(pos) = line.rfind(tok) {                                                                         // | || [B.2] DFR_POS   ||
            let tail = &line[pos + tok.len()..];                                                                     // | || [B.2] DFR_TL    ||
            if let Some(gutter) = tail.strip_suffix(marker.closing_wall())                                           // | || [B.2] DFR_GUT   ||
                && !gutter.contains("||")                                                                            // | || [B.2] DFR_GUT2  ||
            {                                                                                                        // | || [B.2] DFR_GUT3  ||
                return Some((&line[..pos], marker, gutter));                                                       // ==| || [B.2] DFR_RET   ||
            }                                                                                                        // | || [B.2] DFR_GUTE  ||
        }                                                                                                            // | || [B.2] DFR_POSE  ||
    }                                                                                                                // | || [B.2] DFR_LPE   ||
    if line.starts_with('|') && !line.starts_with("||") {                                                            // | || [B.2] DFR_FP0   ||
        let tok = CodeRailMarker::FramePipe.as_str();                                                                // | || [B.2] DFR_FP1   ||
        if let Some(pos) = line.rfind(tok) {                                                                         // | || [B.2] DFR_FP2   ||
            let tail = &line[pos + tok.len()..];                                                                     // | || [B.2] DFR_FP3   ||
            if let Some(gutter) = tail.strip_suffix("||") && !gutter.contains("||") {                                // | || [B.2] DFR_FP4   ||
                return Some((&line[..pos], CodeRailMarker::FramePipe, gutter));                                      // | || [B.2] DFR_FP5   ||
            }                                                                                                        // | || [B.2] DFR_FP6   ||
        }                                                                                                            // | || [B.2] DFR_FP7   ||
    }                                                                                                                // | || [B.2] DFR_FPE   ||
    None                                                                                                             // | || [B.2] DFR_NO    ||
}                                                                                                                    // | || [B.2] FN_DFRE   ||
/**
 * Classifies an active code line length into one of the five Option A [`ColumnZone`] bands.
 *
 * # Arguments
 * - `active_code_len`: Trimmed byte length of active code preceding the rail marker.
 * - `total_line_len`: Full visible byte length of the framed row.
 * - `marker`: Detected [`CodeRailMarker`] determining maximum safe code columns.
 * - `vault_cols`: Canonical Option A hull width (`143`).
 *
 * # Returns
 * - [`ColumnZone`] variant (`Golden`, `RiskyValid`, `RefactorOptimize`, `GutterCut`, or
 *   `HullOverflow`).
 *
 * # Panics & Invariants
 * - Never panics; pure `O(1)` integer boundary classification.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0801 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: `ColumnZone::HullOverflow`.
 * - `[E-CORE-0802 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: `ColumnZone::GutterCut`.
 */                                                                                                                  // | || [B.2] DOC_CFZ   ||
#[must_use]                                                                                                          // | || [B.2] MU_CFZ    ||
pub fn classify_framed_code_zone(                                                                                    // | || [B.2] FN_CFZ    ||
    active_code_len: usize,                                                                                          // | || [B.2] CFZ_A1    ||
    total_line_len: usize,                                                                                           // | || [B.2] CFZ_A2    ||
    marker: CodeRailMarker,                                                                                          // | || [B.2] CFZ_A3    ||
    vault_cols: usize,                                                                                               // | || [B.2] CFZ_A4    ||
) -> ColumnZone {                                                                                                    // | || [B.2] CFZ_SIG   ||
    if total_line_len > vault_cols { return ColumnZone::HullOverflow; }                                              // | || [B.2] CFZ_OVF   ||
    let width = if is_supported_vault_width(total_line_len, vault_cols) {                                            // | || [B.2] CFZ_W0    ||
        total_line_len                                                                                               // | || [B.2] CFZ_W1    ||
    } else {                                                                                                         // | || [B.2] CFZ_W2    ||
        vault_cols                                                                                                   // | || [B.2] CFZ_W3    ||
    };                                                                                                               // | || [B.2] CFZ_WE    ||
    let p = if marker.closing_wall() == "|| */" {                                                                    // | || [B.2] CFZ_P0    ||
        vault_pillar_idx_for_width(width).saturating_sub(3)                                                          // | || [B.2] CFZ_P1    ||
    } else {                                                                                                         // | || [B.2] CFZ_P2    ||
        vault_pillar_idx_for_width(width)                                                                            // | || [B.2] CFZ_P3    ||
    };                                                                                                               // | || [B.2] CFZ_PE    ||
    let max_code = marker.max_code_cols_for_pillar(p);                                                               // | || [B.2] CFZ_MAX   ||
    if active_code_len > max_code {                                                                                  // | || [B.2] CFZ_GUT   ||
        ColumnZone::GutterCut                                                                                        // | || [B.2] CFZ_GC    ||
    } else if active_code_len > CODE_RISKY_MAX_COLS {                                                                // | || [B.2] CFZ_REF   ||
        ColumnZone::RefactorOptimize                                                                                 // | || [B.2] CFZ_RO    ||
    } else if active_code_len > CODE_GOLDEN_COLS {                                                                   // | || [B.2] CFZ_RSK   ||
        ColumnZone::RiskyValid                                                                                       // | || [B.2] CFZ_RV    ||
    } else {                                                                                                         // | || [B.2] CFZ_GLD   ||
        ColumnZone::Golden                                                                                         // ==| || [B.2] CFZ_G     ||
    }                                                                                                                // | || [B.2] CFZ_END   ||
}                                                                                                                    // | || [B.2] FN_CFZE   ||
/**
 * Inspects an Option A framed active code line returning `(zone, marker, active_len, max_code)`.
 *
 * # Arguments
 * - `line`: Candidate Option A (`143`) or legacy (`140`) framed code line.
 * - `vault_cols`: Canonical Sovereign hull width (`143`).
 *
 * # Returns
 * - `Some((zone, marker, active_len, max_code))` when `line` matches a supported vault width,
 *   carries an aligned pillar and closing border, and parses a [`CodeRailMarker`]; else `None`.
 *
 * # Panics & Invariants
 * - Never panics; zero heap allocation, guards `line.len() >= 121` before pillar indexing.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0802 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: `zone == GutterCut`.
 * - `[E-CORE-0803 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: `None` on shifted pillar.
 */                                                                                                                  // | || [B.2] DOC_IFL   ||
#[must_use]                                                                                                          // | || [B.2] MU_IFL    ||
pub fn inspect_framed_code_line(                                                                                     // | || [B.2] FN_IFL    ||
    line: &str,                                                                                                      // | || [B.2] IFL_A1    ||
    vault_cols: usize,                                                                                               // | || [B.2] IFL_A2    ||
) -> Option<(ColumnZone, CodeRailMarker, usize, usize)> {                                                            // | || [B.2] IFL_SIG   ||
    if !is_supported_vault_width(line.len(), vault_cols) || line.len() < 121 { return None; }                        // | || [B.2] IFL_G     ||
    let (left, marker, _) = detect_framed_code_rail(line)?;                                                          // | || [B.2] IFL_DF    ||
    let p = if marker.closing_wall() == "|| */" {                                                                    // | || [B.2] IFL_P0    ||
        vault_pillar_idx_for_width(line.len()).saturating_sub(3)                                                     // | || [B.2] IFL_P1    ||
    } else {                                                                                                         // | || [B.2] IFL_P2A   ||
        vault_pillar_idx_for_width(line.len())                                                                       // | || [B.2] IFL_P     ||
    };                                                                                                               // | || [B.2] IFL_PE    ||
    if line.as_bytes().get(p..p + 2) != Some(b"||") || !line.ends_with(marker.closing_wall()) {                      // | || [B.2] IFL_P2B   ||
        return None;                                                                                                 // | || [B.2] IFL_P2    ||
    }                                                                                                                // | || [B.2] IFL_P2E   ||
    let active_len = left.trim_end().len();                                                                          // | || [B.2] IFL_AL    ||
    let max_code = marker.max_code_cols_for_pillar(p);                                                               // | || [B.2] IFL_MC    ||
    let zone = classify_framed_code_zone(active_len, line.len(), marker, vault_cols);                                // | || [B.2] IFL_ZN    ||
    Some((zone, marker, active_len, max_code))                                                                     // ==| || [B.2] IFL_RET   ||
}                                                                                                                    // | || [B.2] FN_IFLE   ||
/**
 * Returns `true` when `line` is a valid Option A (`143`) or legacy (`140`) framed code row
 * whose active code payload does not exceed `max_cols.min(max_code)`.
 *
 * # Arguments
 * - `line`: Candidate framed active code line.
 * - `max_cols`: Active-code column budget (normally `100`).
 * - `vault_cols`: Canonical Sovereign hull width (`143`).
 *
 * # Returns
 * - `true` when [`inspect_framed_code_line`] succeeds and `active_len <= max_cols.min(max_code)`;
 *   otherwise `false`.
 *
 * # Panics & Invariants
 * - Never panics; zero heap allocation.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0802 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: active code exceeds budget.
 */                                                                                                                  // | || [B.2] DOC_SFCL  ||
#[must_use]                                                                                                          // | || [B.2] MU_SFCL   ||
pub fn is_sovereign_framed_code_line(line: &str, max_cols: usize, vault_cols: usize) -> bool {                       // | || [B.2] FN_SFCL   ||
    let Some((_, _, active_len, max_code)) = inspect_framed_code_line(line, vault_cols) else {                       // | || [B.2] SFCL_I    ||
        return false;                                                                                                // | || [B.2] SFCL_NO   ||
    };                                                                                                               // | || [B.2] SFCL_IE   ||
    active_len <= max_cols.min(max_code)                                                                           // ==| || [B.2] SFCL_RET  ||
}                                                                                                                    // | || [B.2] FN_SFCLE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Open-Border `.adoc`/`.md` Seam Scanners, V2-Seal Exemption & Evaluator | Z=0 OPEN_BORDER ]----+ || [B.3] OPENBDR   ||
// || | DOC: WHAT - Parses `tag::[]`/`end::[]` beams, checks Markdown V2 seal exemptions & evaluates line geometry.     | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives `.adoc`, `.md`, `core.rs`, and `fmt/` exact open-border & Markdown seal-width parity.         | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Byte-exact prefix/suffix checks plus `eval_vault_line_status` mapping directly onto `0801..0803`.   | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Open-Border Tag/Beam Predicates, V2-Seal Exemption & Evaluator ([STD]) ]--------------------------- | || [B.3.1] OB_FN   ||
// || | - - [ Group B.3.1.a: `extract_open_border_tag`, `.adoc`/`.md` Beams & `is_md_v2_seal_exempt_line` ] - - - - -   | || [GRP] B.3.1.a   ||
/**
 * Extracts `(tag_name, is_open)` from a tagged open-border `.adoc` or `.md` seam line.
 *
 * # Arguments
 * - `line`: Raw line slice from an open-border AsciiDoc or Markdown document.
 *
 * # Returns
 * - `Some((tag_name, true))` for `tag::<name>[]`, `Some((tag_name, false))` for `end::<name>[]`
 *   (with optional trailing ` -->`), or `None` when absent or containing illegal tag chars.
 *
 * # Panics & Invariants
 * - Never panics; zero heap allocation, enforces `[A-Za-z0-9_-]` tag names.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0804 | Tryte5 243/0xF3 Halt | NULL:HALT]`: tag extraction verified in self-audit.
 */                                                                                                                  // | || [B.3] DOC_EOB   ||
#[must_use]                                                                                                          // | || [B.3] MU_EOB    ||
pub fn extract_open_border_tag(line: &str) -> Option<(&str, bool)> {                                                 // | || [B.3] FN_EOB    ||
    let core = line.strip_suffix(" -->").unwrap_or(line);                                                            // | || [B.3] EOB_C     ||
    let rest = core.strip_suffix("[]")?;                                                                             // | || [B.3] EOB_R     ||
    for (marker, is_open) in [(" tag::", true), (" end::", false)] {                                                 // | || [B.3] EOB_LP    ||
        if let Some(pos) = rest.rfind(marker) {                                                                      // | || [B.3] EOB_POS   ||
            let name = &rest[pos + marker.len()..];                                                                  // | || [B.3] EOB_NM    ||
            if !name.is_empty()                                                                                      // | || [B.3] EOB_OK1   ||
                && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')                         // | || [B.3] EOB_OK2   ||
            {                                                                                                        // | || [B.3] EOB_OK3   ||
                return Some((name, is_open));                                                                      // ==| || [B.3] EOB_RET   ||
            }                                                                                                        // | || [B.3] EOB_OKE   ||
        }                                                                                                            // | || [B.3] EOB_POSE  ||
    }                                                                                                                // | || [B.3] EOB_LPE   ||
    None                                                                                                             // | || [B.3] EOB_NO    ||
}                                                                                                                    // | || [B.3] FN_EOBE   ||
/**
 * Returns `true` when `line` opens a tagged open-border `.adoc` Block ceiling at `ceiling_cols`.
 *
 * # Arguments
 * - `line`: Raw AsciiDoc line slice.
 * - `ceiling_cols`: Exact expected beam width (normally `100`).
 *
 * # Returns
 * - `true` iff `line.len() == ceiling_cols`, starts with `"// ==="`, and holds an open tag.
 *
 * # Panics & Invariants
 * - Never panics; zero heap allocation.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0801 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: beam length != `ceiling_cols`.
 */                                                                                                                  // | || [B.3] DOC_AO    ||
#[must_use]                                                                                                          // | || [B.3] MU_AO     ||
pub fn is_tagged_open_border_adoc_open(line: &str, ceiling_cols: usize) -> bool {                                    // | || [B.3] FN_AO     ||
    line.len() == ceiling_cols                                                                                       // | || [B.3] AO_C1     ||
        && line.starts_with("// ===")                                                                                // | || [B.3] AO_C2     ||
        && matches!(extract_open_border_tag(line), Some((_, true)))                                                // ==| || [B.3] AO_C3     ||
}                                                                                                                    // | || [B.3] FN_AOE    ||
/**
 * Returns `true` when `line` closes a tagged open-border `.adoc` Block floor at `ceiling_cols`.
 *
 * # Arguments
 * - `line`: Raw AsciiDoc line slice.
 * - `ceiling_cols`: Exact expected beam width (normally `100`).
 *
 * # Returns
 * - `true` iff `line.len() == ceiling_cols`, starts with `"// ==="`, and holds a closing tag.
 *
 * # Panics & Invariants
 * - Never panics; zero heap allocation.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0801 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: floor length != `ceiling_cols`.
 */                                                                                                                  // | || [B.3] DOC_AC    ||
#[must_use]                                                                                                          // | || [B.3] MU_AC     ||
pub fn is_tagged_open_border_adoc_close(line: &str, ceiling_cols: usize) -> bool {                                   // | || [B.3] FN_AC     ||
    line.len() == ceiling_cols                                                                                       // | || [B.3] AC_C1     ||
        && line.starts_with("// ===")                                                                                // | || [B.3] AC_C2     ||
        && matches!(extract_open_border_tag(line), Some((_, false)))                                               // ==| || [B.3] AC_C3     ||
}                                                                                                                    // | || [B.3] FN_ACE    ||
/**
 * Returns `true` when `line` is any exact-width tagged open-border `.adoc` Block/Room seam.
 *
 * # Arguments
 * - `line`: Raw AsciiDoc line slice.
 * - `ceiling_cols`: Exact expected beam width (normally `100`).
 *
 * # Returns
 * - `true` iff `line.len() == ceiling_cols`, starts with `"// ==="` or `"// ---"`, and carries
 *   a valid `tag::[]` or `end::[]` seam marker.
 *
 * # Panics & Invariants
 * - Never panics; zero heap allocation.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0801 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: seam width != `ceiling_cols`.
 */                                                                                                                  // | || [B.3] DOC_AS    ||
#[must_use]                                                                                                          // | || [B.3] MU_AS     ||
pub fn is_tagged_open_border_adoc_seam(line: &str, ceiling_cols: usize) -> bool {                                    // | || [B.3] FN_AS     ||
    line.len() == ceiling_cols                                                                                       // | || [B.3] AS_C1     ||
        && (line.starts_with("// ===") || line.starts_with("// ---"))                                                // | || [B.3] AS_C2     ||
        && extract_open_border_tag(line).is_some()                                                                 // ==| || [B.3] AS_C3     ||
}                                                                                                                    // | || [B.3] FN_ASE    ||
/**
 * Returns `true` when `line` opens a tagged open-border `.md` Block ceiling at `ceiling_cols`.
 *
 * # Arguments
 * - `line`: Raw Markdown line slice.
 * - `ceiling_cols`: Exact expected beam width (normally `100`).
 *
 * # Returns
 * - `true` iff `line` spans `ceiling_cols`, wraps `"<!-- ==="` .. `"[] -->"`, and opens a tag.
 *
 * # Panics & Invariants
 * - Never panics; zero heap allocation.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0801 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: `.md` ceiling width mismatch.
 */                                                                                                                  // | || [B.3] DOC_MO    ||
#[must_use]                                                                                                          // | || [B.3] MU_MO     ||
pub fn is_tagged_open_border_md_open(line: &str, ceiling_cols: usize) -> bool {                                      // | || [B.3] FN_MO     ||
    line.len() == ceiling_cols                                                                                       // | || [B.3] MO_C1     ||
        && line.starts_with("<!-- ===")                                                                              // | || [B.3] MO_C2     ||
        && line.ends_with("[] -->")                                                                                  // | || [B.3] MO_C3     ||
        && matches!(extract_open_border_tag(line), Some((_, true)))                                                // ==| || [B.3] MO_C4     ||
}                                                                                                                    // | || [B.3] FN_MOE    ||
/**
 * Returns `true` when `line` closes a tagged open-border `.md` Block floor at `ceiling_cols`.
 *
 * # Arguments
 * - `line`: Raw Markdown line slice.
 * - `ceiling_cols`: Exact expected beam width (normally `100`).
 *
 * # Returns
 * - `true` iff `line` spans `ceiling_cols`, wraps `"<!-- ==="` .. `"[] -->"`, and closes a tag.
 *
 * # Panics & Invariants
 * - Never panics; zero heap allocation.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0801 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: `.md` floor width mismatch.
 */                                                                                                                  // | || [B.3] DOC_MC    ||
#[must_use]                                                                                                          // | || [B.3] MU_MC     ||
pub fn is_tagged_open_border_md_close(line: &str, ceiling_cols: usize) -> bool {                                     // | || [B.3] FN_MC     ||
    line.len() == ceiling_cols                                                                                       // | || [B.3] MC_C1     ||
        && line.starts_with("<!-- ===")                                                                              // | || [B.3] MC_C2     ||
        && line.ends_with("[] -->")                                                                                  // | || [B.3] MC_C3     ||
        && matches!(extract_open_border_tag(line), Some((_, false)))                                               // ==| || [B.3] MC_C4     ||
}                                                                                                                    // | || [B.3] FN_MCE    ||
/**
 * Returns `true` when `line` is any exact-width tagged open-border `.md` Block/Room seam.
 *
 * # Arguments
 * - `line`: Raw Markdown line slice.
 * - `ceiling_cols`: Exact expected beam width (normally `100`).
 *
 * # Returns
 * - `true` iff `line` spans `ceiling_cols`, starts with `"<!-- ==="` or `"<!-- ---"`, ends with
 *   `"[] -->"`, and extracts a valid open or close tag.
 *
 * # Panics & Invariants
 * - Never panics; zero heap allocation.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0801 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: `.md` seam width mismatch.
 */                                                                                                                  // | || [B.3] DOC_MS    ||
#[must_use]                                                                                                          // | || [B.3] MU_MS     ||
pub fn is_tagged_open_border_md_seam(line: &str, ceiling_cols: usize) -> bool {                                      // | || [B.3] FN_MS     ||
    line.len() == ceiling_cols                                                                                       // | || [B.3] MS_C1     ||
        && (line.starts_with("<!-- ===") || line.starts_with("<!-- ---"))                                            // | || [B.3] MS_C2     ||
        && line.ends_with("[] -->")                                                                                  // | || [B.3] MS_C3     ||
        && extract_open_border_tag(line).is_some()                                                                 // ==| || [B.3] MS_C4     ||
}                                                                                                                    // | || [B.3] FN_MSE    ||
/**
 * Returns `true` when an `.adoc` payload declares modern tagged open-border Block ceilings.
 *
 * # Arguments
 * - `text`: Full AsciiDoc document text slice.
 *
 * # Returns
 * - `true` when any line starts with `"// ===[ BLOCK "` and contains `"]===""` and `" tag::"`;
 *   otherwise `false`.
 *
 * # Panics & Invariants
 * - Never panics; short-circuits on the first matching Block ceiling line.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0804 | Tryte5 243/0xF3 Halt | NULL:HALT]`: modern `.adoc` detection in self-audit.
 */                                                                                                                  // | || [B.3] DOC_AD    ||
#[must_use]                                                                                                          // | || [B.3] MU_AD     ||
pub fn is_tagged_open_border_adoc_doc(text: &str) -> bool {                                                          // | || [B.3] FN_AD     ||
    text.lines().any(|l| {                                                                                           // | || [B.3] AD_LP     ||
        let t = l.trim_start();                                                                                      // | || [B.3] AD_TR     ||
        t.starts_with("// ===[ BLOCK ") && t.contains("]===") && t.contains(" tag::")                                // | || [B.3] AD_CHK    ||
    })                                                                                                             // ==| || [B.3] AD_RET    ||
}                                                                                                                    // | || [B.3] FN_ADE    ||
/**
 * Returns `true` when `line` is a pure `=` or tagged open-border `.adoc` ceiling/floor beam.
 *
 * # Arguments
 * - `line`: Raw AsciiDoc line slice.
 * - `ceiling_cols`: Active open-border beam width (normally `100`).
 *
 * # Returns
 * - `true` for exact tagged open/close `.adoc` beams or legacy pure-`=` beams of length
 *   `ceiling_cols`, `143`, or `140`; otherwise `false`.
 *
 * # Panics & Invariants
 * - Never panics; zero heap allocation.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0801 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: rejects off-width beam bars.
 */                                                                                                                  // | || [B.3] DOC_OBB   ||
#[must_use]                                                                                                          // | || [B.3] MU_OBB    ||
pub fn is_open_border_beam(line: &str, ceiling_cols: usize) -> bool {                                                // | || [B.3] FN_OBB    ||
    if is_tagged_open_border_adoc_open(line, ceiling_cols)                                                           // | || [B.3] OBB_1     ||
        || is_tagged_open_border_adoc_close(line, ceiling_cols)                                                      // | || [B.3] OBB_2     ||
    {                                                                                                                // | || [B.3] OBB_3     ||
        return true;                                                                                                 // | || [B.3] OBB_4     ||
    }                                                                                                                // | || [B.3] OBB_5     ||
    !line.is_empty()                                                                                                 // | || [B.3] OBB_6     ||
        && line.bytes().all(|b| b == b'=')                                                                           // | || [B.3] OBB_7     ||
        && (line.len() == ceiling_cols                                                                               // | || [B.3] OBB_8     ||
            || line.len() == SOVEREIGN_VAULT_COLS                                                                    // | || [B.3] OBB_9     ||
            || line.len() == LEGACY_VAULT_COLS)                                                                    // ==| || [B.3] OBB_10    ||
}                                                                                                                    // | || [B.3] FN_OBBE   ||
/**
 * Returns `true` for a Block 1 Markdown or open-border JSONC `OMNI-SEAL-V2` line (`<= 112`).
 *
 * Because `OMNI-SEAL-V2:<O|C|X>:<24hex>:<48hex>` is 88 fixed bytes and Markdown / open-border
 * JSONC lack AsciiDoc attribute interpolation, single-line `@scripture-seal:` / `@scripture_seal`
 * tags span 104..110 columns inside Block 1 comments and are exempted from the 100-col cap.
 *
 * # Arguments
 * - `line`: Raw Block 1 Markdown or JSONC line slice.
 *
 * # Returns
 * - `true` iff `line.len() <= MD_V2_SEAL_MAX_COLS` (`112`), trimmed text begins with
 *   `@scripture_seal ` or `@scripture-seal:`, and carries `"OMNI-SEAL-V2:"`; else `false`.
 *
 * # Panics & Invariants
 * - Never panics; zero heap allocation, strictly caps exemption at `112` cols.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0801 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: V2 line exceeding `112` cols.
 */                                                                                                                  // | || [B.3] DOC_MDV2  ||
#[must_use]                                                                                                          // | || [B.3] MU_MDV2   ||
pub fn is_md_v2_seal_exempt_line(line: &str) -> bool {                                                               // | || [B.3] FN_MDV2   ||
    let raw = line.trim();                                                                                           // | || [B.3] MDV2_RW   ||
    if raw.starts_with("\"scripture_seal\":")                                                                        // | || [B.3] MDV2_JS0  ||
        && raw.contains("OMNI-SEAL-V2:") && line.len() <= 120                                                        // | || [B.3] MDV2_JS1  ||
    {                                                                                                                // | || [B.3] MDV2_JS2  ||
        return true;                                                                                                 // | || [B.3] MDV2_JS3  ||
    }                                                                                                                // | || [B.3] MDV2_JSE  ||
    let t = raw                                                                                                      // | || [B.3] MDV2_TR0  ||
        .strip_prefix("//")                                                                                          // | || [B.3] MDV2_TR1  ||
        .or_else(|| raw.strip_prefix('#'))                                                                           // | || [B.3] MDV2_TR2  ||
        .map_or(raw, str::trim_start);                                                                               // | || [B.3] MDV2_TR   ||
    line.len() <= MD_V2_SEAL_MAX_COLS                                                                                // | || [B.3] MDV2_C1   ||
        && (t.starts_with("@scripture_seal ") || t.starts_with("@scripture-seal:"))                                  // | || [B.3] MDV2_C2   ||
        && t.contains("OMNI-SEAL-V2:")                                                                             // ==| || [B.3] MDV2_C3   ||
}                                                                                                                    // | || [B.3] FN_MDV2E  ||
// || | - - [ Group B.3.1.b: Live Vault-Line T4 Geometry Evaluator ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.b   ||
/**
 * Evaluates an optional source line against `vault_cols` into `(VaultStatus, cols, zone, dar)`.
 *
 * # Arguments
 * - `line`: Optional source line slice (`None` enters calm standby `0:AWAIT`).
 * - `vault_cols`: Active Sovereign hull width ceiling (normally `143`).
 *
 * # Returns
 * - `(VaultStatus::Await, 0, 0, 0)` on `None`.
 * - `(VaultStatus::Rollback, cols, 5, 801)` when `line.len() > vault_cols`.
 * - `(VaultStatus::Rollback, cols, 4, 802)` when active code cuts into the right gutter.
 * - `(VaultStatus::Rollback, cols, 0, 803)` when a framed line carries a shifted/missing pillar.
 * - `(VaultStatus::Proceed, cols, zone_code, 0)` on valid framed (`1..=3`) or unframed (`0`).
 *
 * # Panics & Invariants
 * - Never panics; clamps byte counts via `u32::try_from(...).unwrap_or(u32::MAX)`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0801 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: hull width overflow.
 * - `[E-CORE-0802 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: active code cuts gutter.
 * - `[E-CORE-0803 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: shifted/missing pillar.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub fn eval_vault_line_status(                                                                                       // | || [B.3] FN_EV     ||
    line: Option<&str>,                                                                                              // | || [B.3] EV_A1     ||
    vault_cols: usize,                                                                                               // | || [B.3] EV_A2     ||
) -> (VaultStatus, u32, u8, u16) {                                                                                   // | || [B.3] EV_SIG    ||
    let Some(raw) = line else { return (VaultStatus::Await, 0, 0, 0); };                                             // | || [B.3] EV_NONE   ||
    let cols = u32::try_from(raw.len()).unwrap_or(u32::MAX);                                                         // | || [B.3] EV_COLS   ||
    if raw.len() > vault_cols { return (VaultStatus::Rollback, cols, 5, 801); }                                      // | || [B.3] EV_801    ||
    if let Some((zone, _, _, _)) = inspect_framed_code_line(raw, vault_cols) {                                       // | || [B.3] EV_FRM    ||
        let zc = match zone {                                                                                        // | || [B.3] EV_ZM     ||
            ColumnZone::Golden => 1,                                                                                 // | || [B.3] EV_Z1     ||
            ColumnZone::RiskyValid => 2,                                                                             // | || [B.3] EV_Z2     ||
            ColumnZone::RefactorOptimize => 3,                                                                       // | || [B.3] EV_Z3     ||
            ColumnZone::GutterCut => return (VaultStatus::Rollback, cols, 4, 802),                                   // | || [B.3] EV_Z4     ||
            ColumnZone::HullOverflow => return (VaultStatus::Rollback, cols, 5, 801),                                // | || [B.3] EV_Z5     ||
        };                                                                                                           // | || [B.3] EV_ZME    ||
        return (VaultStatus::Proceed, cols, zc, 0);                                                                  // | || [B.3] EV_FOK    ||
    }                                                                                                                // | || [B.3] EV_FRME   ||
    if detect_framed_code_rail(raw).is_some() && is_supported_vault_width(raw.len(), vault_cols) {                   // | || [B.3] EV_BP     ||
        return (VaultStatus::Rollback, cols, 0, 803);                                                                // | || [B.3] EV_803    ||
    }                                                                                                                // | || [B.3] EV_BPE    ||
    (VaultStatus::Proceed, cols, 0, 0)                                                                             // ==| || [B.3] EV_OK     ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: [WHY] Tri-Audience Body Rationale & @body_contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - + || [B.4] WHY       ||
// ||   : For Everyday Builders: Keeps one shared measuring reed for every Sovereign wall, gutter, and doc beam.        : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Hosts 21 vault/rail/decor/open-border helpers beneath `contracts`, `core`, `fmt` : || [B.4] INTERMED  ||
// ||   :   and every Block auditor with exact fixed-point integer math and zero external crate dependencies.           : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Eliminates Pass-1 upward `vault -> core` and sideways `fmt -> metadata` : || [B.4] ENGINE    ||
// ||   :   couplings cleanly behind sealed Rung 2D (`VAULT_BATON_BIT = 0x08`).                                         : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | archetype=operational | subsystems=3 | zero_deps=true                    : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_unsafe=true | bounds_checked=true | no_leak=true | audience=tri                          : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ schema_tier=standard | subsections=3 | groups=4                                               : || [B.4] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [PROTO] DAR QA | AUDIT --> CLOSING | Vault Geometry QA Bench     | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Chambers: [A.0] Map | [A.1] VERIFY | [A.2] VALIDATE | [A.3] TRIAD | [A.4] EMERGE | [A.5] PROOF | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: AUDIT INDEX (class=rust_audit.lib | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]-----------------+ || [A.0] INDEX     ||
// || | - [A.1] [VERIFY]   [MIN/REQ] Static Calipers  : 7 const assertions locking 143/140/112, seals & 20B/16B PODs.   | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] [MIN/REQ] vault_self_audit : Non-destructive probe across pillars, zones, beams & V2 seals.  | || [A.0] ITEM_2    ||
// || | - [A.3] [TRIAD]    [STD]     Signal Triad/DAR : `vault_triad_gate`, 4-Signal Quad & O(1) `DAR_MAP` table.       | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   [STD]     4-Sec Unit Suite : 4 inline `#[cfg(test)]` tests exercising `E-CORE-0801..0804`.   | || [A.0] ITEM_4    ||
// || | - [A.5] [PROOF]    [STD]     Proof Sheet      : `vault_static_proof` & 1x `vault_proof_sheet` -> 16B (`0x08`).  | || [A.0] ITEM_5    ||
// || | - [A.6] [WHY]      [STD]     Audit Contract   : Tri-Audience WHY + `@audit_contract` handoff to Block 5.        | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Static Calipers & Downward Seal Locks | Z=0 COMPILE_TIME ]------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks Rev 5, baton `0x08`, Rung-1/2A/2C seals, 143/140/112 geometry & 20B/16B POD sizes.            | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero-cost compile-time calipers reject Option A geometry or ABI drift before any auditor executes.  | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Seven compile-time `const _: () = assert!(...)` statements spanning Rung 1 -> 2A -> 2C -> 2D.       | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Compile-Time Vault Ruler, Downward Seal & ABI Assertions ([MIN/REQ]) ]----------------------------- | || [A.1.1] CALIPER ||
// || | - - [ Group A.1.1.a: Seven Static Calipers for Rung 2D Vault Geometry ] - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(VAULT_REV == 5 && VAULT_BATON_BIT == 0x08 && MD_V2_SEAL_MAX_COLS == 112);                      // | || [A.1] CHK_REV   ||
const _: () = assert!(ERROR_SEALED == 1 && ASCII_SEALED == 1 && LEX_SEALED == 1);                                    // | || [A.1] CHK_SLD   ||
const _: () = assert!(ascii_static_proof() && lex_static_proof());                                                   // | || [A.1] CHK_SP    ||
const _: () = assert!(                                                                                               // | || [A.1] CHK_G0    ||
    SOVEREIGN_VAULT_COLS == 143 && SOVEREIGN_PILLAR_COL == 123 && LEGACY_VAULT_COLS == 140                           // | || [A.1] CHK_G1    ||
);                                                                                                                   // | || [A.1] CHK_GE    ||
const _: () = assert!(                                                                                               // | || [A.1] CHK_D12A  ||
    DIAG_VAULT_HULL_OVERFLOW.subcode == 801 && DIAG_VAULT_GUTTER_CUT.subcode == 802                                  // | || [A.1] CHK_D12B  ||
);                                                                                                                   // | || [A.1] CHK_D12E  ||
const _: () = assert!(DIAG_VAULT_BAD_PILLAR.subcode == 803 && DIAG_VAULT_SELF_AUDIT.subcode == 804);                 // | || [A.1] CHK_D34   ||
const _: () = assert!(                                                                                               // | || [A.1] CHK_SZ0   ||
    core::mem::size_of::<VaultFlightCard>() == 20 && core::mem::size_of::<VaultProofSheet>() == 16                   // | || [A.1] CHK_SZ1   ||
);                                                                                                                 // ==| || [A.1] CHK_SZE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Non-Destructive Vault Geometry Self-Audit | Z=0 RUNTIME_AUDIT ]-----------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Probes pillar math, Z-compact, decor stripping, rail zones, open-border tags & Markdown V2 seals.   | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Confirms every Option A ruler matches spec before releasing earned Rung-2D baton `0x08`.            | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive `vault_self_audit` returning `Err("... (E-CORE-0804)")` on any regression.          | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive Rung-2D Vault Self-Audit ([MIN/REQ]) ]--------------------------------------------- | || [A.2.1] SELF_FN ||
// || | - - [ Group A.2.1.a: Pillar, Decor, Zone & V2-Seal Sanity Checks ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * Runs a non-destructive self-audit verifying `common::vault` rulers, decor, zones, and seals.
 *
 * # Arguments
 * - None; checks Option A pillar/inner-room offsets, block banners, Z-compact tokens, metadata
 *   decor stripping, open-border tags, and Markdown V2 seal exemptions in memory.
 *
 * # Returns
 * - `Ok(())` when every Option A geometric ruler and parser predicate holds cleanly.
 *
 * # Errors
 * - Returns `Err(&'static str)` tagged `E-CORE-0804` if any vault predicate drifts.
 *
 * # Panics & Invariants
 * - Never panics; non-destructive, zero filesystem I/O.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0804 | Tryte5 243/0xF3 Halt | NULL:HALT]`: vault geometry self-audit trip.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn vault_self_audit() -> Result<(), &'static str> {                                                              // | || [A.2] FN_SA     ||
    if vault_pillar_idx_for_width(SOVEREIGN_VAULT_COLS) != 122                                                       // | || [A.2] SA_C1     ||
        || vault_room_right_idx_for_width(SOVEREIGN_VAULT_COLS) != 120                                               // | || [A.2] SA_C2     ||
        || !is_block_banner_line("// || BLOCK 1: METADATA", "BLOCK 1:")                                              // | || [A.2] SA_C3     ||
        || !contains_z_compact("[Z:+1] META", "Z=+1")                                                                // | || [A.2] SA_C4     ||
        || strip_metadata_line_decor("// || : @id foo : ||", SOVEREIGN_VAULT_COLS) != "@id foo"                      // | || [A.2] SA_C5     ||
        || extract_open_border_tag("// ===[ BLOCK 1 ]=== tag::b1[]") != Some(("b1", true))                           // | || [A.2] SA_C6     ||
        || !is_md_v2_seal_exempt_line("@scripture_seal OMNI-SEAL-V2:O:0000:0000")                                    // | || [A.2] SA_C7     ||
        || is_md_v2_seal_exempt_line("plain prose")                                                                  // | || [A.2] SA_C8     ||
    {                                                                                                                // | || [A.2] SA_CB     ||
        return Err("common::vault self-audit failed: vault geometry helper drifted (E-CORE-0804)");                  // | || [A.2] SA_E1     ||
    }                                                                                                                // | || [A.2] SA_CE     ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Assertions, Signal Triad & DAR Map | AUDIT --> CLOSING ]----------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `vault_triad_gate` over an optional line + width and pins 4-Signal Quad + O(1) `DAR_MAP`.      | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) when self-audit breaks before Block 5 issues a Vault Flight Card.             | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `vault_self_audit()` then evaluates `eval_vault_line_status(line, vault_cols)`.               | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Rung-2D Signal Triad Gate & DAR Coordinates ([STD]) ]---------------------------------------------- | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: Vault Triad Interlock & O(1) DAR Fault Map ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
/**
 * Runs the `common::vault` Signal Triad gate over `line` and `vault_cols`.
 *
 * # Arguments
 * - `line`: Optional source line slice (`None` yields `VaultStatus::Await`).
 * - `vault_cols`: Active Sovereign hull width ceiling (normally `143`).
 *
 * # Returns
 * - [`VaultStatus::Halt`] on self-audit failure, else [`eval_vault_line_status`] verdict.
 *
 * # Panics & Invariants
 * - Never panics; fails closed (`Halt`) when [`vault_self_audit`] fails ahead of geometry scans.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0801 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: hull width overflow.
 * - `[E-CORE-0802 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: active code cuts gutter.
 * - `[E-CORE-0803 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: bad pillar alignment.
 * - `[E-CORE-0804 | Tryte5 243/0xF3 Halt | NULL:HALT]`: preflight self-audit failure.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn vault_triad_gate(line: Option<&str>, vault_cols: usize) -> VaultStatus {                                      // | || [A.3] FN_TG     ||
    if vault_self_audit().is_err() {                                                                                 // | || [A.3] TG_CHK    ||
        return VaultStatus::Halt;                                                                                    // | || [A.3] TG_HALT   ||
    }                                                                                                                // | || [A.3] TG_CE     ||
    eval_vault_line_status(line, vault_cols).0                                                                     // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Rung-2D Vault Geometry Signal Semantics             | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_rulers_20B@R20 | A.2=vault_self_audit@R10 | A.3=triad_gate@R15 | A.4=vault_unit_suite@R5     | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Four-Section Inline Vault Geometry Unit Suite | Z=0 UNIT_TESTS ]------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Runs 4 inline `#[cfg(test)]` tests covering rails, zones, beams, overflows & 16B Proof Sheet.       | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms deterministic fixed-point gauges and `E-CORE-0801..0804` routing under `cargo test`.       | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Strictly `#[cfg(test)]` inside Block 4; zero test leakage into production builds.                   | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Vault Geometry Unit Tests ([STD]) ]--------------------------------------------------- | || [A.4.1] UNIT_MOD||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] CLIPPY    ||
mod tests {                                                                                                          // | || [A.4] MOD_OPEN  ||
    use super::*;                                                                                                    // | || [A.4] USE_SUPER ||
    /**
     * Sec 1 (Always Pass): verifies `ColumnZoneMetrics` integer scoring, gauge formatting, C.1
     * Flight Card clearance, and C.4 pillar commit (`O.4`/`B.1`/`C.1`/`C.4`).
     *
     * # Arguments
     * - None (`#[test]` harness entry point).
     *
     * # Returns
     * - `()` on assertion success.
     *
     * # Panics & Invariants
     * - Panics via `assert*!` if golden score != `+100` or pillar commit != `Ok(122)`.
     *
     * # Diagnostic & DAR Codes
     * - `[E-CORE-0801..0804 | Tryte5 243..251]`: verifies clean `+1:PROCEED` (`0` faults).
     */                                                                                                              // | || [A.4] T1_DOC    ||
    #[test]                                                                                                          // | || [A.4] T1_ATTR   ||
    fn test_vault_sec1_always_pass_metrics_and_commit() {                                                            // | || [A.4] SEC1_PASS ||
        let mut m = ColumnZoneMetrics::default();                                                                    // | || [A.4] T1_M0     ||
        m.record(ColumnZone::Golden);                                                                                // | || [A.4] T1_M1     ||
        assert_eq!(m.asymmetric_score_100(), 100);                                                                   // | || [A.4] T1_SC     ||
        assert!(m.format_gauge().starts_with("+100(+1.00)"));                                                        // | || [A.4] T1_FG     ||
        let card = vault_flight_card(Some("let x = 1;"), SOVEREIGN_VAULT_COLS);                                      // | || [A.4] T1_CARD   ||
        assert_eq!(project_vault_rail_label(&card), "CLEAR:PROCEED");                                                // | || [A.4] T1_RAIL   ||
        assert!(can_commit_vault_card(&card));                                                                       // | || [A.4] T1_CAN    ||
        assert_eq!(commit_vault_pillar_col(&card, SOVEREIGN_VAULT_COLS), Ok(122));                                   // | || [A.4] T1_CMT    ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Sec 2 (Never Fail): proves lines exceeding `SOVEREIGN_VAULT_COLS` (`144` cols) map to
     * `E-CORE-0801` rollback, withhold `baton_mask`, and fail C.4 commit (`B.3`/`C.1`/`C.4`).
     *
     * # Arguments
     * - None (`#[test]` harness entry point).
     *
     * # Returns
     * - `()` on assertion success.
     *
     * # Panics & Invariants
     * - Panics via `assert*!` if overflowing rows project wrong tag or release non-zero baton.
     *
     * # Diagnostic & DAR Codes
     * - `[E-CORE-0801 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: 144-col hull overflow.
     */                                                                                                              // | || [A.4] T2_DOC    ||
    #[test]                                                                                                          // | || [A.4] T2_ATTR   ||
    fn test_vault_sec2_never_fail_overflow_and_gutter_cut() {                                                        // | || [A.4] SEC2_FAIL ||
        let over = "x".repeat(SOVEREIGN_VAULT_COLS + 1);                                                             // | || [A.4] T2_OV     ||
        let card = vault_flight_card(Some(&over), SOVEREIGN_VAULT_COLS);                                             // | || [A.4] T2_CRD    ||
        assert_eq!(project_vault_rail_label(&card), "THROW:ROLLBACK");                                               // | || [A.4] T2_RL     ||
        assert_eq!(project_vault_diag_tag(&card), "E-CORE-0801");                                                    // | || [A.4] T2_TAG    ||
        assert_eq!(commit_vault_pillar_col(&card, SOVEREIGN_VAULT_COLS), Err("E-CORE-0801"));                        // | || [A.4] T2_ERR    ||
        assert_eq!(card.baton_mask, 0);                                                                              // | || [A.4] T2_BTN    ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Sec 3 (Invariants): verifies exact `100`-col tagged `.adoc` open-border beams and
     * `CodeRailMarker::SlashStd` active-code ceiling (`116` at pillar `122`) (`O.4`/`B.3`).
     *
     * # Arguments
     * - None (`#[test]` harness entry point).
     *
     * # Returns
     * - `()` on assertion success.
     *
     * # Panics & Invariants
     * - Panics via `assert*!` on beam width or rail-column ceiling calculation drift.
     *
     * # Diagnostic & DAR Codes
     * - `[E-CORE-0801..0803 | Tryte5 249..251]`: exact beam and rail ceiling invariants.
     */                                                                                                              // | || [A.4] T3_DOC    ||
    #[test]                                                                                                          // | || [A.4] T3_ATTR   ||
    fn test_vault_sec3_invariants_open_border_and_rails() {                                                          // | || [A.4] SEC3_INV  ||
        let seam = format!("// ===[ BLOCK 1 ]==={} tag::b1[]", "=".repeat(70));                                      // | || [A.4] T3_SM     ||
        assert_eq!(seam.len(), ADOC_CEILING_COLS);                                                                   // | || [A.4] T3_SL     ||
        assert!(is_tagged_open_border_adoc_open(&seam, ADOC_CEILING_COLS));                                          // | || [A.4] T3_AO     ||
        assert!(is_open_border_beam(&seam, ADOC_CEILING_COLS));                                                      // | || [A.4] T3_OB     ||
        assert_eq!(CodeRailMarker::SlashStd.max_code_cols_for_pillar(122), 116);                                     // | || [A.4] T3_MC     ||
        assert_eq!(CodeRailMarker::SemiStd.max_code_cols_for_pillar(122), 117);                                      // | || [A.4] T3_SM2    ||
        assert_eq!(CodeRailMarker::CBlockStd.max_code_cols_for_pillar(119), 113);                                    // | || [A.4] T3_CB2    ||
        assert_eq!(CodeRailMarker::CBlockStd.closing_wall(), "|| */");                                               // | || [A.4] T3_CW     ||
        let nasm_row = format!("{}; | || [B.1] MOV_1     ||", " ".repeat(118));                                      // | || [A.4] T3_NR     ||
        assert_eq!(nasm_row.len(), SOVEREIGN_VAULT_COLS);                                                            // | || [A.4] T3_NRL    ||
        assert!(inspect_framed_code_line(&nasm_row, SOVEREIGN_VAULT_COLS).is_some());                                // | || [A.4] T3_NRI    ||
        let gas_row = format!("{}/* | || [B.1] MOV_1     || */", " ".repeat(114));                                   // | || [A.4] T3_GR     ||
        assert_eq!(gas_row.len(), SOVEREIGN_VAULT_COLS);                                                             // | || [A.4] T3_GRL    ||
        assert!(inspect_framed_code_line(&gas_row, SOVEREIGN_VAULT_COLS).is_some());                                 // | || [A.4] T3_GRI    ||
        let cblk_cap = format!("/* +=== {} + */", "=".repeat(130));                                                  // | || [A.4] T3_CAP    ||
        assert_eq!(cblk_cap.len(), SOVEREIGN_VAULT_COLS);                                                            // | || [A.4] T3_CAPL   ||
        assert!(is_sovereign_vault_line(&cblk_cap, SOVEREIGN_VAULT_COLS));                                           // | || [A.4] T3_CAPV   ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Sec 4 (Emergence): verifies `is_vault_ready`, `vault_status`, `VAULT_MODULE_ID`, and
     * 16-byte `vault_proof_sheet` baton issuance vs. overflow withholding (`A.5`/`C.1`/`C.3`).
     *
     * # Arguments
     * - None (`#[test]` harness entry point).
     *
     * # Returns
     * - `()` on assertion success.
     *
     * # Panics & Invariants
     * - Panics via `assert*!` if Proof Sheet fails to emit `0x08` on clean lines or fails to
     *   withhold baton (`escalation_code = 801`) on overflow.
     *
     * # Diagnostic & DAR Codes
     * - `[E-CORE-0801 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: `ps_bad.escalation_code`.
     */                                                                                                              // | || [A.4] T4_DOC    ||
    #[test]                                                                                                          // | || [A.4] T4_ATTR   ||
    fn test_vault_sec4_emergence_proof_sheet_and_readiness() {                                                       // | || [A.4] SEC4_EMER ||
        let ps_ok = vault_proof_sheet(Some("let ok = 1;"), SOVEREIGN_VAULT_COLS);                                    // | || [A.4] T4_OK     ||
        let ps_aw = vault_proof_sheet(None, SOVEREIGN_VAULT_COLS);                                                   // | || [A.4] T4_AW     ||
        let over = "z".repeat(SOVEREIGN_VAULT_COLS + 2);                                                             // | || [A.4] T4_OV     ||
        let ps_bad = vault_proof_sheet(Some(&over), SOVEREIGN_VAULT_COLS);                                           // | || [A.4] T4_BAD    ||
        assert!(is_vault_ready());                                                                                   // | || [A.4] T4_RDY    ||
        assert_eq!(vault_status(), "READY");                                                                         // | || [A.4] T4_STS    ||
        assert_eq!(ps_ok.earned_baton >> 16, VAULT_BATON_BIT);                                                       // | || [A.4] T4_B1     ||
        assert_eq!(ps_aw.t4_verdict, 0);                                                                             // | || [A.4] T4_AW0    ||
        assert_eq!(ps_bad.earned_baton, 0);                                                                          // | || [A.4] T4_BB     ||
        assert_eq!(ps_bad.escalation_code, 801);                                                                     // | || [A.4] T4_BE     ||
        assert_eq!(VAULT_MODULE_ID, "omnicode.track7.validator.omnicheck.common.vault");                             // | || [A.4] T4_ID     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesizer (1x Eval & Baton Relay) | Z=0 PROOF SYNTHESIS ]-------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `VaultProofSheet` evaluating Sec 1..4 once (`1x`) and releasing `earned_baton`.     | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Interlocks downward on Rung 1/2A/2C seals and relays earned baton `0x08` to `contracts` & `mod.rs`. | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - `vault_static_proof` certifies Sec 1 at compile time; `vault_proof_sheet` drives `C.1` in `1x`.     | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: Section Verdicts, `vault_static_proof` & `vault_proof_sheet` ] - - - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Compile-time `const` proof certifying Rung-1/2A/2C seals, Option A rulers, and POD sizes.
 *
 * # Arguments
 * - None; pure compile-time verification over `O.3`, `O.4`, and downward Rung-1/2A/2C seals.
 *
 * # Returns
 * - `true` iff all Rung-2D Option A rulers and downward seals hold.
 *
 * # Panics & Invariants
 * - Never panics; pure `const fn`, `O(1)`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0804 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `false` trips `sec1_verify = -2`.
 */                                                                                                                  // | || [A.5] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.5] MU_SP     ||
pub const fn vault_static_proof() -> bool {                                                                          // | || [A.5] FN_SP     ||
    ERROR_SEALED == 1                                                                                                // | || [A.5] SP_1      ||
        && ASCII_SEALED == 1                                                                                         // | || [A.5] SP_2      ||
        && LEX_SEALED == 1                                                                                           // | || [A.5] SP_3      ||
        && ascii_static_proof()                                                                                      // | || [A.5] SP_4      ||
        && lex_static_proof()                                                                                        // | || [A.5] SP_5      ||
        && VAULT_REV == 5                                                                                            // | || [A.5] SP_6      ||
        && VAULT_BATON_BIT == 0x08                                                                                   // | || [A.5] SP_7      ||
        && SOVEREIGN_VAULT_COLS == 143                                                                               // | || [A.5] SP_8      ||
        && MD_V2_SEAL_MAX_COLS == 112                                                                                // | || [A.5] SP_9      ||
        && core::mem::size_of::<VaultFlightCard>() == 20                                                             // | || [A.5] SP_10     ||
        && core::mem::size_of::<VaultProofSheet>() == 16                                                           // ==| || [A.5] SP_11     ||
}                                                                                                                    // | || [A.5] FN_SPE    ||
/**
 * Evaluates Block 4 criteria once (`1x`) and synthesizes a 16-byte [`VaultProofSheet`].
 *
 * Combines compile-time [`vault_static_proof`] (Sec 1), [`vault_self_audit`] (Sec 2),
 * [`eval_vault_line_status`] (Sec 3), and emergent readiness (Sec 4) in one pass.
 *
 * # Arguments
 * - `line`: Optional source line slice (`None` yields calm standby `t4_verdict = 0`).
 * - `vault_cols`: Active Sovereign hull width ceiling (normally `143`).
 *
 * # Returns
 * - Fixed 16-byte [`VaultProofSheet`] releasing `VAULT_BATON_BIT` (`0x08`) in the upper 16 bits
 *   of `earned_baton` strictly when `validity > 0 && t4_verdict >= 0`.
 *
 * # Panics & Invariants
 * - Never panics; monotone meet `t4_verdict = min(sec1..4)`, fails closed on Sec 1/2 drift.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0801 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: `escalation_code = 801`.
 * - `[E-CORE-0802 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: `escalation_code = 802`.
 * - `[E-CORE-0803 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: `escalation_code = 803`.
 * - `[E-CORE-0804 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `escalation_code = 804` on audit trip.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn vault_proof_sheet(line: Option<&str>, vault_cols: usize) -> VaultProofSheet {                                 // | || [A.5] FN_PS     ||
    let sec1: i8 = if vault_static_proof() { 1 } else { -2 };                                                        // | || [A.5] PS_S1     ||
    let sec2: i8 = if sec1 > 0 && vault_self_audit().is_ok() { 1 } else { -2 };                                      // | || [A.5] PS_S2     ||
    let (ev_st, _, _, ev_code) = if sec2 > 0 {                                                                       // | || [A.5] PS_S3A    ||
        eval_vault_line_status(line, vault_cols)                                                                     // | || [A.5] PS_S3B    ||
    } else {                                                                                                         // | || [A.5] PS_S3C    ||
        (VaultStatus::Halt, 0, 0, 804)                                                                               // | || [A.5] PS_S3D    ||
    };                                                                                                               // | || [A.5] PS_S3E    ||
    let sec3: i8 = ev_st as i8;                                                                                      // | || [A.5] PS_S3     ||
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
    let escalation_code: u16 = if validity > 0 {                                                                     // | || [A.5] PS_E0     ||
        0                                                                                                            // | || [A.5] PS_E1     ||
    } else if sec1 <= 0 || sec2 <= 0 {                                                                               // | || [A.5] PS_E2     ||
        804                                                                                                          // | || [A.5] PS_E3     ||
    } else {                                                                                                         // | || [A.5] PS_E4     ||
        ev_code                                                                                                      // | || [A.5] PS_E5     ||
    };                                                                                                               // | || [A.5] PS_EE     ||
    let earned_baton: u32 = if validity > 0 && t4 >= 0 {                                                             // | || [A.5] PS_B0     ||
        (VAULT_BATON_BIT << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                                      // ==| || [A.5] PS_B1     ||
    } else {                                                                                                         // | || [A.5] PS_B2     ||
        0                                                                                                            // | || [A.5] PS_B3     ||
    };                                                                                                               // | || [A.5] PS_BE     ||
    VaultProofSheet {                                                                                                // | || [A.5] PS_LIT    ||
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
        reserved: 0,                                                                                                 // | || [A.5] PS_LP     ||
    }                                                                                                                // | || [A.5] PS_END    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Proves every 143-column vault wall, pillar, and open-border ruler matches spec.        : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs 7 const calipers, non-destructive `vault_self_audit`, Signal Triad,        : || [A.6] INTERMED  ||
// ||   :   DAR_MAP, 4-section tests & 1x `vault_proof_sheet` driving Block 5 Flight Cards and pillar commits.          : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-2D DAR airlock interlocking downward on Rung 1/2A/2C      : || [A.6] ENGINE    ||
// ||   :   and releasing earned baton `0x08` upward to `contracts.rs` and `common/mod.rs` with zero cycles.            : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=rust_audit.lib | archetype=rust_lib_qa | domain=toolchain | subsystems=3                : || [A.6] CONTRACT  ||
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
// || +---[ C.0: CLOSING INDEX (class=rust_closing.lib | role=library_module | AUDIT --> CLOSING) | Z=0 T4 PORT ]-------+ || [C.0] INDEX     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & Readiness : `vault_flight_card`, `execute_vault_check`, `is_vault_ready`.    | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors   : Live Double-Rail / Tryte5 / DiagTag projectors + 4 T4 exits.     | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Module Seal      : `VAULT_MODULE_ID`, `VAULT_SEALED` baton & Block 4 A.5 proof ref. | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate      : `can_commit_vault_card`, `commit_vault_pillar_col` & contract.   | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rdKey: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.      | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Flight Card, Execution & Readiness Probes | Z=0 EXEC ]-------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `vault_proof_sheet` once (`1x`), populates 20B `VaultFlightCard` & readiness probes.   | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Sandwich Effect guarantees callers never accept overflowing or cut rows before Block 4 clears them. | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `vault_flight_card`, `execute_vault_check`, `is_vault_ready` & `vault_status` gate Rung-2D outputs. | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Flight Card & Audit-Gated Vault Execution Port ([MIN/REQ]) ]---------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Execution & Readiness Handshake ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Populates a 20-byte stack [`VaultFlightCard`] from Block 4 `A.5` [`vault_proof_sheet`] (`1x`).
 *
 * # Arguments
 * - `line` - Optional source line evaluated against `vault_cols` through Block 4 `A.5`.
 * - `vault_cols` - Active Sovereign Frame column ceiling (typically `143` or `140`).
 *
 * # Returns
 * A stack-allocated [`VaultFlightCard`] carrying earned baton bit `0x08`, line width, zone code,
 * Tryte5 trunk byte, and Double-Rail Macro/Micro posture.
 *
 * # Panics & Invariants
 * Never panics. Executes [`vault_proof_sheet`] once (`1x`) and zeroes `baton_mask` on failure.
 *
 * # Diagnostic & DAR Codes
 * - `[T-CORE-0800 | Tryte5 246 Proceed]` - Valid geometry (`baton_mask = 0x08`).
 * - `[I-CORE-0800 | Tryte5 245 Await]` - `None` line resting calmly (`baton_mask = 0x08`).
 * - `[E-CORE-0801 | Tryte5 249 TrapBounds]` - Line overflow (`dar_code = 801`).
 * - `[E-CORE-0802 | Tryte5 249 TrapBounds]` - Gutter cut (`dar_code = 802`).
 * - `[E-CORE-0803 | Tryte5 251 TrapParityCrc]` - Pillar fault (`dar_code = 803`).
 * - `[E-CORE-0804 | Tryte5 243 Halt]` - Self-audit or seal trip (`dar_code = 804`).
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn vault_flight_card(line: Option<&str>, vault_cols: usize) -> VaultFlightCard {                                 // | || [C.1] FN_FC     ||
    let ps = vault_proof_sheet(line, vault_cols);                                                                    // | || [C.1] FC_PS     ||
    let ready = ps.earned_baton != 0;                                                                                // | || [C.1] FC_RDY    ||
    let (_, line_cols, zone_code, _) = if ps.sec2_validate > 0 {                                                     // | || [C.1] FC_E0     ||
        eval_vault_line_status(line, vault_cols)                                                                     // | || [C.1] FC_E1     ||
    } else {                                                                                                         // | || [C.1] FC_E2     ||
        (VaultStatus::Halt, 0, 0, 804)                                                                               // | || [C.1] FC_E3     ||
    };                                                                                                               // | || [C.1] FC_EE     ||
    let trunk = match ps.escalation_code {                                                                           // | || [C.1] FC_T0     ||
        801 | 802 => Tryte5Trunk::TrapBounds.as_u8(),                                                                // | || [C.1] FC_T1     ||
        803 => Tryte5Trunk::TrapParityCrc.as_u8(),                                                                   // | || [C.1] FC_T2     ||
        804 => Tryte5Trunk::Halt.as_u8(),                                                                            // | || [C.1] FC_T3     ||
        _ if ps.t4_verdict == 0 => Tryte5Trunk::Await.as_u8(),                                                       // | || [C.1] FC_T4     ||
        _ => Tryte5Trunk::Proceed.as_u8(),                                                                           // | || [C.1] FC_T5     ||
    };                                                                                                               // | || [C.1] FC_TE     ||
    let is_sov = u8::from(line.is_some_and(|l| {                                                                     // | || [C.1] FC_SV0    ||
        is_sovereign_vault_line(l, vault_cols) || inspect_framed_code_line(l, vault_cols).is_some()                  // | || [C.1] FC_SV1    ||
    }));                                                                                                             // | || [C.1] FC_SVE    ||
    VaultFlightCard {                                                                                                // | || [C.1] FC_LIT    ||
        rev: VAULT_REV,                                                                                              // | || [C.1] FC_REV    ||
        baton_mask: if ready { VAULT_BATON_BIT } else { 0x00 },                                                      // | || [C.1] FC_BTN    ||
        line_cols,                                                                                                   // | || [C.1] FC_LC     ||
        dar_code: ps.escalation_code,                                                                                // | || [C.1] FC_DAR    ||
        zone_code,                                                                                                   // | || [C.1] FC_ZC     ||
        tryte5_trunk: trunk,                                                                                         // | || [C.1] FC_TRK    ||
        macro_cpi: ps.sec2_validate,                                                                                 // | || [C.1] FC_MC     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_MS     ||
        is_sovereign: is_sov,                                                                                        // | || [C.1] FC_SOV    ||
        reserved: 0,                                                                                                 // | || [C.1] FC_PAD    ||
    }                                                                                                                // | || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Runs Block 4 [`vault_triad_gate`] on `line` and returns `Ok(())` or its [`VaultStatus`] fault.
 *
 * # Arguments
 * - `line` - Source line checked against Sovereign Vault column and gutter laws.
 * - `vault_cols` - Active Sovereign Frame column ceiling (`143` or `140`).
 *
 * # Returns
 * `Ok(())` when the Signal Triad evaluates to `Proceed` or `Await`.
 *
 * # Errors
 * Returns `Err(VaultStatus::Rollback)` on overflow, gutter cut, or pillar faults, or
 * `Err(VaultStatus::Halt)` if preflight self-audit fails.
 *
 * # Panics & Invariants
 * Never panics. Zero allocations; delegates directly to Block 4 `A.3` [`vault_triad_gate`].
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0801 | Tryte5 249 TrapBounds]` - Overflow fault (`VaultStatus::Rollback`).
 * - `[E-CORE-0802 | Tryte5 249 TrapBounds]` - Gutter cut fault (`VaultStatus::Rollback`).
 * - `[E-CORE-0803 | Tryte5 251 TrapParityCrc]` - Pillar alignment fault (`VaultStatus::Rollback`).
 * - `[E-CORE-0804 | Tryte5 243 Halt]` - Self-audit or seal trip (`VaultStatus::Halt`).
 */                                                                                                                  // | || [C.1] DOC_EX    ||
pub fn execute_vault_check(line: &str, vault_cols: usize) -> Result<(), VaultStatus> {                               // | || [C.1] FN_EX     ||
    match vault_triad_gate(Some(line), vault_cols) {                                                                 // | || [C.1] EX_M      ||
        VaultStatus::Proceed | VaultStatus::Await => Ok(()),                                                       // ==| || [C.1] EX_OK     ||
        fault => Err(fault),                                                                                         // | || [C.1] EX_ERR    ||
    }                                                                                                                // | || [C.1] EX_ME     ||
}                                                                                                                    // | || [C.1] FN_EXE    ||
/**
 * Returns `true` when `common::vault` earns a non-zero baton via [`vault_proof_sheet`] (`1x`).
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `true` when Block 4 `A.5` emits a non-zero `earned_baton` at `SOVEREIGN_VAULT_COLS`.
 *
 * # Panics & Invariants
 * Never panics. Runs one `1x` preflight proof-sheet pass with zero allocations.
 *
 * # Diagnostic & DAR Codes
 * - `[I-CORE-0800 | Tryte5 245 Await]` - `true` (Rung-2D leaf ready on standby).
 * - `[E-CORE-0804 | Tryte5 243 Halt]` - `false` (preflight self-audit or seal trip).
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_vault_ready() -> bool {                                                                                    // | || [C.1] FN_RDY    ||
    vault_proof_sheet(None, SOVEREIGN_VAULT_COLS).earned_baton != 0                                                  // | || [C.1] RDY_B     ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for lightweight Rung-2D telemetry probes.
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `"READY"` when [`is_vault_ready`] succeeds; otherwise `"UNAVAILABLE"`.
 *
 * # Panics & Invariants
 * Never panics. Always returns a static 7-bit ASCII uppercase telemetry token.
 *
 * # Diagnostic & DAR Codes
 * - `[I-CORE-0800 | Tryte5 245 Await]` - `"READY"` telemetry status.
 * - `[E-CORE-0804 | Tryte5 243 Halt]` - `"UNAVAILABLE"` telemetry status.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn vault_status() -> &'static str {                                                                              // | || [C.1] FN_STS    ||
    if is_vault_ready() { "READY" } else { "UNAVAILABLE" }                                                           // | || [C.1] STS_B     ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Live Double-Rail DAR Projectors | Z=0 PROJECT ]--------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `VaultFlightCard` onto 4 safe-stop exits, Double-Rail posture, Tryte5 & DAR fault tags.    | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe stopping routes overflows, gutter cuts, and pillar faults straight to exact Tryte5 DAR codes.  | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Const projectors walk `Closing <-- Audit <-- Body` onto `CLEAR/THROW/TRIP`, `243..255` & tags.      | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Live DAR Projectors ([MIN/REQ]) ]------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits, Reverse-Walk Rails & Projection Functions ] - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Vault/rail/open-border geometry clean -> baton 0x08 & FlightCard clear )            | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Absent optional line resting calmly at Tryte5 245 Await )                           | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Overflow 0801, gutter cut 0802, or bad pillar 0803 routed into DAR )                | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Downward seal or self-audit E-CORE-0804 locks closed )                              | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects a [`VaultFlightCard`] onto its Double-Rail `Macro CPI- : Micro -SI` posture label.
 *
 * # Arguments
 * - `card` - Reference to the [`VaultFlightCard`] emitted by [`vault_flight_card`].
 *
 * # Returns
 * One of `"TRIP:HALT"`, `"THROW:ROLLBACK"`, `"CLEAR:AWAIT"`, or `"CLEAR:PROCEED"`.
 *
 * # Panics & Invariants
 * Never panics. Pure `const fn` prioritizing `macro_cpi <= 0` fail-closed before micro checks.
 *
 * # Diagnostic & DAR Codes
 * - `[T-CORE-0800 | Tryte5 246 Proceed]` - `"CLEAR:PROCEED"` posture.
 * - `[I-CORE-0800 | Tryte5 245 Await]` - `"CLEAR:AWAIT"` posture.
 * - `[E-CORE-0801 | Tryte5 249 TrapBounds]` - `"THROW:ROLLBACK"` posture (also `0802`/`0803`).
 * - `[E-CORE-0804 | Tryte5 243 Halt]` - `"TRIP:HALT"` posture.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_vault_rail_label(card: &VaultFlightCard) -> &'static str {                                      // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= (VaultStatus::Halt as i8) {                                           // | || [C.2] PRL_H     ||
        "TRIP:HALT"                                                                                                  // | || [C.2] PRL_HR    ||
    } else if card.micro_si == (VaultStatus::Rollback as i8) {                                                       // | || [C.2] PRL_R     ||
        "THROW:ROLLBACK"                                                                                             // | || [C.2] PRL_RR    ||
    } else if card.micro_si == (VaultStatus::Await as i8) {                                                          // | || [C.2] PRL_A     ||
        "CLEAR:AWAIT"                                                                                                // | || [C.2] PRL_AR    ||
    } else {                                                                                                         // | || [C.2] PRL_P     ||
        "CLEAR:PROCEED"                                                                                            // ==| || [C.2] PRL_PR    ||
    }                                                                                                                // | || [C.2] PRL_END   ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Projects a [`VaultFlightCard`] onto its guaranteed in-band Tryte5 sentinel byte (`243..=255`).
 *
 * # Arguments
 * - `card` - Reference to the [`VaultFlightCard`] to project.
 *
 * # Returns
 * A byte guaranteed to lie in `243..=255` (`Tryte5Trunk::Halt` when `macro_cpi <= 0`,
 * `card.tryte5_trunk` when `>= 243`, or `Tryte5Trunk::NullSentinel` otherwise).
 *
 * # Panics & Invariants
 * Never panics. Pure `const fn` clamping out-of-band values to `255` (`NullSentinel`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0804 | Tryte5 243 Halt]` - Forced when `card.macro_cpi <= 0`.
 * - `[E-CORE-0801 | Tryte5 249 TrapBounds]` - Passed through for overflow/gutter faults.
 * - `[E-CORE-0803 | Tryte5 251 TrapParityCrc]` - Passed through for pillar faults.
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_vault_tryte5(card: &VaultFlightCard) -> u8 {                                                    // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= 0 {                                                                                         // | || [C.2] PT5_MC    ||
        Tryte5Trunk::Halt.as_u8()                                                                                    // | || [C.2] PT5_MCR   ||
    } else if card.tryte5_trunk >= 243 {                                                                             // | || [C.2] PT5_OK    ||
        card.tryte5_trunk                                                                                          // ==| || [C.2] PT5_RET   ||
    } else {                                                                                                         // | || [C.2] PT5_BAD   ||
        Tryte5Trunk::NullSentinel.as_u8()                                                                            // | || [C.2] PT5_NULL  ||
    }                                                                                                                // | || [C.2] PT5_END   ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
/**
 * Projects a [`VaultFlightCard`] onto its canonical Rung-2D diagnostic tag string.
 *
 * # Arguments
 * - `card` - Reference to the [`VaultFlightCard`] to map.
 *
 * # Returns
 * Static tag `"E-CORE-0801"`, `"E-CORE-0802"`, `"E-CORE-0803"`, `"E-CORE-0804"`,
 * `"I-CORE-0800"`, or `"T-CORE-0800"`.
 *
 * # Panics & Invariants
 * Never panics. Pure `const fn`; `macro_cpi <= 0` always resolves to `"E-CORE-0804"`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0801 | Tryte5 249 TrapBounds]` - Line overflow tag.
 * - `[E-CORE-0802 | Tryte5 249 TrapBounds]` - Gutter cut tag.
 * - `[E-CORE-0803 | Tryte5 251 TrapParityCrc]` - Pillar alignment fault tag.
 * - `[E-CORE-0804 | Tryte5 243 Halt]` - Self-audit or seal trip tag.
 */                                                                                                                  // | || [C.2] DOC_PDT   ||
#[must_use]                                                                                                          // | || [C.2] MU_PDT    ||
pub const fn project_vault_diag_tag(card: &VaultFlightCard) -> &'static str {                                        // | || [C.2] FN_PDT    ||
    if card.macro_cpi <= 0 || card.dar_code == 804 {                                                                 // | || [C.2] PDT_804   ||
        "E-CORE-0804"                                                                                                // | || [C.2] PDT_R4    ||
    } else {                                                                                                         // | || [C.2] PDT_M0    ||
        match card.dar_code {                                                                                        // | || [C.2] PDT_M     ||
            801 => "E-CORE-0801",                                                                                    // | || [C.2] PDT_801   ||
            802 => "E-CORE-0802",                                                                                    // | || [C.2] PDT_802   ||
            803 => "E-CORE-0803",                                                                                    // | || [C.2] PDT_803   ||
            _ if card.micro_si == (VaultStatus::Await as i8) => "I-CORE-0800",                                       // | || [C.2] PDT_AW    ||
            _ => "T-CORE-0800",                                                                                    // ==| || [C.2] PDT_PR    ||
        }                                                                                                            // | || [C.2] PDT_ME    ||
    }                                                                                                                // | || [C.2] PDT_END   ||
}                                                                                                                    // | || [C.2] FN_PDTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Module Seal & Earned Rung-2D Baton | Z=0 RECORD ]-----------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `VAULT_MODULE_ID` matching Block 1 `@id` and `VAULT_SEALED` earned Rung-2D baton.         | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives `common/contracts.rs` and `common/mod.rs` an O(1) compile-time leaf seal (`VAULT_SEALED`).    | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of `C.4` `[COMMIT]`.       | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Identity Constant & Earned Baton ([MIN/REQ]) ]---------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Module ID & Sealed Baton ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Canonical dot-separated module identity constant for `common::vault` matching Block 1 `@id`.
 *
 * # Value & Invariants
 * `"omnicode.track7.validator.omnicheck.common.vault"`. Non-empty 7-bit ASCII string checked at
 * compile time in [`can_commit_vault_card`].
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0804 | Tryte5 243 Halt]` - Empty or mismatched identity fails Rung-2D commit gates.
 */                                                                                                                  // | || [C.3] DOC_ID    ||
pub const VAULT_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.common.vault";                                // | || [C.3] SEAL_ID   ||
/**
 * Earned compile-time joint baton certifying Block 1..5 closure for `common::vault` (`1`).
 *
 * # Value & Invariants
 * `1u32`. Read downward by `common::contracts` and `common::mod` in `const` assertions to confirm
 * Rung-2D closure in `O(1)` without re-climbing.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0804 | Tryte5 243 Halt]` - Zero seal halts Rung-2D and dependent leaves.
 */                                                                                                                  // | || [C.3] DOC_SLD   ||
pub const VAULT_SEALED: u32 = 1;                                                                                   // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Gate & @closing_contract | Z=0 COMMIT ]-----------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces the Commit Law in live code (`can_commit_vault_card` & `commit_vault_pillar_col`) + gate.  | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Prevents formatters from emitting pillar offsets on cards that failed vault geometry verification.  | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_vault_card` checks 20B POD pins in `const fn`; `commit_vault_pillar_col` emits offset.  | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic Pillar-Offset Gate ([STD]) ]----------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On / Rest Commit Predicate & Pillar-Column Emitter ] - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may commit vault geometry outputs.
 *
 * # Arguments
 * - `card` - Reference to the [`VaultFlightCard`] evaluated under Commit Law pins.
 *
 * # Returns
 * `true` only when `VAULT_SEALED == 1`, [`vault_static_proof`] holds, `rev == VAULT_REV`,
 * `baton_mask == VAULT_BATON_BIT`, `macro_cpi > 0`, `micro_si >= Await`, `dar_code == 0`, and
 * `reserved == 0`.
 *
 * # Panics & Invariants
 * Never panics. Pure `const fn` rejecting `-1:ROLLBACK` and `NULL:HALT` cards unconditionally.
 *
 * # Diagnostic & DAR Codes
 * - `[T-CORE-0800 | Tryte5 246 Proceed]` - Commit permitted (`true`).
 * - `[E-CORE-0801 | Tryte5 249 TrapBounds]` - Refused when `dar_code != 0` (`false`).
 * - `[E-CORE-0804 | Tryte5 243 Halt]` - Refused when `macro_cpi <= 0` or seal invalid (`false`).
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_vault_card(card: &VaultFlightCard) -> bool {                                                 // | || [C.4] FN_CAN    ||
    VAULT_SEALED == 1                                                                                                // | || [C.4] CAN_SLD   ||
        && vault_static_proof()                                                                                      // | || [C.4] CAN_SP    ||
        && !VAULT_MODULE_ID.is_empty()                                                                               // | || [C.4] CAN_ID    ||
        && card.rev == VAULT_REV                                                                                     // | || [C.4] CAN_REV   ||
        && card.baton_mask == VAULT_BATON_BIT                                                                        // | || [C.4] CAN_BTN   ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_MC    ||
        && card.micro_si >= (VaultStatus::Await as i8)                                                               // | || [C.4] CAN_MS    ||
        && card.dar_code == 0                                                                                        // | || [C.4] CAN_DAR   ||
        && card.reserved == 0                                                                                      // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_vault_card`] + width support before emitting pillar offset.
 *
 * # Arguments
 * - `card` - Precomputed [`VaultFlightCard`] proving Rung-2D clearance.
 * - `width` - Candidate Sovereign Vault total line width (expected `143` or `140`).
 *
 * # Returns
 * `Ok(usize)` containing the 0-based pillar column index from [`vault_pillar_idx_for_width`].
 *
 * # Errors
 * Returns `Err(project_vault_diag_tag(card))` if the Flight Card fails Commit Law checks, or
 * `Err("E-CORE-0803")` when `width` is not a supported vault width.
 *
 * # Panics & Invariants
 * Never panics. Pure `const fn` enforcing atomic width and Flight Card verification.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0801 | Tryte5 249 TrapBounds]` - Overflow card refusal tag.
 * - `[E-CORE-0802 | Tryte5 249 TrapBounds]` - Gutter cut card refusal tag.
 * - `[E-CORE-0803 | Tryte5 251 TrapParityCrc]` - Unsupported width or pillar fault refusal tag.
 * - `[E-CORE-0804 | Tryte5 243 Halt]` - Self-audit or unsealed card refusal tag.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_vault_pillar_col(                                                                                // | || [C.4] FN_CMT    ||
    card: &VaultFlightCard,                                                                                          // | || [C.4] CMT_A1    ||
    width: usize,                                                                                                    // | || [C.4] CMT_A2    ||
) -> Result<usize, &'static str> {                                                                                   // | || [C.4] CMT_SIG   ||
    if !can_commit_vault_card(card) {                                                                                // | || [C.4] CMT_C1    ||
        return Err(project_vault_diag_tag(card));                                                                    // | || [C.4] CMT_ERR   ||
    }                                                                                                                // | || [C.4] CMT_CE    ||
    if !is_supported_vault_width(width, SOVEREIGN_VAULT_COLS) {                                                      // | || [C.4] CMT_W1    ||
        return Err("E-CORE-0803");                                                                                   // | || [C.4] CMT_WE    ||
    }                                                                                                                // | || [C.4] CMT_W2    ||
    Ok(vault_pillar_idx_for_width(width))                                                                          // ==| || [C.4] CMT_OK    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL with E-CORE-0801..0804.     | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.lib | archetype=rust_closing_port | role=library_module                    | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=fn_exec | flight_card=true | readiness_probe=true | module_id=true                 | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                | || [C.4] CONTR_5   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Measures every 143-col Sovereign wall, hotlink gutter, and open-border beam identically: || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Hosts 21 vault/rail/zone/open-border helpers, 20B/16B PODs, live `C.2`           : || [C.5] INTERMED  ||
// ||   :   projectors, and `C.4` commit gates cleanly under `class=rust_closing.lib`.                                  : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-2D (`0x08`) leaf chaining Rung 1/2A/2C seals, publishing  : || [C.5] ENGINE    ||
// ||   :   `VAULT_MODULE_ID`, `VAULT_SEALED`, and ALGO-02 V2 3rd key with zero upward or sideways crate imports.       : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Valid 143/140-col frame or prose commits pillar offset cleanly (`0x08`).   : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Absent optional line rests calmly at Tryte5 245 without error.             : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Overflow `0801`, gutter cut `0802`, or bad pillar `0803` routes to DAR.    : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken downward seal or self-audit (`E-CORE-0804`) locks closed.           : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Genesis 18:30 (open:WEB) [C1.211[+0+00]]                                                 : || [C.5] 3RD_KEY   ||
// ||   :   "He said, \"Oh don't let the Lord be angry, and I will speak. What if there are thirty found there?\"       : || [C.5] 3RD_TXT   ||
// ||   :    He said, \"I will not do it, if I find thirty there.\""                                                    : || [C.5] 3RD_TXT+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
