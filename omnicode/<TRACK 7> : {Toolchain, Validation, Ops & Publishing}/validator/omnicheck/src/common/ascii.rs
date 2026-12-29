// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 7 Rung 2A ASCII & Banner Helpers  | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/common/ascii.rs                                                          | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.common.ascii                                                 | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung 2A - Pure 7-Bit ASCII, CRLF, Percent-Decode & Banner Primitives                     | || [M.2] LAYER     ||
// || | @archetype     rust_lib | operational | std_only | zero_deps | zero_unsafe | tier_1_working                     | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ rust_vault_module ] | Option A 143+1 LF = 144 B | Rust 2024                           | || [M.2] ONTOLOGY  ||
// || | - - [ Group M.1.1.b: Version, Coordinate & Provenance ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.b   ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-25                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-25                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Rust Seams ([MIN/REQ]) ]------------------------------------ | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Clean-Room Track 7 Validator (`omnicheck`)                                              | || [M.4] SYSTEM    ||
// || | @role          Enforce 7-Bit ASCII Floor, Unix LF, Safe `%XX` Decoding & 80-Col Banner Guards                   | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-2A ASCII Leaf)                               | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(N) single-pass byte scan per buffer; O(1) static calipers & Proof Sheet                        | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0x00 | IDEAL=0x7F (7-bit) | MAX=100 Active Cols                             | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: common/mod.rs | below: error/mod.rs (0x0002) | consumers: lex, vault, core, auditors     | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Zero upward imports (`crate::error` only; strictly beneath Rung 3 `core.rs`).                 | || [M.6] INVAR 2   ||
// || |                3. Rejects octets > 0x7F (0501), CR 0x0D (0502) & >80-col `====` banners (0503) cleanly.         | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Ezra 4:18                                                                                      : || [Z:-1] KJV (0)  ||
// ||   :   "The letter which ye sent unto us hath been plainly read before me."                                        : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web 2 Corinthians 3:12                                                                             : || [Z:-1] WEB (+1) ||
// ||   :   "Having therefore such a hope, we use great boldness of speech,"                                            : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C49.221[++-0+]] (Ezra 4:18) | [C118.188[+-+++]] (2 Corinthians 3:12) dual-witness coordinates : || [Z:-1] ANCHOR   ||
// ||   : @principle     Plainly readable letters and clear speech anchor every file on pure 7-bit ASCII ground         : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:298d44dc01e2a304cf1e166d:ae12c0dfaea7813afa0ba1fc5ebf3c1522c9f9879fa0ed11      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Checks that every file stays plain 7-bit text with clean Unix line endings and       : || [M.8] HUMAN     ||
// ||   :     readable 80-column divider bars so files look identical across every editor and rescue console.           : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Centralizes `find_non_ascii`, `find_carriage_return`, `url_decode_ascii`, and  : || [M.8] INTERMED  ||
// ||   :     `banner_line_over_limit*` at Rung 2A (`0x01`) beneath `core.rs`, `lex.rs`, `vault.rs`, and all auditors.  : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Zero-dep Rung-2A leaf chaining Rung-1 `ERROR_SEALED` in O(1),         : || [M.8] ENGINE    ||
// ||   :     emitting 20B `AsciiFlightCard` + 16B `AsciiProofSheet` PODs & `E-CORE-0501..0504` Tryte5 DAR tags.        : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, bounded Rust ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.      : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | 7-Bit ASCII & Banner Axioms       | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Mod Doc | O.2 Firewall | O.3 Pins | O.4 Types & PODs | O.5 Model | O.6 Gate     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Rung-2A ASCII Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-------------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Zero-dep Rung-2A 7-bit ASCII, CRLF & banner ruler ontology (`O.1..O.6`).          | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc       : Multi-line `/*! ... */` docs mapping `E-CORE-0501..0504` codes.     | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Downward Firewall    : Strictly Rung-1 `crate::error` imports (zero upward dependencies).  | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Immutable Byte Pins  : Rev 5, `0x7F`/`0x0A`/`0x0D`, `80`/`100` cols & `0x01` baton bit.    | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Types, PODs & Codes  : `AsciiStatus`, 20B Card, 16B ProofSheet & `DIAG_ASCII_*` presets.   | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Documentation & Rung-2A Diagnostic Charter | Z=0 THRESHOLD ]------------------------------------+ || [O.1] CRATE_DOC ||
// || | DOC: WHAT - Documents 7-bit ASCII byte scanning, Unix LF checks, `%XX` clamping, and `E-CORE-0501..0504`.       | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps foundational byte and column hygiene cleanly grounded below `core.rs`, `lex.rs`, and `vault`. | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Uses Option A multi-line docstring window (`/*!` .. ` */` on rail) keeping `cargo doc` clean.       | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Option A Module Rustdoc ([MIN/REQ]) ]------------------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Inner Module Documentation & Rung-2A Diagnostic Map ] - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Pure 7-bit ASCII byte scanners, Unix LF checks, safe `%XX` decoder, and 80-col banner guards.
 *
 * ### For Everyday Builders & Non-Programmers
 * Verifies that every OmniCode document, manifest, and source file uses clean 7-bit ASCII text,
 * Unix `\n` line endings, and tidy 80-column divider bars without hidden control bytes.
 *
 * ### For Systems Programmers & CPI-SI DAR Agents
 * Stands as Rung `2A` (leaf baton `0x01` inside `src/common/`) strictly above sealed Rung `1`
 * (`src/error/`, `0x0002`) and strictly below Rung `3` (`src/core.rs`). Exposes zero-panic byte
 * predicates, a 20-byte `#[repr(C)]` [`AsciiFlightCard`], and a 16-byte [`AsciiProofSheet`].
 *
 * ### Module Diagnostic & DAR Codes
 * - `[E-CORE-0501 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: Non-ASCII octet `> 0x7F`.
 * - `[E-CORE-0502 | Tryte5 249/0xF9 TrapBounds    | -1:ROLLBACK]`: Carriage return `0x0D` (`\r`).
 * - `[E-CORE-0503 | Tryte5 249/0xF9 TrapBounds    | -1:ROLLBACK]`: `====` banner exceeds limit.
 * - `[E-CORE-0504 | Tryte5 243/0xF3 Halt          | NULL:HALT]`: Rung-1 baton or self-audit trip.
 */                                                                                                                  // | || [O.1] MOD_DOC   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Downward-Only Import Firewall | Z=0 FIREWALL ]---------------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits strictly sealed Rung-1 `crate::error` bindings with zero upward crate dependencies.          | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Preserves strict downward DAG (`error 0x0002 -> common::ascii 0x01`) beneath Rung 3 `core.rs`.      | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports only inside `O.2.1` with zero leakage into Blocks 3, 4, or 5.                | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Sealed Rung-1 Diagnostic Imports ([MIN/REQ]) ]----------------------------------------------------- | || [O.2.1] CORE_FW ||
// || | - - [ Group O.2.1.a: Tryte5 Trunks, Diagnostic Codes & Rung-1 Baton Bindings ] - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
use crate::error::{                                                                                                  // | || [O.2] USE_E1    ||
    ERROR_SEALED, Tryte5Trunk, codes_static_proof,                                                                   // | || [O.2] USE_E2    ||
};                                                                                                                 // ==| || [O.2] USE_EE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Byte-Floor, Line-Ending, Column & Baton Pins | Z=0 PINS ]------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, 7-bit ceiling `0x7F`, LF `0x0A`, CR `0x0D`, `80`/`100` cols, `16` run & `0x01` baton.  | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates magic byte thresholds and column numbers across `common/`, `core.rs`, and all auditors.  | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Verified compile-time in Block 4 `A.1` const assertions alongside `ERROR_SEALED == 1`.              | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Interface Revision, ASCII Byte Constants & Column Rulers ([MIN/REQ]) ]----------------------------- | || [O.3.1] ABI_PIN ||
// || | - - [ Group O.3.1.a: Rev 5, Baton 0x01, 7-Bit Ceiling, LF/CR & [80, 100] Rulers ] - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
/**
 * Module interface ABI revision pin for `common::ascii` (`Rev 5`).
 *
 * # Value & Invariants
 * - Fixed at `5` (`u32`), checked compile-time in Block 4 `A.1` and stamped onto every
 *   [`AsciiFlightCard::rev`] before Block 5 `C.4` [`can_commit_ascii_card`] clears commit.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0504 | Tryte5 243/0xF3 Halt | NULL:HALT]`: stamped rev drift or self-audit trip.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const ASCII_INTERFACE_REV: u32 = 5;                                                                            // ==| || [PIN] REV=5     ||
/**
 * Earned child baton bit assigned to Rung-2A `common::ascii` inside `src/common/mod.rs` (`0x01`).
 *
 * # Value & Invariants
 * - Single-bit power-of-two mask (`0x01`), disjoint from sibling Rung-2B..2E batons
 *   (`0x02 | 0x04 | 0x08 | 0x10`) and released only when `AsciiProofSheet` holds valid.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0504 | Tryte5 243/0xF3 Halt | NULL:HALT]`: withheld to `0` on self-audit fault.
 */                                                                                                                  // | || [O.3] DOC_BTN   ||
pub const ASCII_BATON_BIT: u32 = 0x01;                                                                             // ==| || [PIN] BATON=01  ||
/**
 * Inclusive 7-bit ASCII octet ceiling (`0x7F` / `127`).
 *
 * # Value & Invariants
 * - Fixed at `0x7F` (`u8`); every octet `<= 0x7F` passes [`is_plain_ascii_byte`], while any
 *   octet `>= 0x80` (smart quotes, UTF-8 glyphs, raw binary) fails closed.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0501 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: octet exceeds `0x7F`.
 */                                                                                                                  // | || [O.3] DOC_MAX   ||
pub const ASCII_PRINTABLE_MAX: u8 = 0x7F;                                                                          // ==| || [PIN] MAX=0x7F  ||
/**
 * Canonical Unix newline terminator octet (`0x0A` / `'\n'`) required by Option A `143+1 LF`.
 *
 * # Value & Invariants
 * - Fixed at `b'\n'` (`0x0A`); increments 1-based line counters inside [`find_non_ascii`]
 *   and [`find_carriage_return`] without heap allocation.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0502 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: paired with forbidden `0x0D`.
 */                                                                                                                  // | || [O.3] DOC_LF    ||
pub const ASCII_LF_BYTE: u8 = b'\n';                                                                                 // | || [PIN] LF=0x0A   ||
/**
 * Forbidden carriage-return octet (`0x0D` / `'\r'`) violating Unix `143+1 LF = 144 B` records.
 *
 * # Value & Invariants
 * - Fixed at `b'\r'` (`0x0D`), distinct from [`ASCII_LF_BYTE`] (`0x0A`) and strictly banned
 *   across tracked source, schemas, and documentation buffers.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0502 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: emitted on `0x0D` hit.
 */                                                                                                                  // | || [O.3] DOC_CR    ||
pub const ASCII_CR_BYTE: u8 = b'\r';                                                                                 // | || [PIN] CR=0x0D   ||
/**
 * Canonical width of structural `====` comment banners (`80` columns, `[STANDARD BEDROCK]`).
 *
 * # Value & Invariants
 * - Fixed at `80` (`usize`), strictly `<= MAX_LINE_COLS` (`100`) so block dividers align
 *   cleanly in split panes, rescue serial TTYs, and Sovereign Vellum vault walls.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0503 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: unframed banner exceeds `80`.
 */                                                                                                                  // | || [O.3] DOC_BNR   ||
pub const BANNER_COLS: usize = 80;                                                                                 // ==| || [PIN] BNR=80    ||
/**
 * Maximum permitted column width for normal code, TOML lines, and comment prose (`100` cols).
 *
 * # Value & Invariants
 * - Fixed at `100` (`usize`), strictly `>= BANNER_COLS` (`80`), shared by `lex.rs`, `vault.rs`,
 *   `core.rs`, and all Block `1..5` auditors.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0503 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: prose/banner line width breach.
 */                                                                                                                  // | || [O.3] DOC_MLC   ||
pub const MAX_LINE_COLS: usize = 100;                                                                              // ==| || [PIN] MAX=100   ||
/**
 * Minimum consecutive `=` characters classifying a comment line as a structural divider banner.
 *
 * # Value & Invariants
 * - Fixed at `16` (`usize`), checked by [`banner_line_over_limit_with`] so ordinary `==`
 *   operators inside prose comments never trigger false divider-width alerts.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0503 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: banner run over ceiling.
 */                                                                                                                  // | || [O.3] DOC_RUN   ||
pub const BANNER_MIN_EQ_RUN: usize = 16;                                                                             // | || [PIN] RUN=16    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Quad-State Status, 20B Flight Card, 16B Proof Sheet & Diagnostic Presets | Z=0 ONTOLOGY ]--------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `AsciiStatus`, 20B `AsciiFlightCard`, 16B `AsciiProofSheet` & `DIAG_ASCII_*` re-exports.    | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Pairs zero-padding stack PODs with Tryte5-aligned DAR tags for deterministic Rung-2A reporting.     | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `O.4.1` locks enum/POD layouts; `O.4.2` re-exports `E-CORE-0501..0504` from `crate::error`.         | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Quad-State AsciiStatus, 20B Flight Card & 16B Proof Sheet ([MIN/REQ]) ]---------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: AsciiStatus Enum & 20B AsciiFlightCard POD ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
/**
 * Quad-state T4 outcome governing `common::ascii` buffer hygiene and Flight Card synthesis.
 *
 * # Variants
 * - `Proceed (+1)`: buffer holds pure 7-bit ASCII with Unix LF endings.
 * - `Await (0)`: optional buffer absent (`None`) or empty standby slice.
 * - `Rollback (-1)`: non-ASCII octet, CR `0x0D`, or divider banner width overflow.
 * - `Halt (-2)`: Rung-1 `ERROR_SEALED` or Block 4 self-audit invariant tripped closed.
 *
 * # ABI & Memory Layout
 * - `#[repr(i8)]`, exact size `1` byte, alignment `1` (pinned in Block 4 `A.1`).
 *
 * # Invariants
 * - Discriminants match the universal Track 0 T4 lattice (`+1`, `0`, `-1`, `-2`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0501 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: non-ASCII octet `> 0x7F`.
 * - `[E-CORE-0502 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: carriage return `0x0D`.
 * - `[E-CORE-0503 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: `====` banner exceeds limit.
 * - `[E-CORE-0504 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Rung-1 seal or self-audit trip.
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum AsciiStatus {                                                                                               // | || [O.4] ST_DEF    ||
    /**
     * Pure 7-bit ASCII buffer with zero carriage returns (`+1:PROCEED`).
     */                                                                                                              // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /**
     * Optional buffer absent (`None`) or resting calmly as empty standby (`0:AWAIT`).
     */                                                                                                              // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /**
     * Non-ASCII byte (`0501`), CR `0x0D` (`0502`), or banner overflow (`0503`) (`-1:ROLLBACK`).
     */                                                                                                              // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /**
     * Rung-1 baton missing or self-audit invariant failed closed (`E-CORE-0504`, `NULL:HALT`).
     */                                                                                                              // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/**
 * Fixed 20-byte `#[repr(C)]` zero-padding Flight Card POD emitted by Block 5 `C.1`.
 *
 * # Fields
 * - `rev`, `baton_mask`, `fault_line`: ABI rev (`5`), earned baton (`0x01`), 1-based fault line.
 * - `dar_code`, `bad_byte`, `tryte5_trunk`: DAR subcode (`0 | 501..=504`), bad byte, Tryte5 tag.
 * - `macro_cpi`, `micro_si`, `empty_buf`, `reserved`: dual-rail T4 verdicts, empty flag, pad.
 *
 * # ABI & Memory Layout
 * - `#[repr(C)]`, exact size `20` bytes, alignment `4`, zero hidden padding:
 *   `4 + 4 + 4 + 2 + 1 + 1 + 1 + 1 + 1 + 1 = 20` bytes (pinned statically in Block 4 `A.1`).
 *
 * # Invariants
 * - `baton_mask` is non-zero (`0x01`) iff `macro_cpi == 1 && micro_si >= 0 && dar_code == 0`.
 * - `reserved` is always `0`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0501..0504 | Tryte5 243..251]`: carried in `dar_code` and `tryte5_trunk`.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct AsciiFlightCard {                                                                                         // | || [O.4] FC_DEF    ||
    /**
     * Interface revision stamped by preflight (`ASCII_INTERFACE_REV == 5`).
     */                                                                                                              // | || [O.4] FC_F1     ||
    pub rev: u32,                                                                                                    // | || [POD] REV       ||
    /**
     * Earned Rung-2A baton (`ASCII_BATON_BIT = 0x01`) when `>= 0:AWAIT`, else `0x00`.
     */                                                                                                              // | || [O.4] FC_F2     ||
    pub baton_mask: u32,                                                                                             // | || [POD] BATON     ||
    /**
     * 1-based line number of the first ASCII or CRLF violation (`0` when clean or absent).
     */                                                                                                              // | || [O.4] FC_F3     ||
    pub fault_line: u32,                                                                                             // | || [POD] LINE      ||
    /**
     * Module DAR subcode (`0` when clean, or `501..=504` matching `E-CORE-0501..0504`).
     */                                                                                                              // | || [O.4] FC_F4     ||
    pub dar_code: u16,                                                                                               // | || [POD] DAR_CODE  ||
    /**
     * Offending byte value (`> 0x7F` or `0x0D`), or `0` when clean or absent.
     */                                                                                                              // | || [O.4] FC_F5     ||
    pub bad_byte: u8,                                                                                                // | || [POD] BAD_BYTE  ||
    /**
     * Active Track 0 Tryte5 sentinel trunk byte (`243..=255`).
     */                                                                                                              // | || [O.4] FC_F6     ||
    pub tryte5_trunk: u8,                                                                                            // | || [POD] TRYTE5    ||
    /**
     * Macro `CPI-` rail ground clarity (`+1` self-audit clear, `-2` tripwire).
     */                                                                                                              // | || [O.4] FC_F7     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /**
     * Micro `-SI` rail verdict (`+1/0/-1/-2` matching [`AsciiStatus`]).
     */                                                                                                              // | || [O.4] FC_F8     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /**
     * Standby indicator (`1` when input was `None` or empty `&[]`, else `0`).
     */                                                                                                              // | || [O.4] FC_F9     ||
    pub empty_buf: u8,                                                                                               // | || [POD] EMPTY     ||
    /**
     * Explicit zero alignment pad byte locking exact 20-byte C-ABI size (`0`).
     */                                                                                                              // | || [O.4] FC_F10    ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
// || | - - [ Group O.4.1.b: 16-Byte Zero-Padding Rung-2A Proof Sheet POD ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.b   ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Rung-2A Proof Sheet POD synthesized in Block 4 `A.5`.
 *
 * Interlocks downward on sealed Rung 1 (`ERROR_SEALED == 1 && codes_static_proof()`) before
 * evaluating Block 4 criteria once (`1x`) and releasing or withholding `earned_baton`.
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
 * - `[E-CORE-0501..0504 | Tryte5 243..251]`: surfaced in `escalation_code` on fault.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct AsciiProofSheet {                                                                                         // | || [O.4] PS_DEF    ||
    /**
     * Earned Rung-2A baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
     */                                                                                                              // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /**
     * Four-bit pass mask across Sec 1..Sec 4 (`0x000F` when all 4 sections hold).
     */                                                                                                              // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /**
     * Zero when clean, else Rung-2A DAR subcode (`501`, `502`, `503`, or `504`).
     */                                                                                                              // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /**
     * Section 1 static caliper and Rung-1 baton verdict (`+1` or `-2`).
     */                                                                                                              // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /**
     * Section 2 non-destructive self-audit verdict (`+1` or `-2`).
     */                                                                                                              // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /**
     * Section 3 live buffer hygiene verdict (`+1`, `0`, `-1`, or `-2`).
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
// || | ---[ O.4.2: Canonical Rung-2A Diagnostic Code Re-Exports ([STD]) ]--------------------------------------------  | || [O.4.2] PRESETS ||
// || | - - [ Group O.4.2.a: ASCII, CRLF, Banner & Self-Audit Diagnostic Constants ] - - - - - - - - - - - - - - - - -  | || [GRP] O.4.2.a   ||
/**
 * Re-exports the canonical Rung-2A `common::ascii` diagnostic codes from Rung 1 `crate::error`.
 *
 * # Diagnostic & DAR Codes
 * - `DIAG_ASCII_NON_ASCII`: `[E-CORE-0501 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`
 * - `DIAG_ASCII_CRLF`: `[E-CORE-0502 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`
 * - `DIAG_ASCII_BANNER_OVER`: `[E-CORE-0503 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`
 * - `DIAG_ASCII_SELF_AUDIT`: `[E-CORE-0504 | Tryte5 243/0xF3 Halt | NULL:HALT]`
 */                                                                                                                  // | || [O.4] DOC_501   ||
pub use crate::error::{                                                                                              // | || [O.4] D501_1    ||
    DIAG_ASCII_BANNER_OVER, DIAG_ASCII_CRLF, DIAG_ASCII_NON_ASCII, DIAG_ASCII_SELF_AUDIT,                            // | || [O.4] D501_2    ||
};                                                                                                                 // ==| || [O.4] D504_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Keeps files plain 7-bit text with clean Unix line endings and 80-column dividers.      : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Pins `BANNER_COLS=80`, `MAX_LINE_COLS=100`, `0x7F`/`0x0D` ceilings, 20B/16B      : || [O.5] INTERMED  ||
// ||   :   PODs, and `E-CORE-0501..0504` cleanly in Rung 2A so `lex`, `vault`, and `core` share one byte truth.        : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-2A leaf (`0x01`) interlocking downward on Rung-1          : || [O.5] ENGINE    ||
// ||   :   `ERROR_SEALED == 1` with zero upward `crate::core` edges and deterministic O(N) byte scanning.              : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | repr_c=true | zero_unsafe=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=5 | groups=6                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | 7-Bit ASCII, CRLF & Banner Scanners       | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Byte Scans | [B.2] URL & Banner | [B.3] Status Eval | [B.4] WHY & Contract    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]-----+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] Byte Scanners   : `is_plain_ascii_byte`, `find_non_ascii`, `find_carriage_return`. | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] URL & Banner    : `url_decode_ascii` & `banner_line_over_limit*` width guards.     | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Buffer Eval     : `eval_ascii_buffer_status` mapping bytes onto `AsciiStatus`.     | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate: Pure Y-Space scanner boundary free of tests or CLI I/O.          | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Pure 7-Bit ASCII & Unix LF Byte Scanners | Z=0 BYTE_FLOOR ]-----------------------------------+ || [B.1] BYTES     ||
// || | DOC: WHAT - Scans raw byte slices for non-ASCII octets (`> 0x7F`) and carriage returns (`0x0D` / `\r`).         | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Catches smart quotes, em-dashes, UTF-8 drift & Windows CRLF before any parser inspects source text. | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Single-pass 1-based line counting over `&[u8]` with zero allocation and zero panics.                | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Zero-Panic Octet & Line-Ending Predicates ([MIN/REQ]) ]-------------------------------------------- | || [B.1.1] SCANS   ||
// || | - - [ Group B.1.1.a: Plain-ASCII Predicates & CR Scanner ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
/**
 * Returns `true` when `b` falls within the 7-bit ASCII byte corridor (`0x00..=0x7F`).
 *
 * # Arguments
 * - `b`: Raw byte octet to inspect against [`ASCII_PRINTABLE_MAX`] (`0x7F`).
 *
 * # Returns
 * - `true` when `b <= 0x7F`; `false` for any high-bit byte (`0x80..=0xFF`).
 *
 * # Panics & Invariants
 * - Never panics; pure `const fn`, `O(1)` byte comparison.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0501 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: `false` flags non-ASCII.
 */                                                                                                                  // | || [B.1] DOC_ASC   ||
#[must_use]                                                                                                          // | || [B.1] MU_ASC    ||
pub const fn is_plain_ascii_byte(b: u8) -> bool {                                                                    // | || [B.1] FN_ASC    ||
    b <= ASCII_PRINTABLE_MAX                                                                                       // ==| || [B.1] ASC_RET   ||
}                                                                                                                    // | || [B.1] FN_ASCE   ||
/**
 * Scans raw file bytes for the first non-7-bit-ASCII octet (`> 127`).
 *
 * Returns `Some((line_number, byte_value))` using 1-based line counting so editors jump straight
 * to accidental smart quotes, em-dashes, or UTF-8 glyphs.
 *
 * # Arguments
 * - `bytes`: Raw file or buffer byte slice to scan linearly.
 *
 * # Returns
 * - `Some((line, byte))` on the first octet `> 0x7F` (1-based line index); `None` when clean.
 *
 * # Panics & Invariants
 * - Never panics; zero heap allocation, single-pass `O(bytes.len())`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0501 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: `Some((line, byte))` hit.
 */                                                                                                                  // | || [B.1] DOC_FNA   ||
#[must_use]                                                                                                          // | || [B.1] MU_FNA    ||
pub fn find_non_ascii(bytes: &[u8]) -> Option<(usize, u8)> {                                                         // | || [B.1] FN_FNA    ||
    let mut line = 1usize;                                                                                           // | || [B.1] FNA_LN    ||
    for &b in bytes {                                                                                                // | || [B.1] FNA_LP    ||
        if b == ASCII_LF_BYTE {                                                                                      // | || [B.1] FNA_LF    ||
            line += 1;                                                                                               // | || [B.1] FNA_INC   ||
        } else if !is_plain_ascii_byte(b) {                                                                          // | || [B.1] FNA_BAD   ||
            return Some((line, b));                                                                                  // | || [B.1] FNA_HIT   ||
        }                                                                                                            // | || [B.1] FNA_IF    ||
    }                                                                                                                // | || [B.1] FNA_LPE   ||
    None                                                                                                           // ==| || [B.1] FNA_OK    ||
}                                                                                                                    // | || [B.1] FN_FNAE   ||
/**
 * Scans raw bytes for carriage return (`0x0D` / `\r`), returning the 1-based line number.
 *
 * # Arguments
 * - `bytes`: Raw file or buffer byte slice checked for Windows CRLF endings.
 *
 * # Returns
 * - `Some(line)` on the first `0x0D` byte (1-based line index); `None` when Unix LF-clean.
 *
 * # Panics & Invariants
 * - Never panics; zero heap allocation, single-pass `O(bytes.len())`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0502 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: `Some(line)` carriage return.
 */                                                                                                                  // | || [B.1] DOC_FCR   ||
#[must_use]                                                                                                          // | || [B.1] MU_FCR    ||
pub fn find_carriage_return(bytes: &[u8]) -> Option<usize> {                                                         // | || [B.1] FN_FCR    ||
    let mut line = 1usize;                                                                                           // | || [B.1] FCR_LN    ||
    for &b in bytes {                                                                                                // | || [B.1] FCR_LP    ||
        if b == ASCII_LF_BYTE {                                                                                      // | || [B.1] FCR_LF    ||
            line += 1;                                                                                               // | || [B.1] FCR_INC   ||
        } else if b == ASCII_CR_BYTE {                                                                               // | || [B.1] FCR_BAD   ||
            return Some(line);                                                                                       // | || [B.1] FCR_HIT   ||
        }                                                                                                            // | || [B.1] FCR_IF    ||
    }                                                                                                                // | || [B.1] FCR_LPE   ||
    None                                                                                                           // ==| || [B.1] FCR_OK    ||
}                                                                                                                    // | || [B.1] FN_FCRE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> 7-Bit Percent-Decoder & Structural Banner Width Guards | Z=0 DECODER ]----------------------+ || [B.2] DECODER   ||
// || | DOC: WHAT - Decodes `%XX` ASCII link escapes cleanly and detects `====` divider banners exceeding column limits.| || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Clamping `%XX` to `<= 0x7F` prevents link resolution from smuggling UTF-8 bytes into path lookups.  | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Single-pass `url_decode_ascii` + parameterized `banner_line_over_limit_with` / 80-col wrapper.      | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Clamped ASCII URL Decoder & Banner Width Checkers ([MIN/REQ]) ]------------------------------------ | || [B.2.1] URL_BNR ||
// || | - - [ Group B.2.1.a: Safe %XX Clamping & 80-Col Divider Limiters ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
/**
 * Decodes `%XX` ASCII escape sequences inside local AsciiDoc or Markdown file links.
 *
 * High bytes (`val > 127`) remain percent-encoded verbatim so link resolution never introduces
 * non-ASCII bytes into checked filesystem paths.
 *
 * # Arguments
 * - `raw`: Raw URL or link target slice potentially containing `%XX` hex escapes.
 *
 * # Returns
 * - Owned `String` with valid 7-bit `%00..%7F` escapes decoded and high-bit or malformed `%`
 *   sequences preserved verbatim.
 *
 * # Panics & Invariants
 * - Never panics; `O(raw.len())` single pass guaranteeing pure 7-bit output for ASCII inputs.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0501 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: blocks `%80..%FF` smuggling.
 */                                                                                                                  // | || [B.2] DOC_URL   ||
#[must_use]                                                                                                          // | || [B.2] MU_URL    ||
pub fn url_decode_ascii(raw: &str) -> String {                                                                       // | || [B.2] FN_URL    ||
    let bytes = raw.as_bytes();                                                                                      // | || [B.2] URL_B     ||
    let mut out = String::with_capacity(raw.len());                                                                  // | || [B.2] URL_OUT   ||
    let mut i = 0usize;                                                                                              // | || [B.2] URL_I     ||
    while i < bytes.len() {                                                                                          // | || [B.2] URL_LP    ||
        if bytes[i] == b'%'                                                                                          // | || [B.2] URL_PCT   ||
            && i + 2 < bytes.len()                                                                                   // | || [B.2] URL_LEN   ||
            && let Ok(hex) = std::str::from_utf8(&bytes[i + 1..i + 3])                                               // | || [B.2] URL_HEX   ||
            && let Ok(val) = u8::from_str_radix(hex, 16)                                                             // | || [B.2] URL_VAL   ||
            && is_plain_ascii_byte(val)                                                                              // | || [B.2] URL_7B    ||
        {                                                                                                            // | || [B.2] URL_OB    ||
            out.push(val as char);                                                                                   // | || [B.2] URL_PUSH  ||
            i += 3;                                                                                                  // | || [B.2] URL_ADV   ||
            continue;                                                                                                // | || [B.2] URL_CONT  ||
        }                                                                                                            // | || [B.2] URL_OE    ||
        out.push(bytes[i] as char);                                                                                  // | || [B.2] URL_RAW   ||
        i += 1;                                                                                                      // | || [B.2] URL_INC   ||
    }                                                                                                                // | || [B.2] URL_LPE   ||
    out                                                                                                            // ==| || [B.2] URL_RET   ||
}                                                                                                                    // | || [B.2] FN_URLE   ||
/**
 * Returns `Some(len)` if a comment `====` structural banner exceeds `banner_cols`.
 *
 * # Arguments
 * - `line`: Single source or documentation line slice inspected for `====` comment banners.
 * - `banner_cols`: Inclusive column limit for unframed structural divider banners.
 *
 * # Returns
 * - `Some(line.len())` when `line` strips to `>= 16` pure `=` characters and exceeds
 *   `banner_cols`; otherwise `None`.
 *
 * # Panics & Invariants
 * - Never panics; zero heap allocation, `O(line.len())` scan against [`BANNER_MIN_EQ_RUN`].
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0503 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: `Some(len)` banner overflow.
 */                                                                                                                  // | || [B.2] DOC_BNW   ||
#[must_use]                                                                                                          // | || [B.2] MU_BNW    ||
pub fn banner_line_over_limit_with(line: &str, banner_cols: usize) -> Option<usize> {                                // | || [B.2] FN_BNW    ||
    let stripped = line.trim_start_matches("//").trim_start_matches('#').trim();                                     // | || [B.2] BNW_STR   ||
    if stripped.len() >= BANNER_MIN_EQ_RUN                                                                           // | || [B.2] BNW_C1    ||
        && stripped.bytes().all(|b| b == b'=')                                                                       // | || [B.2] BNW_C2    ||
        && line.len() > banner_cols                                                                                  // | || [B.2] BNW_C3    ||
    {                                                                                                                // | || [B.2] BNW_OB    ||
        return Some(line.len());                                                                                     // | || [B.2] BNW_HIT   ||
    }                                                                                                                // | || [B.2] BNW_OE    ||
    None                                                                                                           // ==| || [B.2] BNW_OK    ||
}                                                                                                                    // | || [B.2] FN_BNWE   ||
/**
 * Returns `Some(len)` if a comment `====` structural banner exceeds [`BANNER_COLS`] (`80`).
 *
 * # Arguments
 * - `line`: Single source or documentation line slice inspected against default `80` cols.
 *
 * # Returns
 * - `Some(line.len())` when `line` is an `====` divider exceeding `80` cols; else `None`.
 *
 * # Panics & Invariants
 * - Never panics; thin zero-allocation wrapper delegating to [`banner_line_over_limit_with`].
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0503 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: `Some(len)` banner overflow.
 */                                                                                                                  // | || [B.2] DOC_BNR   ||
#[must_use]                                                                                                          // | || [B.2] MU_BNR    ||
pub fn banner_line_over_limit(line: &str) -> Option<usize> {                                                         // | || [B.2] FN_BNR    ||
    banner_line_over_limit_with(line, BANNER_COLS)                                                                 // ==| || [B.2] BNR_RET   ||
}                                                                                                                    // | || [B.2] FN_BNRE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Quad-State Buffer Hygiene Classifier | Z=0 PROTOCOL SURFACE ]----------------------------+ || [B.3] DISPATCH  ||
// || | DOC: WHAT - Classifies `Option<&[u8]>` into `(AsciiStatus, fault_line, bad_byte, dar_code)` with zero panic.    | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Separates pure Y-Space buffer classification from Block 4 Proof Sheets and Block 5 commit gates.    | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - `None` yields `Await`; non-ASCII yields `501`; CR `0x0D` yields `502`; clean ASCII yields `Proceed`.| || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Stack-Only Buffer Hygiene Evaluator ([STD]) ]------------------------------------------------------ | || [B.3.1] EVAL_FN ||
// || | - - [ Group B.3.1.a: Non-ASCII-First, CR-Second Quad-State Classification ] - - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
/**
 * Evaluates an optional byte buffer into `(AsciiStatus, fault_line, bad_byte, dar_code)`.
 *
 * # Arguments
 * - `bytes`: Optional byte slice (`None` yields calm standby `0:AWAIT`).
 *
 * # Returns
 * - `(AsciiStatus::Await, 0, 0, 0)` on `None`.
 * - `(AsciiStatus::Rollback, line, byte, 501)` on first non-ASCII octet (`> 0x7F`).
 * - `(AsciiStatus::Rollback, line, 0x0D, 502)` on first carriage return (`\r`).
 * - `(AsciiStatus::Proceed, 0, 0, 0)` on pure 7-bit ASCII with Unix LF endings.
 *
 * # Panics & Invariants
 * - Never panics; clamps 1-based line indices via `u32::try_from(...).unwrap_or(u32::MAX)`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0501 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: non-ASCII octet hit.
 * - `[E-CORE-0502 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: carriage return `0x0D` hit.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub fn eval_ascii_buffer_status(bytes: Option<&[u8]>) -> (AsciiStatus, u32, u8, u16) {                               // | || [B.3] FN_EV     ||
    let Some(buf) = bytes else {                                                                                     // | || [B.3] EV_NONE   ||
        return (AsciiStatus::Await, 0, 0, 0);                                                                        // | || [B.3] EV_AW     ||
    };                                                                                                               // | || [B.3] EV_NE     ||
    if let Some((ln, bad)) = find_non_ascii(buf) {                                                                   // | || [B.3] EV_NA     ||
        let line_u32 = u32::try_from(ln).unwrap_or(u32::MAX);                                                        // | || [B.3] EV_LN1    ||
        return (AsciiStatus::Rollback, line_u32, bad, 501);                                                          // | || [B.3] EV_501    ||
    }                                                                                                                // | || [B.3] EV_NAE    ||
    if let Some(ln) = find_carriage_return(buf) {                                                                    // | || [B.3] EV_CR     ||
        let line_u32 = u32::try_from(ln).unwrap_or(u32::MAX);                                                        // | || [B.3] EV_LN2    ||
        return (AsciiStatus::Rollback, line_u32, ASCII_CR_BYTE, 502);                                                // | || [B.3] EV_502    ||
    }                                                                                                                // | || [B.3] EV_CRE    ||
    (AsciiStatus::Proceed, 0, 0, 0)                                                                                // ==| || [B.3] EV_OK     ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Catches hidden fancy quotes, Windows line endings, and oversized divider bars cleanly. : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Hosts `find_non_ascii`, `find_carriage_return`, `url_decode_ascii`, and banner   : || [B.4] INTERMED  ||
// ||   :   checkers in Rung 2A so `core.rs`, `lex.rs`, `vault.rs`, and auditors share one zero-panic implementation.   : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-2A `rust_body.lib` boundary (`no_leak=true`) keeping all  : || [B.4] ENGINE    ||
// ||   :   unit tests strictly in Block 4 and all Flight Card / Commit gates strictly in Block 5.                      : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | archetype=operational | subsystems=3 | zero_deps=true                    : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri | schema_tier=standard                         : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ subsections=3 | groups=3                                                                      : || [B.4] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Rung-2A ASCII 4x4 Bench | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Rung-2A ASCII DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]-------------------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.lib : Rung-2A ASCII calipers, self-audit, Signal Triad, unit tests & 16B Proof Sheet.      | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 7 compile-time calipers pinning Rung-1 seal, 0x7F/0x0D, 80/100 & 20B/16B POD.| || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `ascii_self_audit` proving clean pass + non-ASCII/CRLF/banner/URL traps.     | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `ascii_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP` pointers.        | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Unit Suite  : 4-section `#[cfg(test)]` suite verifying C.2 projection & C.4 commit gates.  | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `ascii_static_proof` & `ascii_proof_sheet` (16B POD, 1x eval).    | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`AUDIT --> CLOSING`).                  | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED (ASCII) | 0:AWAIT (None) | -1:ROLLBACK (0501..0503) | NULL:HALT (0504).                | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (7 Compile-Time ASCII & POD Calipers) | Z=0 CALIBERS ]----------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks 7 compile-time assertions across Rung-1 `ERROR_SEALED`, byte constants, rulers & POD sizes.   | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops silent ABI, ruler, or Rung-1 dependency drift at compile time (`0ms` test runtime).           | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluated by `rustc` before any test or caller runs; zero runtime overhead.                         | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Revision, Byte-Floor, Ruler & Layout Assertions ([MIN/REQ]) ]------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Seven Zero-Cost Compile-Time Rung-2A Calipers ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(ERROR_SEALED == 1 && codes_static_proof());                                                  // ==| || [A.1] R1_SEAL   ||
const _: () = assert!(ASCII_INTERFACE_REV == 5 && ASCII_BATON_BIT == 0x01);                                        // ==| || [A.1] REV_PIN   ||
const _: () = assert!(ASCII_PRINTABLE_MAX == 127 && ASCII_LF_BYTE == 10 && ASCII_CR_BYTE == 13);                   // ==| || [A.1] BYTE_PIN  ||
const _: () = assert!(BANNER_COLS == 80 && MAX_LINE_COLS == 100 && BANNER_MIN_EQ_RUN == 16);                       // ==| || [A.1] COL_PIN   ||
const _: () = assert!(core::mem::size_of::<AsciiFlightCard>() == 20);                                              // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<AsciiProofSheet>() == 16);                                              // ==| || [A.1] PS_SIZE   ||
const _: () = assert!(                                                                                               // | || [A.1] T4_OPEN   ||
    (AsciiStatus::Proceed as i8) == 1 && (AsciiStatus::Await as i8) == 0                                             // | || [A.1] T4_POS    ||
        && (AsciiStatus::Rollback as i8) == -1 && (AsciiStatus::Halt as i8) == -2                                    // | || [A.1] T4_NEG    ||
);                                                                                                                 // ==| || [A.1] T4_PIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive ASCII Self-Audit) | Z=0 RUNTIME PROBE ]-------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Runs `ascii_self_audit` proving clean ASCII acceptance and fault inversion on high bytes & CRLF.    | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures non-ASCII octets, CRLF, over-80 banners, or `%80` escapes never slip past silently.         | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Pure in-memory checks invoked by Block 4 `A.3`/`A.5` and `common/mod.rs` hub verification.          | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive Byte-Floor & Decoder Self-Audit ([MIN/REQ]) ]-------------------------------------- | || [A.2.1] PROBES  ||
// || | - - [ Group A.2.1.a: Nominal Acceptance & Adversarial Trap Inversion ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * Executes a non-destructive self-audit verifying ASCII, CRLF, URL decode, and banner guards.
 *
 * # Arguments
 * - None; exercises nominal ASCII, high-byte `0xFF`, CRLF `\r\n`, `%XX` clamping, 80/81-col
 *   banners, and `DIAG_ASCII_*` subcode invariants purely in memory.
 *
 * # Returns
 * - `Ok(())` when every Rung-2A byte-floor and banner invariant holds cleanly.
 *
 * # Errors
 * - Returns `Err(&'static str)` tagged `[E-CORE-0504]` if any nominal or negative guard drifts.
 *
 * # Panics & Invariants
 * - Never panics; non-destructive, zero filesystem I/O.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0504 | Tryte5 243/0xF3 Halt | NULL:HALT]`: byte or banner self-audit trip.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn ascii_self_audit() -> Result<(), &'static str> {                                                              // | || [A.2] SELF      ||
    let b80 = format!("// {}", "=".repeat(77));                                                                      // | || [A.2] SA_B80    ||
    let b81 = format!("// {}", "=".repeat(78));                                                                      // | || [A.2] SA_B81    ||
    if ERROR_SEALED != 1                                                                                             // | || [A.2] SA_R1     ||
        || !codes_static_proof()                                                                                     // | || [A.2] SA_CSP    ||
        || find_non_ascii(b"plain ascii\n").is_some()                                                                // | || [A.2] SA_OK     ||
        || find_non_ascii(b"ok\n\xFF") != Some((2, 0xFF))                                                            // | || [A.2] SA_NA     ||
        || find_carriage_return(b"a\r\nb\n") != Some(1)                                                              // | || [A.2] SA_CR     ||
        || url_decode_ascii("%3CT0%3E") != "<T0>"                                                                    // | || [A.2] SA_URL1   ||
        || url_decode_ascii("guard_%80") != "guard_%80"                                                              // | || [A.2] SA_URL2   ||
        || banner_line_over_limit(&b80).is_some()                                                                    // | || [A.2] SA_BNR1   ||
        || banner_line_over_limit(&b81) != Some(81)                                                                  // | || [A.2] SA_BNR2   ||
        || DIAG_ASCII_NON_ASCII.subcode != 501                                                                       // | || [A.2] SA_D1     ||
        || DIAG_ASCII_CRLF.subcode != 502                                                                            // | || [A.2] SA_D2     ||
        || DIAG_ASCII_BANNER_OVER.subcode != 503                                                                     // | || [A.2] SA_D3     ||
        || DIAG_ASCII_SELF_AUDIT.subcode != 504                                                                      // | || [A.2] SA_D4     ||
    {                                                                                                                // | || [A.2] SA_CB     ||
        return Err("[E-CORE-0504] common::ascii self-audit failed: byte or banner guard drifted");                   // | || [A.2] SA_ERR    ||
    }                                                                                                                // | || [A.2] SA_CE     ||
    Ok(())                                                                                                         // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Assertions, Signal Triad & DAR Map | AUDIT --> CLOSING ]----------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `ascii_triad_gate` (`Catch`/`Throw`/`Tripwire`) and publishes 4-Signal Quad + `DAR_MAP`.       | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) if self-audit breaks before Block 5 emits Flight Cards or committed lengths.  | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Composes `ascii_self_audit` + `eval_ascii_buffer_status` cleanly for Block 5 Sandwich execution.    | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Live Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------- | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: Triad Interlock & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/**
 * Runs the live Signal Triad gate over `Option<&[u8]>`, returning [`AsciiStatus`].
 *
 * # Arguments
 * - `bytes`: Optional raw byte slice (`None` yields `AsciiStatus::Await`).
 *
 * # Returns
 * - [`AsciiStatus::Halt`] on self-audit failure, else [`eval_ascii_buffer_status`] verdict.
 *
 * # Panics & Invariants
 * - Never panics; fails closed (`Halt`) when [`ascii_self_audit`] fails before inspecting input.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0501 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: non-ASCII octet `> 0x7F`.
 * - `[E-CORE-0502 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: carriage return `0x0D`.
 * - `[E-CORE-0504 | Tryte5 243/0xF3 Halt | NULL:HALT]`: preflight self-audit failure.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn ascii_triad_gate(bytes: Option<&[u8]>) -> AsciiStatus {                                                       // | || [A.3] TRIAD_FN  ||
    if ascii_self_audit().is_err() {                                                                                 // | || [A.3] GATE_WIRE ||
        return AsciiStatus::Halt;                                                                                    // | || [A.3] HALT_RET  ||
    }                                                                                                                // | || [A.3] GATE_END  ||
    eval_ascii_buffer_status(bytes).0                                                                              // ==| || [A.3] DISPATCH  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Audit Signal Semantics                              | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_byte_pins@R20 | A.2=ascii_self_audit@R10 | A.3=ascii_triad_gate@R15 | A.4=unit_suite@R5      | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Four-Section Ontological Unit Suite | Z=0 UNIT_TESTS ]----------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Runs 4 inline `#[cfg(test)]` tests (Always Pass, Never Fail, Invariants & Limits, Emergence).       | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Verifies ASCII/CRLF scanning, `%XX` clamping, 80-col banners, C.2 projectors & C.4 commit gates.    | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]`; zero test symbols leak into Blocks 2, 3, or 5.              | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Inline ASCII Unit Tests ([STD]) ]----------------------------------------------------- | || [A.4.1] UNIT_MOD||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] ALLOW_IT  ||
mod tests {                                                                                                          // | || [A.4] MOD_OPEN  ||
    use super::*;                                                                                                    // | || [A.4] USE_SUPER ||
    /**
     * Sec 1 (Always Pass): verifies clean 7-bit ASCII/LF scanning, `%XX` decoding, C.1 Flight
     * Card clearance, C.2 projectors, and C.4 commit (`B.1`/`B.2`/`C.1`/`C.2`/`C.4`).
     *
     * # Arguments
     * - None (`#[test]` harness entry point).
     *
     * # Returns
     * - `()` on assertion success.
     *
     * # Panics & Invariants
     * - Panics via `assert*!` if clean ASCII bytes fail scanning, projection, or commit.
     *
     * # Diagnostic & DAR Codes
     * - `[E-CORE-0501..0504 | Tryte5 243..251]`: verifies clean `+1:PROCEED` (`Tryte5 246`).
     */                                                                                                              // | || [A.4] T1_DOC    ||
    #[test]                                                                                                          // | || [A.4] T1_ATTR   ||
    fn test_ascii_sec1_always_pass_clean_scan_and_decode() {                                                         // | || [A.4] SEC1_PASS ||
        let buf = b"// BLOCK 1:\nok\n";                                                                              // | || [A.4] T1_BUF    ||
        let card = ascii_flight_card(Some(buf));                                                                     // | || [A.4] T1_CARD   ||
        assert_eq!(find_non_ascii(buf), None);                                                                       // | || [A.4] T1_NA     ||
        assert_eq!(find_carriage_return(buf), None);                                                                 // | || [A.4] T1_CR     ||
        assert_eq!(url_decode_ascii("%3CTRACK%207%3E"), "<TRACK 7>");                                                // | || [A.4] T1_URL    ||
        assert_eq!(project_ascii_rail_label(&card), "CLEAR:PROCEED");                                                // | || [A.4] T1_RAIL   ||
        assert_eq!(project_ascii_tryte5(&card), 246);                                                                // | || [A.4] T1_T5     ||
        assert!(can_commit_ascii_card(&card));                                                                       // | || [A.4] T1_CAN    ||
        assert_eq!(commit_ascii_clean(&card, buf), Ok(buf.len()));                                                   // | || [A.4] T1_CMT    ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Sec 2 (Never Fail): proves non-ASCII UTF-8 bytes map to `E-CORE-0501` and Windows CRLF
     * maps to `E-CORE-0502`, with C.4 commit refused on both (`B.1`/`B.3`/`C.2`/`C.4`).
     *
     * # Arguments
     * - None (`#[test]` harness entry point).
     *
     * # Returns
     * - `()` on assertion success.
     *
     * # Panics & Invariants
     * - Panics via `assert*!` if dirty buffers bypass `E-CORE-0501`/`0502` or pass commit gates.
     *
     * # Diagnostic & DAR Codes
     * - `[E-CORE-0501 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: high-bit octet `0xE2`.
     * - `[E-CORE-0502 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: carriage return `\r`.
     */                                                                                                              // | || [A.4] T2_DOC    ||
    #[test]                                                                                                          // | || [A.4] T2_ATTR   ||
    fn test_ascii_sec2_never_fail_rejects_high_bytes_and_crlf() {                                                    // | || [A.4] SEC2_FAIL ||
        let bad_hi = b"line1\n\xE2\x80\x94\n";                                                                       // | || [A.4] T2_HI     ||
        let bad_cr = b"line1\r\nline2\n";                                                                            // | || [A.4] T2_CR     ||
        let card_hi = ascii_flight_card(Some(bad_hi));                                                               // | || [A.4] T2_CHI    ||
        let card_cr = ascii_flight_card(Some(bad_cr));                                                               // | || [A.4] T2_CCR    ||
        assert_eq!(find_non_ascii(bad_hi), Some((2, 0xE2)));                                                         // | || [A.4] T2_FNA    ||
        assert_eq!(find_carriage_return(bad_cr), Some(1));                                                           // | || [A.4] T2_FCR    ||
        assert_eq!(project_ascii_diag_tag(&card_hi), "E-CORE-0501");                                                 // | || [A.4] T2_DHI    ||
        assert_eq!(project_ascii_diag_tag(&card_cr), "E-CORE-0502");                                                 // | || [A.4] T2_DCR    ||
        assert!(!can_commit_ascii_card(&card_hi) && commit_ascii_clean(&card_hi, bad_hi).is_err());                  // | || [A.4] T2_NHI    ||
        assert!(!can_commit_ascii_card(&card_cr) && commit_ascii_clean(&card_cr, bad_cr).is_err());                  // | || [A.4] T2_NCR    ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Sec 3 (Invariants): proves `%80..%FF` URL clamping, truncated `%` preservation, `80`/`100`
     * banner limits, and exact `0x7F`/`0x80` 7-bit boundary (`O.3`/`B.1`/`B.2`).
     *
     * # Arguments
     * - None (`#[test]` harness entry point).
     *
     * # Returns
     * - `()` on assertion success.
     *
     * # Panics & Invariants
     * - Panics via `assert*!` on any off-by-one boundary error at `80`, `81`, `0x7F`, or `0x80`.
     *
     * # Diagnostic & DAR Codes
     * - `[E-CORE-0501 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: `0x7F`/`0x80` & `%80`.
     * - `[E-CORE-0503 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: `80`/`81` banner threshold.
     */                                                                                                              // | || [A.4] T3_DOC    ||
    #[test]                                                                                                          // | || [A.4] T3_ATTR   ||
    fn test_ascii_sec3_invariants_url_clamp_and_banner_limits() {                                                    // | || [A.4] SEC3_INV  ||
        let b80 = format!("// {}", "=".repeat(77));                                                                  // | || [A.4] T3_80     ||
        let b81 = format!("// {}", "=".repeat(78));                                                                  // | || [A.4] T3_81     ||
        assert_eq!(url_decode_ascii("guard_%80_%FF"), "guard_%80_%FF");                                              // | || [A.4] T3_CLMP   ||
        assert_eq!(url_decode_ascii("tail_%2"), "tail_%2");                                                          // | || [A.4] T3_SHORT  ||
        assert_eq!(banner_line_over_limit(&b80), None);                                                              // | || [A.4] T3_OK80   ||
        assert_eq!(banner_line_over_limit(&b81), Some(81));                                                          // | || [A.4] T3_BAD81  ||
        assert_eq!(banner_line_over_limit_with(&b81, 100), None);                                                    // | || [A.4] T3_CUST   ||
        assert!(is_plain_ascii_byte(0x7F) && !is_plain_ascii_byte(0x80));                                            // | || [A.4] T3_BND    ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Sec 4 (Emergence): verifies `ascii_static_proof`, `ascii_self_audit`, `is_ascii_ready`,
     * `CLEAR:AWAIT` standby commit, and 16B `ascii_proof_sheet` baton issuance (`A.5`/`C.1`/`C.3`).
     *
     * # Arguments
     * - None (`#[test]` harness entry point).
     *
     * # Returns
     * - `()` on assertion success.
     *
     * # Panics & Invariants
     * - Panics via `assert*!` if Proof Sheet fails on clean LF or fails to withhold baton (`502`)
     *   on CRLF input.
     *
     * # Diagnostic & DAR Codes
     * - `[E-CORE-0502 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: `ps_bad.escalation_code`.
     */                                                                                                              // | || [A.4] T4_DOC    ||
    #[test]                                                                                                          // | || [A.4] T4_ATTR   ||
    fn test_ascii_sec4_emergence_proof_sheet_and_readiness() {                                                       // | || [A.4] SEC4_EMER ||
        let await_card = ascii_flight_card(None);                                                                    // | || [A.4] T4_AW     ||
        let ps_ok = ascii_proof_sheet(Some(b"ok\n"));                                                                // | || [A.4] T4_PSOK   ||
        let ps_bad = ascii_proof_sheet(Some(b"bad\r\n"));                                                            // | || [A.4] T4_PSB    ||
        assert!(ascii_static_proof());                                                                               // | || [A.4] T4_SP     ||
        assert!(ascii_self_audit().is_ok());                                                                         // | || [A.4] T4_SA     ||
        assert!(is_ascii_ready() && ascii_status() == "READY");                                                      // | || [A.4] T4_RDY    ||
        assert_eq!(project_ascii_rail_label(&await_card), "CLEAR:AWAIT");                                            // | || [A.4] T4_RAIL   ||
        assert!(can_commit_ascii_card(&await_card));                                                                 // | || [A.4] T4_CMT    ||
        assert_eq!(ps_ok.validity, 1);                                                                               // | || [A.4] T4_PSV    ||
        assert_eq!(ps_ok.criteria_mask, 0x000F);                                                                     // | || [A.4] T4_PSM    ||
        assert_ne!(ps_ok.earned_baton, 0);                                                                           // | || [A.4] T4_PSBN   ||
        assert_eq!(ps_bad.validity, -1);                                                                             // | || [A.4] T4_BV     ||
        assert_eq!(ps_bad.earned_baton, 0);                                                                          // | || [A.4] T4_BB     ||
        assert_eq!(ps_bad.escalation_code, 502);                                                                     // | || [A.4] T4_BE     ||
        assert_eq!(ASCII_MODULE_ID, "omnicode.track7.validator.omnicheck.common.ascii");                             // | || [A.4] T4_ID     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesizer (1x Eval & Baton Relay) | Z=0 PROOF SYNTHESIS ]-------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `AsciiProofSheet` evaluating Sec 1..4 once (`1x`) and releasing `earned_baton`.     | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Interlocks downward on Rung 1 (`ERROR_SEALED`) and supplies O(1) baton to Rung 2C `lex` & `mod`.    | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - `ascii_static_proof` certifies Sec 1 at compile time; `ascii_proof_sheet` drives `C.1` in `1x`.     | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: Section Verdicts, `ascii_static_proof` & `ascii_proof_sheet` ] - - - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Compile-time `const` proof certifying Rung-1 seal, byte limits, column rulers, and POD sizes.
 *
 * Evaluated at zero runtime cost by [`ascii_proof_sheet`] and downstream Rung-2C/2D/2F modules.
 *
 * # Arguments
 * - None; pure compile-time check over `O.3`, `O.4`, and downward `ERROR_SEALED` constants.
 *
 * # Returns
 * - `true` iff all Rung-2A byte/column calipers and Rung-1 seals hold.
 *
 * # Panics & Invariants
 * - Never panics; pure `const fn`, `O(1)`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0504 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `false` trips `sec1_verify = -2`.
 */                                                                                                                  // | || [A.5] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.5] MU_SP     ||
pub const fn ascii_static_proof() -> bool {                                                                          // | || [A.5] FN_SP     ||
    ERROR_SEALED == 1                                                                                                // | || [A.5] SP_1      ||
        && codes_static_proof()                                                                                      // | || [A.5] SP_2      ||
        && ASCII_INTERFACE_REV == 5                                                                                  // | || [A.5] SP_3      ||
        && ASCII_BATON_BIT == 0x01                                                                                   // | || [A.5] SP_4      ||
        && ASCII_PRINTABLE_MAX == 127                                                                                // | || [A.5] SP_5      ||
        && BANNER_COLS == 80                                                                                         // | || [A.5] SP_6      ||
        && MAX_LINE_COLS == 100                                                                                      // | || [A.5] SP_7      ||
        && core::mem::size_of::<AsciiFlightCard>() == 20                                                             // | || [A.5] SP_8      ||
        && core::mem::size_of::<AsciiProofSheet>() == 16                                                           // ==| || [A.5] SP_9      ||
}                                                                                                                    // | || [A.5] FN_SPE    ||
/**
 * Evaluates Block 4 criteria once (`1x`) and synthesizes a 16-byte [`AsciiProofSheet`].
 *
 * Combines compile-time [`ascii_static_proof`] (Sec 1), [`ascii_self_audit`] (Sec 2),
 * [`eval_ascii_buffer_status`] (Sec 3), and emergent readiness (Sec 4) in one pass.
 *
 * # Arguments
 * - `bytes`: Optional raw byte slice (`None` yields calm standby `t4_verdict = 0`).
 *
 * # Returns
 * - Fixed 16-byte [`AsciiProofSheet`] releasing `ASCII_BATON_BIT` (`0x01`) in the upper 16 bits
 *   of `earned_baton` strictly when `validity > 0 && t4_verdict >= 0`.
 *
 * # Panics & Invariants
 * - Never panics; monotone meet `t4_verdict = min(sec1..4)`, fails closed on Sec 1/2 drift.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0501 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: `escalation_code = 501`.
 * - `[E-CORE-0502 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: `escalation_code = 502`.
 * - `[E-CORE-0504 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `escalation_code = 504` on audit trip.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn ascii_proof_sheet(bytes: Option<&[u8]>) -> AsciiProofSheet {                                                  // | || [A.5] FN_PS     ||
    let sec1: i8 = if ascii_static_proof() { 1 } else { -2 };                                                        // | || [A.5] PS_S1     ||
    let sec2: i8 = if sec1 > 0 && ascii_self_audit().is_ok() { 1 } else { -2 };                                      // | || [A.5] PS_S2     ||
    let (ev_st, _, _, ev_code) = if sec2 > 0 {                                                                       // | || [A.5] PS_S3A    ||
        eval_ascii_buffer_status(bytes)                                                                              // | || [A.5] PS_S3B    ||
    } else {                                                                                                         // | || [A.5] PS_S3C    ||
        (AsciiStatus::Halt, 0, 0, 504)                                                                               // | || [A.5] PS_S3D    ||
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
        504                                                                                                          // | || [A.5] PS_E3     ||
    } else {                                                                                                         // | || [A.5] PS_E4     ||
        ev_code                                                                                                      // | || [A.5] PS_E5     ||
    };                                                                                                               // | || [A.5] PS_EE     ||
    let earned_baton: u32 = if validity > 0 && t4 >= 0 {                                                             // | || [A.5] PS_B0     ||
        (ASCII_BATON_BIT << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                                      // ==| || [A.5] PS_B1     ||
    } else {                                                                                                         // | || [A.5] PS_B2     ||
        0                                                                                                            // | || [A.5] PS_B3     ||
    };                                                                                                               // | || [A.5] PS_BE     ||
    AsciiProofSheet {                                                                                                // | || [A.5] PS_LIT    ||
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
// ||   : For Everyday Builders: Proves plain ASCII, Unix line endings, and 80-col divider limits hold before use.      : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs 7 const Rung-2A calipers, non-destructive `ascii_self_audit`, Signal Triad,: || [A.6] INTERMED  ||
// ||   :   DAR_MAP, 4-section tests, and 1x `ascii_proof_sheet` feeding Block 5 Flight Cards and commit gates.         : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-2A DAR airlock interlocking downward on `ERROR_SEALED`    : || [A.6] ENGINE    ||
// ||   :   and releasing earned baton `0x01` upward to `lex.rs`, `vault.rs`, and `common/mod.rs` with zero cycles.     : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & Readiness : `ascii_flight_card`, `execute_ascii_scan`, `is_ascii_ready`.     | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors   : Live Double-Rail / Tryte5 / DiagTag projectors + 4 T4 exits.     | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Module Seal      : `ASCII_MODULE_ID`, `ASCII_SEALED` baton & Block 4 A.5 proof ref. | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate      : `can_commit_ascii_card`, `commit_ascii_clean` & closing contract.| || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rdKey: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.      | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Flight Card, Execution & Readiness Probes | Z=0 EXEC ]-------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `ascii_proof_sheet` once (`1x`), populates 20B `AsciiFlightCard` & readiness probes.   | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Sandwich Effect guarantees callers never accept dirty buffers before Block 4 hygiene passes.        | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `ascii_flight_card`, `execute_ascii_scan`, `is_ascii_ready` & `ascii_status` gate Rung-2A outputs.  | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Flight Card & Audit-Gated ASCII Scan Port ([MIN/REQ]) ]--------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Execution & Readiness Handshake ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Populates a 20-byte stack [`AsciiFlightCard`] from Block 4 `A.5` [`ascii_proof_sheet`] (`1x`).
 *
 * # Arguments
 * - `bytes` - Optional raw source byte slice evaluated through Block 4 `A.5`.
 *
 * # Returns
 * A stack-allocated [`AsciiFlightCard`] carrying earned baton bit `0x01`, fault coordinates,
 * Tryte5 trunk byte, and Double-Rail Macro/Micro posture.
 *
 * # Panics & Invariants
 * Never panics. Executes [`ascii_proof_sheet`] once (`1x`) and locks `baton_mask = 0` whenever
 * `earned_baton == 0`.
 *
 * # Diagnostic & DAR Codes
 * - `[T-CORE-0500 | Tryte5 246 Proceed]` - Clean ASCII LF buffer (`baton_mask = 0x01`).
 * - `[I-CORE-0500 | Tryte5 245 Await]` - `None` input resting cleanly (`baton_mask = 0x01`).
 * - `[E-CORE-0501 | Tryte5 251 TrapParityCrc]` - Non-ASCII octet (`dar_code = 501`).
 * - `[E-CORE-0502 | Tryte5 249 TrapBounds]` - CR `0x0D` line ending (`dar_code = 502`).
 * - `[E-CORE-0504 | Tryte5 243 Halt]` - Preflight self-audit trip (`dar_code = 504`).
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn ascii_flight_card(bytes: Option<&[u8]>) -> AsciiFlightCard {                                                  // | || [C.1] FN_FC     ||
    let ps = ascii_proof_sheet(bytes);                                                                               // | || [C.1] FC_PS     ||
    let ready = ps.earned_baton != 0;                                                                                // | || [C.1] FC_RDY    ||
    let (_, fault_line, bad_byte, _) = if ready {                                                                    // | || [C.1] FC_F0     ||
        (AsciiStatus::Proceed, 0, 0, 0)                                                                              // | || [C.1] FC_F1     ||
    } else if ps.sec2_validate > 0 {                                                                                 // | || [C.1] FC_F2     ||
        eval_ascii_buffer_status(bytes)                                                                              // | || [C.1] FC_F3     ||
    } else {                                                                                                         // | || [C.1] FC_F4     ||
        (AsciiStatus::Halt, 0, 0, 504)                                                                               // | || [C.1] FC_F5     ||
    };                                                                                                               // | || [C.1] FC_FE     ||
    let trunk = match ps.escalation_code {                                                                           // | || [C.1] FC_T0     ||
        501 => Tryte5Trunk::TrapParityCrc.as_u8(),                                                                   // | || [C.1] FC_T1     ||
        502 | 503 => Tryte5Trunk::TrapBounds.as_u8(),                                                                // | || [C.1] FC_T2     ||
        504 => Tryte5Trunk::Halt.as_u8(),                                                                            // | || [C.1] FC_T3     ||
        _ if ps.t4_verdict == 0 => Tryte5Trunk::Await.as_u8(),                                                       // | || [C.1] FC_T4     ||
        _ => Tryte5Trunk::Proceed.as_u8(),                                                                           // | || [C.1] FC_T5     ||
    };                                                                                                               // | || [C.1] FC_TE     ||
    let empty_buf = u8::from(bytes.is_none_or(<[u8]>::is_empty));                                                    // | || [C.1] FC_EMP    ||
    AsciiFlightCard {                                                                                                // | || [C.1] FC_LIT    ||
        rev: ASCII_INTERFACE_REV,                                                                                    // | || [C.1] FC_REV    ||
        baton_mask: if ready { ASCII_BATON_BIT } else { 0x00 },                                                      // | || [C.1] FC_BTN    ||
        fault_line,                                                                                                  // | || [C.1] FC_LN     ||
        dar_code: ps.escalation_code,                                                                                // | || [C.1] FC_DAR    ||
        bad_byte,                                                                                                    // | || [C.1] FC_BAD    ||
        tryte5_trunk: trunk,                                                                                         // | || [C.1] FC_TRK    ||
        macro_cpi: ps.sec2_validate,                                                                                 // | || [C.1] FC_MC     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_MS     ||
        empty_buf,                                                                                                   // | || [C.1] FC_EB     ||
        reserved: 0,                                                                                                 // | || [C.1] FC_PAD    ||
    }                                                                                                                // | || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Runs Block 4 [`ascii_triad_gate`] on `bytes` and returns `Ok(())` or its [`AsciiStatus`] fault.
 *
 * # Arguments
 * - `bytes` - Raw source byte slice checked for 7-bit ASCII and Unix LF hygiene.
 *
 * # Returns
 * `Ok(())` when the Signal Triad evaluates to `Proceed` or `Await`.
 *
 * # Errors
 * Returns `Err(AsciiStatus::Rollback)` on non-ASCII or CR bytes, or `Err(AsciiStatus::Halt)` if
 * preflight self-audit fails.
 *
 * # Panics & Invariants
 * Never panics. Non-destructive read-only scan delegating directly to Block 4 `A.3`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0501 | Tryte5 251 TrapParityCrc]` - Non-ASCII octet (`AsciiStatus::Rollback`).
 * - `[E-CORE-0502 | Tryte5 249 TrapBounds]` - CR `0x0D` line ending (`AsciiStatus::Rollback`).
 * - `[E-CORE-0504 | Tryte5 243 Halt]` - Self-audit or seal trip (`AsciiStatus::Halt`).
 */                                                                                                                  // | || [C.1] DOC_EX    ||
pub fn execute_ascii_scan(bytes: &[u8]) -> Result<(), AsciiStatus> {                                                 // | || [C.1] FN_EX     ||
    match ascii_triad_gate(Some(bytes)) {                                                                            // | || [C.1] EX_M      ||
        AsciiStatus::Proceed | AsciiStatus::Await => Ok(()),                                                       // ==| || [C.1] EX_OK     ||
        fault => Err(fault),                                                                                         // | || [C.1] EX_ERR    ||
    }                                                                                                                // | || [C.1] EX_ME     ||
}                                                                                                                    // | || [C.1] FN_EXE    ||
/**
 * Returns `true` when `common::ascii` earns a non-zero baton via [`ascii_proof_sheet`] (`1x`).
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `true` when Block 4 `A.5` emits a non-zero `earned_baton` on `None`; otherwise `false`.
 *
 * # Panics & Invariants
 * Never panics. Zero allocations; executes a single `1x` preflight proof-sheet pass.
 *
 * # Diagnostic & DAR Codes
 * - `[I-CORE-0500 | Tryte5 245 Await]` - `true` (Rung-2A leaf ready on standby).
 * - `[E-CORE-0504 | Tryte5 243 Halt]` - `false` (preflight self-audit or seal trip).
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_ascii_ready() -> bool {                                                                                    // | || [C.1] FN_RDY    ||
    ascii_proof_sheet(None).earned_baton != 0                                                                        // | || [C.1] RDY_B     ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for lightweight Rung-2A telemetry probes.
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `"READY"` when [`is_ascii_ready`] succeeds; otherwise `"UNAVAILABLE"`.
 *
 * # Panics & Invariants
 * Never panics. Always returns a static 7-bit ASCII uppercase telemetry token.
 *
 * # Diagnostic & DAR Codes
 * - `[I-CORE-0500 | Tryte5 245 Await]` - `"READY"` telemetry status.
 * - `[E-CORE-0504 | Tryte5 243 Halt]` - `"UNAVAILABLE"` telemetry status.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn ascii_status() -> &'static str {                                                                              // | || [C.1] FN_STS    ||
    if is_ascii_ready() { "READY" } else { "UNAVAILABLE" }                                                           // | || [C.1] STS_B     ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Live Double-Rail DAR Projectors | Z=0 PROJECT ]--------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `AsciiFlightCard` onto 4 safe-stop exits, Double-Rail posture, Tryte5 & DAR fault tags.    | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe stopping routes non-ASCII and CRLF violations straight to exact Tryte5 DAR codes.              | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Const projectors walk `Closing <-- Audit <-- Body` onto `CLEAR/THROW/TRIP`, `243..255` & tags.      | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Live DAR Projectors ([MIN/REQ]) ]------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits, Reverse-Walk Rails & Projection Functions ] - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Pure 7-bit ASCII with Unix LF -> baton 0x01 & FlightCard clear )                    | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Absent optional buffer resting calmly at Tryte5 245 Await )                         | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Octet > 0x7F E-CORE-0501 or CR 0x0D E-CORE-0502 routed to DAR )                     | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Rung-1 seal or self-audit tripwire E-CORE-0504 locks closed )                       | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects an [`AsciiFlightCard`] onto its Double-Rail `Macro CPI- : Micro -SI` posture label.
 *
 * # Arguments
 * - `card` - Reference to the [`AsciiFlightCard`] emitted by [`ascii_flight_card`].
 *
 * # Returns
 * One of `"TRIP:HALT"`, `"THROW:ROLLBACK"`, `"CLEAR:AWAIT"`, or `"CLEAR:PROCEED"`.
 *
 * # Panics & Invariants
 * Never panics. Pure `const fn` prioritizing `macro_cpi <= 0` fail-closed before micro checks.
 *
 * # Diagnostic & DAR Codes
 * - `[T-CORE-0500 | Tryte5 246 Proceed]` - `"CLEAR:PROCEED"` posture.
 * - `[I-CORE-0500 | Tryte5 245 Await]` - `"CLEAR:AWAIT"` posture.
 * - `[E-CORE-0501 | Tryte5 251 TrapParityCrc]` - `"THROW:ROLLBACK"` posture (also `0502`).
 * - `[E-CORE-0504 | Tryte5 243 Halt]` - `"TRIP:HALT"` posture.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_ascii_rail_label(card: &AsciiFlightCard) -> &'static str {                                      // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= (AsciiStatus::Halt as i8) {                                           // | || [C.2] PRL_H     ||
        "TRIP:HALT"                                                                                                  // | || [C.2] PRL_HR    ||
    } else if card.micro_si == (AsciiStatus::Rollback as i8) {                                                       // | || [C.2] PRL_R     ||
        "THROW:ROLLBACK"                                                                                             // | || [C.2] PRL_RR    ||
    } else if card.micro_si == (AsciiStatus::Await as i8) {                                                          // | || [C.2] PRL_A     ||
        "CLEAR:AWAIT"                                                                                                // | || [C.2] PRL_AR    ||
    } else {                                                                                                         // | || [C.2] PRL_P     ||
        "CLEAR:PROCEED"                                                                                            // ==| || [C.2] PRL_PR    ||
    }                                                                                                                // | || [C.2] PRL_END   ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Projects an [`AsciiFlightCard`] onto its guaranteed in-band Tryte5 sentinel byte (`243..=255`).
 *
 * # Arguments
 * - `card` - Reference to the [`AsciiFlightCard`] to project.
 *
 * # Returns
 * A byte guaranteed to lie in `243..=255` (`Tryte5Trunk::Halt` when `macro_cpi <= 0`,
 * `card.tryte5_trunk` when `>= 243`, or `Tryte5Trunk::NullSentinel` otherwise).
 *
 * # Panics & Invariants
 * Never panics. Pure `const fn` clamping out-of-band values to `255` (`NullSentinel`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0504 | Tryte5 243 Halt]` - Forced when `card.macro_cpi <= 0`.
 * - `[E-CORE-0501 | Tryte5 251 TrapParityCrc]` - Passed through for non-ASCII faults.
 * - `[E-CORE-0502 | Tryte5 249 TrapBounds]` - Passed through for CR/banner faults (`0503`).
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_ascii_tryte5(card: &AsciiFlightCard) -> u8 {                                                    // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= 0 {                                                                                         // | || [C.2] PT5_MC    ||
        Tryte5Trunk::Halt.as_u8()                                                                                    // | || [C.2] PT5_MCR   ||
    } else if card.tryte5_trunk >= 243 {                                                                             // | || [C.2] PT5_OK    ||
        card.tryte5_trunk                                                                                          // ==| || [C.2] PT5_RET   ||
    } else {                                                                                                         // | || [C.2] PT5_BAD   ||
        Tryte5Trunk::NullSentinel.as_u8()                                                                            // | || [C.2] PT5_NULL  ||
    }                                                                                                                // | || [C.2] PT5_END   ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
/**
 * Projects an [`AsciiFlightCard`] onto its canonical Rung-2A diagnostic tag string.
 *
 * # Arguments
 * - `card` - Reference to the [`AsciiFlightCard`] to map.
 *
 * # Returns
 * Static tag `"E-CORE-0501"`, `"E-CORE-0502"`, `"E-CORE-0503"`, `"E-CORE-0504"`,
 * `"I-CORE-0500"`, or `"T-CORE-0500"`.
 *
 * # Panics & Invariants
 * Never panics. Pure `const fn`; `macro_cpi <= 0` always resolves to `"E-CORE-0504"`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0501 | Tryte5 251 TrapParityCrc]` - Non-ASCII octet fault tag.
 * - `[E-CORE-0502 | Tryte5 249 TrapBounds]` - CR `0x0D` fault tag.
 * - `[E-CORE-0503 | Tryte5 249 TrapBounds]` - Banner overflow fault tag.
 * - `[E-CORE-0504 | Tryte5 243 Halt]` - Self-audit or seal trip fault tag.
 */                                                                                                                  // | || [C.2] DOC_PDT   ||
#[must_use]                                                                                                          // | || [C.2] MU_PDT    ||
pub const fn project_ascii_diag_tag(card: &AsciiFlightCard) -> &'static str {                                        // | || [C.2] FN_PDT    ||
    if card.macro_cpi <= 0 || card.dar_code == 504 {                                                                 // | || [C.2] PDT_504   ||
        "E-CORE-0504"                                                                                                // | || [C.2] PDT_R4    ||
    } else {                                                                                                         // | || [C.2] PDT_M0    ||
        match card.dar_code {                                                                                        // | || [C.2] PDT_M     ||
            501 => "E-CORE-0501",                                                                                    // | || [C.2] PDT_501   ||
            502 => "E-CORE-0502",                                                                                    // | || [C.2] PDT_502   ||
            503 => "E-CORE-0503",                                                                                    // | || [C.2] PDT_503   ||
            _ if card.micro_si == (AsciiStatus::Await as i8) => "I-CORE-0500",                                       // | || [C.2] PDT_AW    ||
            _ => "T-CORE-0500",                                                                                    // ==| || [C.2] PDT_PR    ||
        }                                                                                                            // | || [C.2] PDT_ME    ||
    }                                                                                                                // | || [C.2] PDT_END   ||
}                                                                                                                    // | || [C.2] FN_PDTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Module Seal & Earned Rung-2A Baton | Z=0 RECORD ]-----------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `ASCII_MODULE_ID` matching Block 1 `@id` and `ASCII_SEALED` earned Rung-2A baton.         | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives `common/lex.rs`, `common/vault.rs`, and `common/mod.rs` an O(1) compile-time leaf seal.       | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of `C.4` `[COMMIT]`.       | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Identity Constant & Earned Baton ([MIN/REQ]) ]---------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Module ID & Sealed Baton ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Canonical dot-separated module identity constant for `common::ascii` matching Block 1 `@id`.
 *
 * # Value & Invariants
 * `"omnicode.track7.validator.omnicheck.common.ascii"`. Non-empty 7-bit ASCII string checked at
 * compile time in [`can_commit_ascii_card`].
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0504 | Tryte5 243 Halt]` - Empty or mismatched identity fails Rung-2A commit gates.
 */                                                                                                                  // | || [C.3] DOC_ID    ||
pub const ASCII_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.common.ascii";                                // | || [C.3] SEAL_ID   ||
/**
 * Earned compile-time joint baton certifying Block 1..5 closure for `common::ascii` (`1`).
 *
 * # Value & Invariants
 * `1u32`. Read downward by `common::lex`, `common::vault`, and `common::mod` in `const` assertions
 * to confirm Rung-2A closure in `O(1)` without re-climbing.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0504 | Tryte5 243 Halt]` - Zero seal halts Rung-2A and dependent leaves.
 */                                                                                                                  // | || [C.3] DOC_SLD   ||
pub const ASCII_SEALED: u32 = 1;                                                                                   // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Gate & @closing_contract | Z=0 COMMIT ]-----------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces the Commit Law in live code (`can_commit_ascii_card` & `commit_ascii_clean`) + contract.   | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Blocks dirty UTF-8 or CRLF payloads before upper lexers and auditors decode source buffers.         | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_ascii_card` checks 20B POD pins in `const fn`; `commit_ascii_clean` returns byte len.   | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic Clean-Buffer Gate ([STD]) ]------------------------------------------ | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On / Rest Commit Predicate & Clean-Length Emitter ] - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may commit a clean ASCII buffer.
 *
 * # Arguments
 * - `card` - Reference to the [`AsciiFlightCard`] evaluated under Commit Law pins.
 *
 * # Returns
 * `true` only when `ASCII_SEALED == 1`, [`ascii_static_proof`] holds, `rev == ASCII_INTERFACE_REV`,
 * `baton_mask == ASCII_BATON_BIT`, `macro_cpi > 0`, `micro_si >= Await`, `dar_code == 0`, and
 * `reserved == 0`.
 *
 * # Panics & Invariants
 * Never panics. Pure `const fn` rejecting `-1:ROLLBACK` and `NULL:HALT` cards unconditionally.
 *
 * # Diagnostic & DAR Codes
 * - `[T-CORE-0500 | Tryte5 246 Proceed]` - Commit permitted (`true`).
 * - `[E-CORE-0501 | Tryte5 251 TrapParityCrc]` - Refused when `dar_code != 0` (`false`).
 * - `[E-CORE-0504 | Tryte5 243 Halt]` - Refused when `macro_cpi <= 0` or seal invalid (`false`).
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_ascii_card(card: &AsciiFlightCard) -> bool {                                                 // | || [C.4] FN_CAN    ||
    ASCII_SEALED == 1                                                                                                // | || [C.4] CAN_SLD   ||
        && ascii_static_proof()                                                                                      // | || [C.4] CAN_SP    ||
        && !ASCII_MODULE_ID.is_empty()                                                                               // | || [C.4] CAN_ID    ||
        && card.rev == ASCII_INTERFACE_REV                                                                           // | || [C.4] CAN_REV   ||
        && card.baton_mask == ASCII_BATON_BIT                                                                        // | || [C.4] CAN_BTN   ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_MC    ||
        && card.micro_si >= (AsciiStatus::Await as i8)                                                               // | || [C.4] CAN_MS    ||
        && card.dar_code == 0                                                                                        // | || [C.4] CAN_DAR   ||
        && card.reserved == 0                                                                                      // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_ascii_card`] + buffer hygiene before returning its byte count.
 *
 * # Arguments
 * - `card` - Precomputed [`AsciiFlightCard`] proving Rung-2A clearance.
 * - `bytes` - Raw source byte slice re-checked for clean `AsciiStatus::Proceed` hygiene.
 *
 * # Returns
 * `Ok(bytes.len())` when both [`can_commit_ascii_card`] and live buffer hygiene succeed.
 *
 * # Errors
 * Returns `Err(project_ascii_diag_tag(card))` when the Flight Card or byte slice fails commit
 * verification.
 *
 * # Panics & Invariants
 * Never panics. Enforces atomic Commit Law so dirty UTF-8 or CRLF payloads never pass upward.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0501 | Tryte5 251 TrapParityCrc]` - Non-ASCII octet fault tag on refusal.
 * - `[E-CORE-0502 | Tryte5 249 TrapBounds]` - CR `0x0D` fault tag on refusal.
 * - `[E-CORE-0504 | Tryte5 243 Halt]` - Self-audit or unsealed card fault tag on refusal.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub fn commit_ascii_clean(card: &AsciiFlightCard, bytes: &[u8]) -> Result<usize, &'static str> {                     // | || [C.4] FN_CMT    ||
    if !can_commit_ascii_card(card)                                                                                  // | || [C.4] CMT_C1    ||
        || eval_ascii_buffer_status(Some(bytes)).0 != AsciiStatus::Proceed                                           // | || [C.4] CMT_C2    ||
    {                                                                                                                // | || [C.4] CMT_CB    ||
        return Err(project_ascii_diag_tag(card));                                                                    // | || [C.4] CMT_ERR   ||
    }                                                                                                                // | || [C.4] CMT_CE    ||
    Ok(bytes.len())                                                                                                // ==| || [C.4] CMT_OK    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL with E-CORE-0501..0504.     | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.lib | archetype=rust_closing_port | role=library_module                    | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=fn_exec | flight_card=true | readiness_probe=true | module_id=true                 | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                | || [C.4] CONTR_5   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Guarantees every checked file stays readable plain ASCII with clean Unix newlines.     : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Hosts 7-bit scanners, safe `%XX` decoding, 80-col banner limits, 20B/16B PODs,   : || [C.5] INTERMED  ||
// ||   :   live `C.2` DAR projectors, and `C.4` commit gates cleanly under `class=rust_closing.lib`.                   : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-2A (`0x01`) foundation leaf chaining `ERROR_SEALED`,      : || [C.5] ENGINE    ||
// ||   :   publishing `ASCII_MODULE_ID`, `ASCII_SEALED`, and ALGO-02 V2 3rd key with zero upward crate imports.        : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Pure 7-bit ASCII with Unix LF commits byte length cleanly (`0x01`).        : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Absent optional buffer rests calmly at Tryte5 245 without error.           : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : High byte `0501`, CR `0502`, or banner `0503` routes cleanly into DAR.     : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken Rung-1 seal or self-audit (`E-CORE-0504`) locks closed.             : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Genesis 43:2 (open:WEB) [C5.77[-++0+]]                                                   : || [C.5] 3RD_KEY   ||
// ||   :   "It happened, when they had eaten up the grain which they had brought out of Egypt, their father said to    : || [C.5] 3RD_TXT   ||
// ||   :    them, \"Go again, buy us a little more food.\""                                                            : || [C.5] 3RD_TXT+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
