// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 7 Rung 2C Quote-Safe Lexers       | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/common/lex.rs                                                            | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.common.lex                                                   | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung 2C - Quote-Safe Comment, Fence, Doc-Window & Token Lexers                           | || [M.2] LAYER     ||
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
// || | @role          Host Quote-Safe Comment, Fence, Doc-Window & C/Rust/Go Token Scanners                            | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-2C Lexer Leaf)                               | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(L) single-pass byte scan per source line (bounded by MAX_BLOCK_DEPTH = 64)                     | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0 Depth | IDEAL=<=4 Nest | MAX=64 Block Depth                               | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: common/mod.rs | below: error (0x0002), common::ascii (0x01) | consumers: vault, core, fmt| || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Zero upward imports (`crate::error` + `super::ascii` only; zero dependency on `core.rs`).     | || [M.6] INVAR 2   ||
// || |                3. Preserves string literals across `#`, C/C++, nested Rust `/* */`, Go imports & doc windows.   | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Proverbs 12:19                                                                                 : || [Z:-1] KJV (0)  ||
// ||   :   "The lip of truth shall be established for ever: but a lying tongue is but for a moment."                   : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web John 17:17                                                                                     : || [Z:-1] WEB (+1) ||
// ||   :   "Sanctify them in your truth. Your word is truth."                                                          : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C68.214[+0++0]] (Proverbs 12:19) | [C110.54[-+---]] (John 17:17) dual-witness coordinates     : || [Z:-1] ANCHOR   ||
// ||   : @principle     Quote-safe lexers divide active code from comment prose without corrupting literal truth       : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:3523c34523a5a88843c793a8:a8198f58a810ab637884ae53a048b1617e2178dc70f8dad8      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Safely strips explanatory comments and spots doc windows and code fences without     : || [M.8] HUMAN     ||
// ||   :     mistaking words inside quoted text for live code or broken structure.                                     : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Owns native `strip_unquoted_hash`, C/C++ and nested Rust comment strippers,    : || [M.8] INTERMED  ||
// ||   :     `is_multiline_doc_window_open`, `md_fence_marker`, and C/Rust/Go token scanners cleanly at Rung 2C.       : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Zero-dep Rung-2C leaf (`0x04`) interlocking downward on `ERROR_SEALED`: || [M.8] ENGINE    ||
// ||   :     and `ASCII_SEALED`, erasing upward `core.rs` and sideways `auditors::{metadata,opening}` couplings.       : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, bounded Rust ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.      : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Quote-Safe Lexer Axioms           | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Mod Doc | O.2 Firewall | O.3 Pins | O.4 Types & PODs | O.5 Model | O.6 Gate     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Rung-2C Lexer Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-------------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Zero-dep Rung-2C quote-safe comment, fence & token lexer ontology (`O.1..O.6`).   | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc       : Multi-line `/*! ... */` docs mapping `E-CORE-0701..0704` codes.     | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Downward Firewall    : Strictly Rung-1 `crate::error` + Rung-2A `super::ascii` imports.    | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Immutable Lexer Pins : Rev 5, baton `0x04`, fence min `3` & max block depth `64`.          | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Types, PODs & Codes  : `LexStatus`, 20B Card, 16B ProofSheet & `DIAG_LEX_*` presets.       | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Documentation & Rung-2C Diagnostic Charter | Z=0 THRESHOLD ]------------------------------------+ || [O.1] CRATE_DOC ||
// || | DOC: WHAT - Documents quote-safe `#`, C/C++, Rust, Go, fence & doc-window lexers plus `E-CORE-0701..0704`.      | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates upward `common -> core` and sideways `fmt/core/lang -> auditors::{metadata,opening}`.    | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Uses Option A multi-line docstring window (`/*!` .. ` */` on rail) keeping `cargo doc` clean.       | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Option A Module Rustdoc ([MIN/REQ]) ]------------------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Inner Module Documentation & Rung-2C Diagnostic Map ] - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Shared Rung-2C quote-safe comment strippers, fence/doc-window detectors, and language scanners.
 *
 * ### For Everyday Builders & Non-Programmers
 * Strips `#`, `//`, and block comments cleanly without breaking strings, and recognizes
 * Markdown code fences, Option A multi-line doc windows, and C/Rust/Go tokens consistently.
 *
 * ### For Systems Programmers & CPI-SI DAR Agents
 * Stands as Rung `2C` (`LEX_BATON_BIT = 0x04`) strictly downward on Rung `1` (`crate::error`)
 * and Rung `2A` (`super::ascii`). Owns `strip_unquoted_hash`, `is_multiline_doc_window_open`,
 * `md_fence_marker`, and C/Rust/Go token scanners natively with zero upward crate imports.
 *
 * ### Module Diagnostic & DAR Codes
 * - `[E-CORE-0701 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Unclosed C/Rust block comment.
 * - `[E-CORE-0702 | Tryte5 249/0xF9 TrapBounds | NULL:HALT]`: Rust block depth exceeds `64`.
 * - `[E-CORE-0703 | Tryte5 248/0xF8 TrapBus    | -1:ROLLBACK]`: Malformed fence/window state.
 * - `[E-CORE-0704 | Tryte5 243/0xF3 Halt       | NULL:HALT]`: Rung-1/2A seal or self-audit trip.
 */                                                                                                                  // | || [O.1] MOD_DOC   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Downward-Only Import Firewall | Z=0 FIREWALL ]---------------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits strictly Rung-1 `crate::error` and Rung-2A `super::ascii` bindings (zero upward imports).    | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Removes the Pass-1 upward re-export `crate::core::strip_unquoted_hash` from `src/common/lex.rs`.    | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports inside `O.2.1` with zero leakage into Blocks 3, 4, or 5.                     | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Sealed Rung-1 & Rung-2A Imports ([MIN/REQ]) ]------------------------------------------------------ | || [O.2.1] CORE_FW ||
// || | - - [ Group O.2.1.a: Error Tryte5 Trunks & Rung-2A ASCII Baton Bindings ] - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
use crate::error::{ERROR_SEALED, Tryte5Trunk};                                                                       // | || [O.2] USE_ERR   ||
use super::ascii::{ASCII_SEALED, MAX_LINE_COLS, ascii_static_proof};                                               // ==| || [O.2] USE_ASC   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Lexer Revision, Depth & Baton Pins | Z=0 PINS ]----------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks `LEX_REV = 5`, leaf baton `0x04`, `MD_FENCE_MIN_LEN = 3` & `LEX_MAX_BLOCK_DEPTH = 64`.        | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Prevents unbounded comment nesting and secures disjoint leaf baton bit `0x04` inside `src/common/`. | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Verified compile-time in Block 4 `A.1` const assertions alongside `ERROR_SEALED` and `ASCII_SEALED`.| || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Interface Revision, Baton Bit & Lexical Thresholds ([MIN/REQ]) ]----------------------------------- | || [O.3.1] ABI_PIN ||
// || | - - [ Group O.3.1.a: Rev 5, Baton 0x04, Fence Floor 3 & Block Depth Ceiling 64 ] - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * Interface revision pin for `common::lex` (`Rev 5`).
 *
 * # Value & Invariants
 * - Fixed at `5` (`u32`), verified compile-time in Block 4 `A.1` and stamped onto every
 *   [`LexFlightCard::rev`] before Block 5 `C.4` [`can_commit_lex_card`] clears commit.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0704 | Tryte5 243/0xF3 Halt | NULL:HALT]`: stamped rev drift or self-audit trip.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const LEX_REV: u32 = 5;                                                                                        // ==| || [PIN] REV=5     ||
/**
 * Earned child baton bit assigned to Rung-2C `common::lex` inside `src/common/mod.rs` (`0x04`).
 *
 * # Value & Invariants
 * - Single-bit power-of-two mask (`0x04`), disjoint from sibling Rung-2A/2B/2D/2E leaf bits
 *   and released only when [`LexProofSheet`] certifies validity.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0704 | Tryte5 243/0xF3 Halt | NULL:HALT]`: withheld to `0` on self-audit fault.
 */                                                                                                                  // | || [O.3] DOC_BTN   ||
pub const LEX_BATON_BIT: u32 = 0x04;                                                                               // ==| || [PIN] BATON=04  ||
/**
 * Minimum backtick or tilde count opening a Markdown fenced code block (`3`).
 *
 * # Value & Invariants
 * - Fixed at `3` (`usize`), matching CommonMark 0.31 / GFM fenced code-block rules parsed
 *   inside [`md_fence_marker`].
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0703 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: malformed fence/window state.
 */                                                                                                                  // | || [O.3] DOC_FNC   ||
pub const MD_FENCE_MIN_LEN: usize = 3;                                                                             // ==| || [PIN] FENCE=3   ||
/**
 * Maximum nested Rust block-comment depth before tripping depth-overflow halt (`64`).
 *
 * # Value & Invariants
 * - Fixed at `64` (`usize`), enforced in [`eval_lex_state_status`] so malformed deeply nested
 *   block-comment sequences fail closed deterministically.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0702 | Tryte5 249/0xF9 TrapBounds | NULL:HALT]`: nested depth exceeds `64`.
 */                                                                                                                  // | || [O.3] DOC_DEP   ||
pub const LEX_MAX_BLOCK_DEPTH: usize = 64;                                                                         // ==| || [PIN] DEPTH=64  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Quad-State Status, 20B Flight Card, 16B Proof Sheet & Diagnostic Presets | Z=0 ONTOLOGY ]--------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `LexStatus`, 20B `LexFlightCard`, 16B `LexProofSheet` & `DIAG_LEX_*` DAR re-exports.        | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Binds deterministic lexical state tracking onto zero-padding stack PODs and Tryte5 DAR tags.        | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `O.4.1` locks enum & 20B/16B PODs; `O.4.2` re-exports `E-CORE-0701..0704` from `crate::error`.      | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Quad-State LexStatus, 20B Flight Card & 16B Proof Sheet ([MIN/REQ]) ]------------------------------ | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: LexStatus Enum & 20B LexFlightCard POD ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
/**
 * Quad-state T4 outcome governing `common::lex` lexical state verification.
 *
 * # Variants
 * - `Proceed (+1)`: all comments and doc windows balanced cleanly (`depth == 0`).
 * - `Await (0)`: open Option A multi-line doc window awaiting closing delimiter (`Tryte5 245`).
 * - `Rollback (-1)`: unclosed C/Rust block comment or malformed fence/window state.
 * - `Halt (-2)`: depth overflow `> 64` or downward seal/self-audit trip.
 *
 * # ABI & Memory Layout
 * - `#[repr(i8)]`, exact size `1` byte, alignment `1` (pinned in Block 4 `A.1`).
 *
 * # Invariants
 * - Discriminants match the universal Track 0 T4 lattice (`+1`, `0`, `-1`, `-2`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0701 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: unclosed C/Rust block comment.
 * - `[E-CORE-0702 | Tryte5 249/0xF9 TrapBounds | NULL:HALT]`: Rust block depth exceeds `64`.
 * - `[E-CORE-0703 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: malformed fence/window state.
 * - `[E-CORE-0704 | Tryte5 243/0xF3 Halt | NULL:HALT]`: downward seal or self-audit trip.
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum LexStatus {                                                                                                 // | || [O.4] ST_DEF    ||
    /**
     * All comment scopes balanced cleanly (`+1:PROCEED`).
     */                                                                                                              // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /**
     * Open multi-line doc window waiting calmly for closing delimiter (`0:AWAIT`).
     */                                                                                                              // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /**
     * Unclosed C/Rust block comment (`0701`) or malformed state (`0703`) (`-1:ROLLBACK`).
     */                                                                                                              // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /**
     * Nested depth overflow (`0702`) or preflight self-audit trip (`0704`) (`NULL:HALT`).
     */                                                                                                              // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/**
 * Fixed 20-byte `#[repr(C)]` zero-padding Flight Card POD emitted by Block 5 `C.1`.
 *
 * # Fields
 * - `rev`, `baton_mask`, `block_depth`: ABI rev (`5`), earned baton (`0x04`), nesting depth.
 * - `dar_code`, `state_flags`, `tryte5_trunk`: DAR subcode (`0 | 701..=704`), state bits, tag.
 * - `macro_cpi`, `micro_si`, `has_input`, `reserved`: dual-rail T4 verdicts, input flag, pad.
 *
 * # ABI & Memory Layout
 * - `#[repr(C)]`, exact size `20` bytes, alignment `4`, zero hidden padding:
 *   `4 + 4 + 4 + 2 + 1 + 1 + 1 + 1 + 1 + 1 = 20` bytes (pinned statically in Block 4 `A.1`).
 *
 * # Invariants
 * - `baton_mask == LEX_BATON_BIT` iff `macro_cpi == 1 && micro_si >= 0 && dar_code == 0`.
 * - `reserved` is always `0`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0701..0704 | Tryte5 243..249]`: carried in `dar_code` and `tryte5_trunk`.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct LexFlightCard {                                                                                           // | || [O.4] FC_DEF    ||
    /**
     * Interface revision stamped by preflight (`LEX_REV == 5`).
     */                                                                                                              // | || [O.4] FC_F1     ||
    pub rev: u32,                                                                                                    // | || [POD] REV       ||
    /**
     * Earned Rung-2C baton (`LEX_BATON_BIT = 0x04`) when `>= 0:AWAIT`, else `0x00`.
     */                                                                                                              // | || [O.4] FC_F2     ||
    pub baton_mask: u32,                                                                                             // | || [POD] BATON     ||
    /**
     * Observed nested Rust block-comment depth (`0` when closed).
     */                                                                                                              // | || [O.4] FC_F3     ||
    pub block_depth: u32,                                                                                            // | || [POD] DEPTH     ||
    /**
     * Module DAR subcode (`0` when clean, or `701..=704` matching `E-CORE-0701..0704`).
     */                                                                                                              // | || [O.4] FC_F4     ||
    pub dar_code: u16,                                                                                               // | || [POD] DAR_CODE  ||
    /**
     * Bitmask of lexical flags (`0x01` C-block, `0x02` Rust-block, `0x04` doc-window).
     */                                                                                                              // | || [O.4] FC_F5     ||
    pub state_flags: u8,                                                                                             // | || [POD] FLAGS     ||
    /**
     * Active Track 0 Tryte5 sentinel trunk byte (`243..=255`).
     */                                                                                                              // | || [O.4] FC_F6     ||
    pub tryte5_trunk: u8,                                                                                            // | || [POD] TRYTE5    ||
    /**
     * Macro `CPI-` ground clarity (`+1` clear, `-2` tripwire).
     */                                                                                                              // | || [O.4] FC_F7     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /**
     * Micro `-SI` verdict (`+1/0/-1/-2` matching [`LexStatus`]).
     */                                                                                                              // | || [O.4] FC_F8     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /**
     * Active state indicator (`1` when non-zero lexical state flags were supplied, else `0`).
     */                                                                                                              // | || [O.4] FC_F9     ||
    pub has_input: u8,                                                                                               // | || [POD] INPUT     ||
    /**
     * Explicit zero alignment pad byte locking exact 20-byte C-ABI size (`0`).
     */                                                                                                              // | || [O.4] FC_F10    ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
// || | - - [ Group O.4.1.b: 16-Byte Zero-Padding Rung-2C Proof Sheet POD ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.b   ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Rung-2C Proof Sheet POD synthesized in Block 4 `A.5`.
 *
 * Interlocks downward on sealed Rung 1 (`ERROR_SEALED == 1`) and Rung 2A (`ASCII_SEALED == 1`)
 * before evaluating Sec 1..Sec 4 once (`1x`) and releasing or withholding `earned_baton`.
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
 * - `[E-CORE-0701..0704 | Tryte5 243..249]`: surfaced in `escalation_code` on fault.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct LexProofSheet {                                                                                           // | || [O.4] PS_DEF    ||
    /**
     * Earned Rung-2C baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
     */                                                                                                              // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /**
     * Four-bit pass mask across Sec 1..Sec 4 (`0x000F` when all 4 sections hold).
     */                                                                                                              // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /**
     * Zero when clean, else Rung-2C DAR subcode (`701`, `702`, `703`, or `704`).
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
     * Section 3 live lexical state verdict (`+1`, `0`, `-1`, or `-2`).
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
// || | ---[ O.4.2: Canonical Rung-2C Diagnostic Code Re-Exports ([STD]) ]--------------------------------------------  | || [O.4.2] PRESETS ||
// || | - - [ Group O.4.2.a: Unclosed Block, Depth Overflow, Fence & Self-Audit Diagnostic Constants ] - - - - - - - -  | || [GRP] O.4.2.a   ||
/**
 * Re-exports the canonical Rung-2C `common::lex` diagnostic codes from Rung 1 `crate::error`.
 *
 * # Diagnostic & DAR Codes
 * - `DIAG_LEX_UNCLOSED_BLOCK`: `[E-CORE-0701 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`
 * - `DIAG_LEX_DEPTH_OVERFLOW`: `[E-CORE-0702 | Tryte5 249/0xF9 TrapBounds | NULL:HALT]`
 * - `DIAG_LEX_MALFORMED_FENCE`: `[E-CORE-0703 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`
 * - `DIAG_LEX_SELF_AUDIT`: `[E-CORE-0704 | Tryte5 243/0xF3 Halt | NULL:HALT]`
 */                                                                                                                  // | || [O.4] DOC_701   ||
pub use crate::error::{                                                                                              // | || [O.4] D701_1    ||
    DIAG_LEX_DEPTH_OVERFLOW, DIAG_LEX_MALFORMED_FENCE, DIAG_LEX_SELF_AUDIT,                                          // | || [O.4] D701_2    ||
    DIAG_LEX_UNCLOSED_BLOCK,                                                                                         // | || [O.4] D701_3    ||
};                                                                                                                 // ==| || [O.4] D704_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Divides real code from comments and strings so validators never chase false alarms.    : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Hosts `#`, C/C++, nested Rust comment strippers, doc-window and Markdown fence   : || [O.5] INTERMED  ||
// ||   :   detectors, plus C/Rust/Go token scanners cleanly beneath `vault.rs`, `core.rs`, `fmt/`, and `auditors/`.    : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-2C (`0x04`) leaf interlocking on `ERROR_SEALED` and       : || [O.5] ENGINE    ||
// ||   :   `ASCII_SEALED`, with 20B/16B PODs, 1x Proof Sheet, and zero upward crate imports.                           : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | repr_c=true | zero_unsafe=true                      : || [O.6] POSTURE   ||
// ||   : @intake_posture+ no_leak=true | audience=tri | schema_tier=standard | subsections=5 | groups=6                : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Quote-Safe Lexer Cogs                     | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Comments | [B.2] Doc & Fence | [B.3] Token Scanners | [B.4] WHY & Contract    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION ]---------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] Comment Strippers : `strip_unquoted_hash`, C/C++ & nested Rust comment strippers.  | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Windows & Fences  : `is_multiline_doc_window_open`, `md_fence_marker` & evaluator. | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Token Scanners    : C/C++, Rust (`std`/`heap`/`ident`) & Go import line scanners.  | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate  : Zero-panic O(L) byte lexers + honest `@body_contract`.         | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Quote-Safe Hash, C/C++ & Nested Rust Comment Strippers | Z=0 COMMENT_LEX ]--------------------+ || [B.1] COMMENTS  ||
// || | DOC: WHAT - Strips `#`, `//`, and `/* ... */` comments while respecting string and character escapes cleanly.   | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero-allocation `#` stripping and stateful C/Rust comment tracking power every language auditor.    | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Byte-level single-pass state machines handling `\"`, `\'`, TOML single quotes, and nested Rust `/*`.| || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Native `#`, C/C++ & Nested Rust Comment Strippers ([MIN/REQ]) ]------------------------------------ | || [B.1.1] STRIP   ||
// || | - - [ Group B.1.1.a: `strip_unquoted_hash`, `strip_c_comments_on_line` & `strip_rust_comments_on_line` ] - - -  | || [GRP] B.1.1.a   ||
/**
 * Strips unquoted trailing `# ...` comments cleanly across TOML, CMake, and Slate lines.
 *
 * Tracks double-quoted strings (`"..."` with `\` escapes) and single-quoted TOML literal strings
 * (`'...'`, where backslashes stay literal) so `#` inside literals never truncates active data
 * while Option A hash-rail right-hand gutters strip cleanly with zero heap allocation.
 *
 * # Arguments
 * - `line`: Single 7-bit ASCII line slice from a `#`-commented file (TOML, CMake, Slate, Shell).
 *
 * # Returns
 * - Borrowed prefix `&str` of `line` ending directly before the first unquoted `#`, or all of
 *   `line` when no unquoted `#` appears.
 *
 * # Panics & Invariants
 * - Never panics; zero heap allocation, `O(line.len())` byte scan preserving UTF-8 boundaries.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0704 | Tryte5 243/0xF3 Halt | NULL:HALT]`: quote preservation checked in self-audit.
 */                                                                                                                  // | || [B.1] DOC_HSH   ||
#[must_use]                                                                                                          // | || [B.1] MU_HSH    ||
pub fn strip_unquoted_hash(line: &str) -> &str {                                                                     // | || [B.1] FN_HSH    ||
    let bytes = line.as_bytes();                                                                                     // | || [B.1] HSH_B     ||
    let mut in_double = false;                                                                                       // | || [B.1] HSH_D     ||
    let mut in_single = false;                                                                                       // | || [B.1] HSH_S     ||
    let mut escaped = false;                                                                                         // | || [B.1] HSH_E     ||
    let mut i = 0usize;                                                                                              // | || [B.1] HSH_I     ||
    while i < bytes.len() {                                                                                          // | || [B.1] HSH_LP    ||
        let b = bytes[i];                                                                                            // | || [B.1] HSH_BY    ||
        if in_double {                                                                                               // | || [B.1] HSH_D1    ||
            if escaped {                                                                                             // | || [B.1] HSH_D2    ||
                escaped = false;                                                                                     // | || [B.1] HSH_D3    ||
            } else if b == b'\\' {                                                                                   // | || [B.1] HSH_D4    ||
                escaped = true;                                                                                      // | || [B.1] HSH_D5    ||
            } else if b == b'"' {                                                                                    // | || [B.1] HSH_D6    ||
                in_double = false;                                                                                   // | || [B.1] HSH_D7    ||
            }                                                                                                        // | || [B.1] HSH_D8    ||
        } else if in_single {                                                                                        // | || [B.1] HSH_S1    ||
            if b == b'\'' {                                                                                          // | || [B.1] HSH_S2    ||
                in_single = false;                                                                                   // | || [B.1] HSH_S3    ||
            }                                                                                                        // | || [B.1] HSH_S4    ||
        } else if b == b'"' {                                                                                        // | || [B.1] HSH_OD    ||
            in_double = true;                                                                                        // | || [B.1] HSH_OD1   ||
        } else if b == b'\'' && bytes[i + 1..].contains(&b'\'') {                                                    // | || [B.1] HSH_OS    ||
            in_single = true;                                                                                        // | || [B.1] HSH_OS1   ||
        } else if b == b'#' {                                                                                        // | || [B.1] HSH_CUT   ||
            return &line[..i];                                                                                     // ==| || [B.1] HSH_RET   ||
        }                                                                                                            // | || [B.1] HSH_IF    ||
        i += 1;                                                                                                      // | || [B.1] HSH_INC   ||
    }                                                                                                                // | || [B.1] HSH_LPE   ||
    line                                                                                                             // | || [B.1] HSH_ALL   ||
}                                                                                                                    // | || [B.1] FN_HSHE   ||
/**
 * Strips `//` and C/C++ block comments from `line`, updating `in_block_comment` across lines.
 *
 * Preserves double-quoted strings and single-quoted character literals including `\` escapes.
 *
 * # Arguments
 * - `line`: Single 7-bit ASCII source line to strip.
 * - `in_block_comment`: Mutable cross-line C block-comment state flag.
 *
 * # Returns
 * - Owned `String` containing active non-comment code bytes from `line`.
 *
 * # Panics & Invariants
 * - Never panics; `O(line.len())` single-pass scan updating `*in_block_comment` deterministically.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0701 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: unclosed `*in_block_comment`.
 */                                                                                                                  // | || [B.1] DOC_CC    ||
#[must_use]                                                                                                          // | || [B.1] MU_CC     ||
pub fn strip_c_comments_on_line(line: &str, in_block_comment: &mut bool) -> String {                                 // | || [B.1] FN_CC     ||
    let bytes = line.as_bytes();                                                                                     // | || [B.1] CC_B      ||
    let mut out = String::with_capacity(bytes.len());                                                                // | || [B.1] CC_OUT    ||
    let mut i = 0usize;                                                                                              // | || [B.1] CC_I      ||
    let mut in_str = false;                                                                                          // | || [B.1] CC_STR    ||
    let mut in_chr = false;                                                                                          // | || [B.1] CC_CHR    ||
    while i < bytes.len() {                                                                                          // | || [B.1] CC_LP     ||
        if *in_block_comment {                                                                                       // | || [B.1] CC_B0     ||
            if i + 1 < bytes.len() && bytes[i] == b'*' && bytes[i + 1] == b'/' {                                     // | || [B.1] CC_B1     ||
                *in_block_comment = false;                                                                           // | || [B.1] CC_B2     ||
                i += 2;                                                                                              // | || [B.1] CC_B3     ||
            } else {                                                                                                 // | || [B.1] CC_B4     ||
                i += 1;                                                                                              // | || [B.1] CC_B5     ||
            }                                                                                                        // | || [B.1] CC_B6     ||
            continue;                                                                                                // | || [B.1] CC_B7     ||
        }                                                                                                            // | || [B.1] CC_BE     ||
        let b = bytes[i];                                                                                            // | || [B.1] CC_BY     ||
        if in_str {                                                                                                  // | || [B.1] CC_S0     ||
            out.push(b as char);                                                                                     // | || [B.1] CC_S1     ||
            if b == b'\\' && i + 1 < bytes.len() {                                                                   // | || [B.1] CC_S2     ||
                out.push(bytes[i + 1] as char);                                                                      // | || [B.1] CC_S3     ||
                i += 2;                                                                                              // | || [B.1] CC_S4     ||
                continue;                                                                                            // | || [B.1] CC_S5     ||
            }                                                                                                        // | || [B.1] CC_S6     ||
            if b == b'"' { in_str = false; }                                                                         // | || [B.1] CC_S7     ||
            i += 1;                                                                                                  // | || [B.1] CC_S8     ||
            continue;                                                                                                // | || [B.1] CC_S9     ||
        }                                                                                                            // | || [B.1] CC_SE     ||
        if in_chr {                                                                                                  // | || [B.1] CC_C0     ||
            out.push(b as char);                                                                                     // | || [B.1] CC_C1     ||
            if b == b'\\' && i + 1 < bytes.len() {                                                                   // | || [B.1] CC_C2     ||
                out.push(bytes[i + 1] as char);                                                                      // | || [B.1] CC_C3     ||
                i += 2;                                                                                              // | || [B.1] CC_C4     ||
                continue;                                                                                            // | || [B.1] CC_C5     ||
            }                                                                                                        // | || [B.1] CC_C6     ||
            if b == b'\'' { in_chr = false; }                                                                        // | || [B.1] CC_C7     ||
            i += 1;                                                                                                  // | || [B.1] CC_C8     ||
            continue;                                                                                                // | || [B.1] CC_C9     ||
        }                                                                                                            // | || [B.1] CC_CE     ||
        if b == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'/' { break; }                                       // | || [B.1] CC_SL     ||
        if b == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {                                                // | || [B.1] CC_OB     ||
            *in_block_comment = true;                                                                                // | || [B.1] CC_OB1    ||
            i += 2;                                                                                                  // | || [B.1] CC_OB2    ||
            continue;                                                                                                // | || [B.1] CC_OB3    ||
        }                                                                                                            // | || [B.1] CC_OBE    ||
        if b == b'"' { in_str = true; } else if b == b'\'' { in_chr = true; }                                        // | || [B.1] CC_Q      ||
        out.push(b as char);                                                                                         // | || [B.1] CC_P      ||
        i += 1;                                                                                                      // | || [B.1] CC_INC    ||
    }                                                                                                                // | || [B.1] CC_LPE    ||
    out                                                                                                            // ==| || [B.1] CC_RET    ||
}                                                                                                                    // | || [B.1] FN_CCE    ||
/**
 * Strips `//` and nested Rust block comments from `line`, updating `block_depth`.
 *
 * Tracks arbitrary nested block comments while preserving quoted Rust strings.
 *
 * # Arguments
 * - `line`: Single 7-bit ASCII Rust source line to strip.
 * - `block_depth`: Mutable cross-line nesting counter for Rust block comments.
 *
 * # Returns
 * - Owned `String` holding active non-comment code bytes from `line`.
 *
 * # Panics & Invariants
 * - Never panics; `O(line.len())` single-pass scan; pair with [`eval_lex_state_status`] to cap
 *   depth against [`LEX_MAX_BLOCK_DEPTH`] (`64`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0701 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: unclosed `*block_depth > 0`.
 * - `[E-CORE-0702 | Tryte5 249/0xF9 TrapBounds | NULL:HALT]`: `*block_depth > 64`.
 */                                                                                                                  // | || [B.1] DOC_RC    ||
#[must_use]                                                                                                          // | || [B.1] MU_RC     ||
pub fn strip_rust_comments_on_line(line: &str, block_depth: &mut usize) -> String {                                  // | || [B.1] FN_RC     ||
    let bytes = line.as_bytes();                                                                                     // | || [B.1] RC_B      ||
    let mut out = String::with_capacity(bytes.len());                                                                // | || [B.1] RC_OUT    ||
    let mut i = 0usize;                                                                                              // | || [B.1] RC_I      ||
    let mut in_str = false;                                                                                          // | || [B.1] RC_STR    ||
    while i < bytes.len() {                                                                                          // | || [B.1] RC_LP     ||
        if *block_depth > 0 {                                                                                        // | || [B.1] RC_D0     ||
            if i + 1 < bytes.len() && bytes[i] == b'/' && bytes[i + 1] == b'*' {                                     // | || [B.1] RC_D1     ||
                *block_depth += 1;                                                                                   // | || [B.1] RC_D2     ||
                i += 2;                                                                                              // | || [B.1] RC_D3     ||
            } else if i + 1 < bytes.len() && bytes[i] == b'*' && bytes[i + 1] == b'/' {                              // | || [B.1] RC_D4     ||
                *block_depth -= 1;                                                                                   // | || [B.1] RC_D5     ||
                i += 2;                                                                                              // | || [B.1] RC_D6     ||
            } else {                                                                                                 // | || [B.1] RC_D7     ||
                i += 1;                                                                                              // | || [B.1] RC_D8     ||
            }                                                                                                        // | || [B.1] RC_D9     ||
            continue;                                                                                                // | || [B.1] RC_D10    ||
        }                                                                                                            // | || [B.1] RC_DE     ||
        let b = bytes[i];                                                                                            // | || [B.1] RC_BY     ||
        if in_str {                                                                                                  // | || [B.1] RC_S0     ||
            out.push(b as char);                                                                                     // | || [B.1] RC_S1     ||
            if b == b'\\' && i + 1 < bytes.len() {                                                                   // | || [B.1] RC_S2     ||
                out.push(bytes[i + 1] as char);                                                                      // | || [B.1] RC_S3     ||
                i += 2;                                                                                              // | || [B.1] RC_S4     ||
                continue;                                                                                            // | || [B.1] RC_S5     ||
            }                                                                                                        // | || [B.1] RC_S6     ||
            if b == b'"' { in_str = false; }                                                                         // | || [B.1] RC_S7     ||
            i += 1;                                                                                                  // | || [B.1] RC_S8     ||
            continue;                                                                                                // | || [B.1] RC_S9     ||
        }                                                                                                            // | || [B.1] RC_SE     ||
        if b == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'/' { break; }                                       // | || [B.1] RC_SL     ||
        if b == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {                                                // | || [B.1] RC_OB     ||
            *block_depth += 1;                                                                                       // | || [B.1] RC_OB1    ||
            i += 2;                                                                                                  // | || [B.1] RC_OB2    ||
            continue;                                                                                                // | || [B.1] RC_OB3    ||
        }                                                                                                            // | || [B.1] RC_OBE    ||
        if b == b'"' { in_str = true; }                                                                              // | || [B.1] RC_Q      ||
        out.push(b as char);                                                                                         // | || [B.1] RC_P      ||
        i += 1;                                                                                                      // | || [B.1] RC_INC    ||
    }                                                                                                                // | || [B.1] RC_LPE    ||
    out                                                                                                            // ==| || [B.1] RC_RET    ||
}                                                                                                                    // | || [B.1] FN_RCE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Doc-Window, Markdown Fence & Lexical State Classifiers | Z=0 WINDOW_FENCE ]-----------------+ || [B.2] WINDOWS   ||
// || | DOC: WHAT - Detects Option A multi-line doc windows, Markdown fences, and evaluates lexical state health.       | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Shared by `core.rs`, `fmt/engine.rs`, `fmt/zones.rs`, `metadata`, and C/Rust auditors without loops.| || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Pure O(L) prefix/run checks plus T4 state classification onto `E-CORE-0701..0702`.                  | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Multi-Line Doc Window, Fence Marker & T4 State Evaluator ([MIN/REQ]) ]----------------------------- | || [B.2.1] WIN_FNC ||
// || | - - [ Group B.2.1.a: `is_multiline_doc_window_open`, `md_fence_marker` & `eval_lex_state_status` ] - - - - - -  | || [GRP] B.2.1.a   ||
/**
 * Returns `true` when `line` opens an Option A Multi-Line Docstring Window without closing on
 * the same line or carrying a double-pipe right rail.
 *
 * # Arguments
 * - `line`: Single raw source line inspected for a block-comment doc-window opening delimiter.
 *
 * # Returns
 * - `true` when trimmed `line` opens a multi-line block-comment doc header without closing on
 *   the same line and carries no right-hand gutter rail; otherwise `false`.
 *
 * # Panics & Invariants
 * - Never panics; zero allocation, `O(line.len())`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0703 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: malformed doc-window delimiter.
 */                                                                                                                  // | || [B.2] DOC_MDW   ||
#[must_use]                                                                                                          // | || [B.2] MU_MDW    ||
pub fn is_multiline_doc_window_open(line: &str) -> bool {                                                            // | || [B.2] FN_MDW    ||
    let tr = line.trim_start();                                                                                      // | || [B.2] MDW_TR    ||
    (tr.starts_with("/**") || tr.starts_with("/*!") || tr == "/*")                                                   // | || [B.2] MDW_C1    ||
        && !line.contains("*/")                                                                                      // | || [B.2] MDW_C2    ||
        && !line.contains("||")                                                                                    // ==| || [B.2] MDW_C3    ||
}                                                                                                                    // | || [B.2] FN_MDWE   ||
/**
 * Parses a trimmed Markdown fenced code opener or closer (` ``` ` or ` ~~~ ` of length `>= 3`).
 *
 * # Arguments
 * - `trimmed`: Leading-whitespace-trimmed Markdown line slice.
 *
 * # Returns
 * - `Some((fence_byte, run_len))` when `trimmed` begins with at least [`MD_FENCE_MIN_LEN`] (`3`)
 *   identical backtick (`b'\x60'`) or tilde (`b'~'`) bytes; otherwise `None`.
 *
 * # Panics & Invariants
 * - Never panics; zero allocation, `O(run_len)` scan.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0703 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: malformed fence delimiter state.
 */                                                                                                                  // | || [B.2] DOC_FNC   ||
#[must_use]                                                                                                          // | || [B.2] MU_FNC    ||
pub fn md_fence_marker(trimmed: &str) -> Option<(u8, usize)> {                                                       // | || [B.2] FN_FNC    ||
    let first = trimmed.as_bytes().first().copied()?;                                                                // | || [B.2] FNC_B0    ||
    if first != b'`' && first != b'~' {                                                                              // | || [B.2] FNC_CHK   ||
        return None;                                                                                                 // | || [B.2] FNC_NO    ||
    }                                                                                                                // | || [B.2] FNC_CE    ||
    let count = trimmed.bytes().take_while(|&b| b == first).count();                                                 // | || [B.2] FNC_CNT   ||
    (count >= MD_FENCE_MIN_LEN).then_some((first, count))                                                          // ==| || [B.2] FNC_RET   ||
}                                                                                                                    // | || [B.2] FN_FNCE   ||
/**
 * Evaluates lexical block-comment and doc-window state into `(LexStatus, flags, dar_code)`.
 *
 * # Arguments
 * - `in_c_block`: `true` if a C/C++ block comment remains unclosed at EOF.
 * - `rust_depth`: Active Rust nested block-comment depth (`0` when balanced).
 * - `doc_window`: `true` if currently inside an Option A multi-line doc window.
 *
 * # Returns
 * - `(LexStatus, state_flags, dar_code)` where `state_flags` packs `0x01` (C-block), `0x02`
 *   (Rust-block), and `0x04` (doc-window).
 *
 * # Panics & Invariants
 * - Never panics; pure `const fn`, `O(1)`. Depth overflow (`> 64`) strictly dominates unclosed
 *   block rollback (`701`) and calm doc-window standby (`0:AWAIT`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0702 | Tryte5 249/0xF9 TrapBounds | NULL:HALT]`: `rust_depth > 64`.
 * - `[E-CORE-0701 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: `in_c_block` or `rust_depth > 0`.
 */                                                                                                                  // | || [B.2] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.2] MU_EV     ||
pub const fn eval_lex_state_status(                                                                                  // | || [B.2] FN_EV     ||
    in_c_block: bool,                                                                                                // | || [B.2] EV_A1     ||
    rust_depth: usize,                                                                                               // | || [B.2] EV_A2     ||
    doc_window: bool,                                                                                                // | || [B.2] EV_A3     ||
) -> (LexStatus, u8, u16) {                                                                                          // | || [B.2] EV_SIG    ||
    let mut flags: u8 = 0;                                                                                           // | || [B.2] EV_F0     ||
    if in_c_block { flags |= 0x01; }                                                                                 // | || [B.2] EV_F1     ||
    if rust_depth > 0 { flags |= 0x02; }                                                                             // | || [B.2] EV_F2     ||
    if doc_window { flags |= 0x04; }                                                                                 // | || [B.2] EV_F3     ||
    if rust_depth > LEX_MAX_BLOCK_DEPTH {                                                                            // | || [B.2] EV_OVF    ||
        (LexStatus::Halt, flags, 702)                                                                                // | || [B.2] EV_702    ||
    } else if in_c_block || rust_depth > 0 {                                                                         // | || [B.2] EV_UNC    ||
        (LexStatus::Rollback, flags, 701)                                                                            // | || [B.2] EV_701    ||
    } else if doc_window {                                                                                           // | || [B.2] EV_AW     ||
        (LexStatus::Await, flags, 0)                                                                                 // | || [B.2] EV_AW0    ||
    } else {                                                                                                         // | || [B.2] EV_OK     ||
        (LexStatus::Proceed, flags, 0)                                                                             // ==| || [B.2] EV_OK0    ||
    }                                                                                                                // | || [B.2] EV_END    ||
}                                                                                                                    // | || [B.2] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Shared C/C++, Rust & Go Quote-Safe Token Scanners | Z=0 TOKEN_SCANNERS ]----------------------+ || [B.3] SCANNERS  ||
// || | DOC: WHAT - Hosts quote-safe C/C++ call/ident, Rust std/heap/ident, and Go import line scanners natively.       | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates sideways `languages/traditional/{c,rust,go} -> framework/opening` coupling cleanly.      | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Byte-bounded identifier matching ignoring quoted string payloads across C, Rust, and Go sources.    | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: C/C++, Rust & Go Quote-Safe Lexical Scanners ([STD]) ]--------------------------------------------- | || [B.3.1] TOK_SCN ||
// || | - - [ Group B.3.1.a: C/C++ Call & Standalone Identifier Scanners ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/**
 * Returns `true` when C/C++ call symbol `sym` appears with a left ident boundary before `(`.
 *
 * # Arguments
 * - `code`: Comment-stripped C/C++ code line slice.
 * - `sym`: Bare identifier name of the call target (e.g., `"malloc"`, `"calloc"`).
 *
 * # Returns
 * - `true` if `sym` appears preceded by a non-ident character (or start of line) and followed by
 *   optional whitespace and `'('`; otherwise `false`.
 *
 * # Panics & Invariants
 * - Never panics; `O(code.len())` substring scan with zero heap allocation.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0704 | Tryte5 243/0xF3 Halt | NULL:HALT]`: boundary matching checked in self-audit.
 */                                                                                                                  // | || [B.3] DOC_CCAL  ||
#[must_use]                                                                                                          // | || [B.3] MU_CCAL   ||
pub fn has_c_call_token(code: &str, sym: &str) -> bool {                                                             // | || [B.3] FN_CCAL   ||
    let bytes = code.as_bytes();                                                                                     // | || [B.3] CCAL_B    ||
    let mut offset = 0usize;                                                                                         // | || [B.3] CCAL_O    ||
    while let Some(pos) = code[offset..].find(sym) {                                                                 // | || [B.3] CCAL_LP   ||
        let start = offset + pos;                                                                                    // | || [B.3] CCAL_S    ||
        let end = start + sym.len();                                                                                 // | || [B.3] CCAL_E    ||
        let left_ok = start == 0                                                                                     // | || [B.3] CCAL_L1   ||
            || !(bytes[start - 1].is_ascii_alphanumeric() || bytes[start - 1] == b'_');                              // | || [B.3] CCAL_L2   ||
        if left_ok && code[end..].trim_start().starts_with('(') {                                                    // | || [B.3] CCAL_OK   ||
            return true;                                                                                           // ==| || [B.3] CCAL_T    ||
        }                                                                                                            // | || [B.3] CCAL_IFE  ||
        offset = end;                                                                                                // | || [B.3] CCAL_INC  ||
    }                                                                                                                // | || [B.3] CCAL_LPE  ||
    false                                                                                                            // | || [B.3] CCAL_F    ||
}                                                                                                                    // | || [B.3] FN_CCALE  ||
/**
 * Returns `true` when standalone C/C++ identifier `ident` appears outside double-quoted strings.
 *
 * # Arguments
 * - `code`: Comment-stripped C/C++ code line slice.
 * - `ident`: Identifier token to locate with both left and right word boundaries.
 *
 * # Returns
 * - `true` when `ident` occurs unquoted and bounded on both sides; otherwise `false`.
 *
 * # Panics & Invariants
 * - Never panics; delegates directly to [`find_unquoted_rust_token`] with zero allocation.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0704 | Tryte5 243/0xF3 Halt | NULL:HALT]`: quote skipping verified in self-audit.
 */                                                                                                                  // | || [B.3] DOC_CID   ||
#[must_use]                                                                                                          // | || [B.3] MU_CID    ||
pub fn has_standalone_c_ident(code: &str, ident: &str) -> bool {                                                     // | || [B.3] FN_CID    ||
    find_unquoted_rust_token(code, ident, true, true)                                                              // ==| || [B.3] CID_CALL  ||
}                                                                                                                    // | || [B.3] FN_CIDE   ||
// || | - - [ Group B.3.1.b: Rust Unquoted Token, `std`/`alloc`, Heap & Go Import Scanners ] - - - - - - - - - - - - -  | || [GRP] B.3.1.b   ||
/**
 * Searches `code` for `pat` outside double-quoted strings with optional ident boundary checks.
 *
 * # Arguments
 * - `code`: Comment-stripped source line slice.
 * - `pat`: Non-empty byte pattern to search for outside `"..."` literals.
 * - `left_bound`: Require a non-`[A-Za-z0-9_]` byte (or line start) directly before `pat`.
 * - `right_bound`: Require a non-`[A-Za-z0-9_]` byte (or line end) directly after `pat`.
 *
 * # Returns
 * - `true` on the first unquoted boundary-compliant occurrence of `pat`; `false` on empty `pat`
 *   or no match.
 *
 * # Panics & Invariants
 * - Never panics; handles empty or longer-than-input `pat` safely and respects `\"` escapes.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0704 | Tryte5 243/0xF3 Halt | NULL:HALT]`: string-literal guard checked in audit.
 */                                                                                                                  // | || [B.3] DOC_RTOK  ||
#[must_use]                                                                                                          // | || [B.3] MU_RTOK   ||
pub fn find_unquoted_rust_token(                                                                                     // | || [B.3] FN_RTOK   ||
    code: &str,                                                                                                      // | || [B.3] RTOK_A1   ||
    pat: &str,                                                                                                       // | || [B.3] RTOK_A2   ||
    left_bound: bool,                                                                                                // | || [B.3] RTOK_A3   ||
    right_bound: bool,                                                                                               // | || [B.3] RTOK_A4   ||
) -> bool {                                                                                                          // | || [B.3] RTOK_SIG  ||
    let bytes = code.as_bytes();                                                                                     // | || [B.3] RTOK_B    ||
    let target = pat.as_bytes();                                                                                     // | || [B.3] RTOK_T    ||
    if target.is_empty() || target.len() > bytes.len() { return false; }                                             // | || [B.3] RTOK_G    ||
    let mut in_string = false;                                                                                       // | || [B.3] RTOK_S    ||
    let mut i = 0usize;                                                                                              // | || [B.3] RTOK_I    ||
    while i < bytes.len() {                                                                                          // | || [B.3] RTOK_LP   ||
        let b = bytes[i];                                                                                            // | || [B.3] RTOK_BY   ||
        if b == b'"' {                                                                                               // | || [B.3] RTOK_Q0   ||
            let escaped = i > 0 && bytes[i - 1] == b'\\';                                                            // | || [B.3] RTOK_Q1   ||
            if !escaped { in_string = !in_string; }                                                                  // | || [B.3] RTOK_Q2   ||
            i += 1;                                                                                                  // | || [B.3] RTOK_Q3   ||
            continue;                                                                                                // | || [B.3] RTOK_Q4   ||
        }                                                                                                            // | || [B.3] RTOK_QE   ||
        if !in_string                                                                                                // | || [B.3] RTOK_M0   ||
            && i + target.len() <= bytes.len()                                                                       // | || [B.3] RTOK_M1   ||
            && &bytes[i..i + target.len()] == target                                                                 // | || [B.3] RTOK_M2   ||
        {                                                                                                            // | || [B.3] RTOK_M3   ||
            let left_ok = !left_bound                                                                                // | || [B.3] RTOK_L1   ||
                || i == 0                                                                                            // | || [B.3] RTOK_L2   ||
                || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_');                                  // | || [B.3] RTOK_L3   ||
            let end = i + target.len();                                                                              // | || [B.3] RTOK_E0   ||
            let right_ok = !right_bound                                                                              // | || [B.3] RTOK_R1   ||
                || end == bytes.len()                                                                                // | || [B.3] RTOK_R2   ||
                || !(bytes[end].is_ascii_alphanumeric() || bytes[end] == b'_');                                      // | || [B.3] RTOK_R3   ||
            if left_ok && right_ok { return true; }                                                                // ==| || [B.3] RTOK_HIT  ||
        }                                                                                                            // | || [B.3] RTOK_ME   ||
        i += 1;                                                                                                      // | || [B.3] RTOK_INC  ||
    }                                                                                                                // | || [B.3] RTOK_LPE  ||
    false                                                                                                            // | || [B.3] RTOK_F    ||
}                                                                                                                    // | || [B.3] FN_RTOKE  ||
/**
 * Returns `true` when standalone identifier `ident` appears outside Rust string literals.
 *
 * # Arguments
 * - `code`: Comment-stripped Rust code line slice.
 * - `ident`: Identifier token checked with both left and right `[A-Za-z0-9_]` boundaries.
 *
 * # Returns
 * - `true` if `ident` occurs outside double-quoted strings with clean boundaries; else `false`.
 *
 * # Panics & Invariants
 * - Never panics; zero allocation via [`find_unquoted_rust_token`].
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0704 | Tryte5 243/0xF3 Halt | NULL:HALT]`: identifier isolation checked in audit.
 */                                                                                                                  // | || [B.3] DOC_RID   ||
#[must_use]                                                                                                          // | || [B.3] MU_RID    ||
pub fn has_standalone_rust_ident(code: &str, ident: &str) -> bool {                                                  // | || [B.3] FN_RID    ||
    find_unquoted_rust_token(code, ident, true, true)                                                              // ==| || [B.3] RID_CALL  ||
}                                                                                                                    // | || [B.3] FN_RIDE   ||
/**
 * Returns `true` when hosted `std::` or `alloc::` imports/paths appear outside Rust strings.
 *
 * # Arguments
 * - `code`: Comment-stripped Rust code line slice.
 *
 * # Returns
 * - `true` when `use std::`, `use alloc::`, `extern crate std`, `extern crate alloc`, or `std::`
 *   appears outside string literals; otherwise `false`.
 *
 * # Panics & Invariants
 * - Never panics; zero allocation, used by `no_std` Track 0 Rust language auditors.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0704 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `no_std` scanner checked in self-audit.
 */                                                                                                                  // | || [B.3] DOC_RSTD  ||
#[must_use]                                                                                                          // | || [B.3] MU_RSTD   ||
pub fn has_rust_std_import(code: &str) -> bool {                                                                     // | || [B.3] FN_RSTD   ||
    find_unquoted_rust_token(code, "use std::", true, false)                                                         // | || [B.3] RSTD_1    ||
        || find_unquoted_rust_token(code, "use alloc::", true, false)                                                // | || [B.3] RSTD_2    ||
        || find_unquoted_rust_token(code, "extern crate std", true, true)                                            // | || [B.3] RSTD_3    ||
        || find_unquoted_rust_token(code, "extern crate alloc", true, true)                                          // | || [B.3] RSTD_4    ||
        || find_unquoted_rust_token(code, "std::", true, false)                                                    // ==| || [B.3] RSTD_5    ||
}                                                                                                                    // | || [B.3] FN_RSTDE  ||
/**
 * Returns `true` when dynamic heap types or macros appear outside Rust string literals.
 *
 * # Arguments
 * - `code`: Comment-stripped Rust code line slice.
 *
 * # Returns
 * - `true` when `Vec::`, `String::`, `Box::`, `BTreeMap::`, `HashMap::`, `vec![`, or `format!(`
 *   appears outside double-quoted strings; otherwise `false`.
 *
 * # Panics & Invariants
 * - Never panics; zero allocation, guards `ALLOC_ZERO_HEAP` Rust modules cleanly.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0704 | Tryte5 243/0xF3 Halt | NULL:HALT]`: heap-token scanner checked in audit.
 */                                                                                                                  // | || [B.3] DOC_RHP   ||
#[must_use]                                                                                                          // | || [B.3] MU_RHP    ||
pub fn has_rust_heap_alloc(code: &str) -> bool {                                                                     // | || [B.3] FN_RHP    ||
    find_unquoted_rust_token(code, "Vec::", true, false)                                                             // | || [B.3] RHP_1     ||
        || find_unquoted_rust_token(code, "String::", true, false)                                                   // | || [B.3] RHP_2     ||
        || find_unquoted_rust_token(code, "Box::", true, false)                                                      // | || [B.3] RHP_3     ||
        || find_unquoted_rust_token(code, "BTreeMap::", true, false)                                                 // | || [B.3] RHP_4     ||
        || find_unquoted_rust_token(code, "HashMap::", true, false)                                                  // | || [B.3] RHP_5     ||
        || find_unquoted_rust_token(code, "vec![", true, false)                                                      // | || [B.3] RHP_6     ||
        || find_unquoted_rust_token(code, "format!(", true, false)                                                 // ==| || [B.3] RHP_7     ||
}                                                                                                                    // | || [B.3] FN_RHPE   ||
/**
 * Inspects a comment-stripped Go line for `import` statements, returning
 * `(saw_cgo, saw_external_module)` without false-positiving on stdlib or relative imports.
 *
 * # Arguments
 * - `active`: Comment-stripped Go source line slice.
 * - `in_import_block`: Mutable cross-line flag tracking parenthesized `import ( ... )` blocks.
 *
 * # Returns
 * - `(saw_cgo, saw_external_module)`: `saw_cgo` is `true` on `import "C"`; `saw_external_module`
 *   is `true` when an import path's first segment contains `.` (excluding `.` and `..`).
 *
 * # Panics & Invariants
 * - Never panics; zero allocation, updates `*in_import_block` on `(` open and `)` close.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0704 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Go 0-dep import rule checked in audit.
 */                                                                                                                  // | || [B.3] DOC_GOI   ||
#[must_use]                                                                                                          // | || [B.3] MU_GOI    ||
pub fn scan_go_import_line(active: &str, in_import_block: &mut bool) -> (bool, bool) {                               // | || [B.3] FN_GOI    ||
    let trimmed = active.trim();                                                                                     // | || [B.3] GOI_TR    ||
    if trimmed.is_empty() { return (false, false); }                                                                 // | || [B.3] GOI_EMP   ||
    let starts_import = trimmed == "import"                                                                          // | || [B.3] GOI_S1    ||
        || trimmed.starts_with("import ")                                                                            // | || [B.3] GOI_S2    ||
        || trimmed.starts_with("import(")                                                                            // | || [B.3] GOI_S3    ||
        || trimmed.starts_with("import\t");                                                                          // | || [B.3] GOI_S4    ||
    if starts_import && trimmed.contains('(') && !trimmed.contains(')') {                                            // | || [B.3] GOI_OP    ||
        *in_import_block = true;                                                                                     // | || [B.3] GOI_OP1   ||
    } else if !starts_import && !*in_import_block {                                                                  // | || [B.3] GOI_NO    ||
        return (false, false);                                                                                       // | || [B.3] GOI_NO1   ||
    }                                                                                                                // | || [B.3] GOI_OPE   ||
    let mut saw_cgo = false;                                                                                         // | || [B.3] GOI_CGO   ||
    let mut saw_ext = false;                                                                                         // | || [B.3] GOI_EXT   ||
    let bytes = trimmed.as_bytes();                                                                                  // | || [B.3] GOI_B     ||
    let mut i = 0usize;                                                                                              // | || [B.3] GOI_I     ||
    while i < bytes.len() {                                                                                          // | || [B.3] GOI_LP    ||
        if bytes[i] == b'"' {                                                                                        // | || [B.3] GOI_Q0    ||
            i += 1;                                                                                                  // | || [B.3] GOI_Q1    ||
            let start = i;                                                                                           // | || [B.3] GOI_Q2    ||
            while i < bytes.len() {                                                                                  // | || [B.3] GOI_QLP   ||
                if bytes[i] == b'"' && bytes[i - 1] != b'\\' { break; }                                              // | || [B.3] GOI_QBR   ||
                i += 1;                                                                                              // | || [B.3] GOI_QI    ||
            }                                                                                                        // | || [B.3] GOI_QLE   ||
            if i < bytes.len() {                                                                                     // | || [B.3] GOI_CHK   ||
                let path = &trimmed[start..i];                                                                       // | || [B.3] GOI_PTH   ||
                if path == "C" {                                                                                     // | || [B.3] GOI_C1    ||
                    saw_cgo = true;                                                                                  // | || [B.3] GOI_C2    ||
                } else {                                                                                             // | || [B.3] GOI_E0    ||
                    let first_seg = path.split('/').next().unwrap_or("");                                            // | || [B.3] GOI_E1    ||
                    if !first_seg.is_empty()                                                                         // | || [B.3] GOI_E2    ||
                        && first_seg != "."                                                                          // | || [B.3] GOI_E3    ||
                        && first_seg != ".."                                                                         // | || [B.3] GOI_E4    ||
                        && first_seg.contains('.')                                                                   // | || [B.3] GOI_E5    ||
                    {                                                                                                // | || [B.3] GOI_E6    ||
                        saw_ext = true;                                                                              // | || [B.3] GOI_E7    ||
                    }                                                                                                // | || [B.3] GOI_E8    ||
                }                                                                                                    // | || [B.3] GOI_CE    ||
                i += 1;                                                                                              // | || [B.3] GOI_INC   ||
            }                                                                                                        // | || [B.3] GOI_CHKE  ||
        } else {                                                                                                     // | || [B.3] GOI_EL    ||
            i += 1;                                                                                                  // | || [B.3] GOI_ELI   ||
        }                                                                                                            // | || [B.3] GOI_IFE   ||
    }                                                                                                                // | || [B.3] GOI_LPE   ||
    if *in_import_block && trimmed.contains(')') { *in_import_block = false; }                                       // | || [B.3] GOI_CLS   ||
    (saw_cgo, saw_ext)                                                                                             // ==| || [B.3] GOI_RET   ||
}                                                                                                                    // | || [B.3] FN_GOIE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: [WHY] Tri-Audience Body Rationale & @body_contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - + || [B.4] WHY       ||
// ||   : For Everyday Builders: One quote-safe scanner separates comments, fences, and imports cleanly everywhere.     : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Consolidates 13 lexical primitives beneath `vault.rs`, `core.rs`, `fmt/`, and    : || [B.4] INTERMED  ||
// ||   :   all framework/traditional language auditors with zero panic paths and zero external crates.                 : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Breaks Pass-1 upward `lex -> core` and sideways `lang -> opening` loops : || [B.4] ENGINE    ||
// ||   :   so every language auditor reads strictly downward into sealed Rung 2C (`LEX_BATON_BIT = 0x04`).             : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | archetype=operational | subsystems=3 | zero_deps=true                    : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_unsafe=true | bounds_checked=true | no_leak=true | audience=tri                          : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ schema_tier=standard | subsections=3 | groups=4                                               : || [B.4] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [PROTO] DAR QA | AUDIT --> CLOSING | Lexer Static & Unit Suite   | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Chambers: [A.0] Map | [A.1] VERIFY | [A.2] VALIDATE | [A.3] TRIAD | [A.4] EMERGE | [A.5] PROOF | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: AUDIT INDEX (class=rust_audit.lib | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]-----------------+ || [A.0] INDEX     ||
// || | - [A.1] [VERIFY]   [MIN/REQ] Static Calipers  : 7 const assertions locking Rev 5, baton `0x04`, seals & PODs.   | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] [MIN/REQ] lex_self_audit   : Non-destructive probe across `#`, C/C++, Rust, Go & doc windows.| || [A.0] ITEM_2    ||
// || | - [A.3] [TRIAD]    [STD]     Signal Triad/DAR : `lex_triad_gate`, 4-Signal Quad & O(1) `DAR_MAP` table.         | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   [STD]     4-Sec Unit Suite : 4 inline `#[cfg(test)]` tests exercising `E-CORE-0701..0704`.   | || [A.0] ITEM_4    ||
// || | - [A.5] [PROOF]    [STD]     Proof Sheet      : `lex_static_proof` & 1x `lex_proof_sheet` -> 16B POD (`0x04`).  | || [A.0] ITEM_5    ||
// || | - [A.6] [WHY]      [STD]     Audit Contract   : Tri-Audience WHY + `@audit_contract` handoff to Block 5.        | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Static Calipers & Downward Seal Locks | Z=0 COMPILE_TIME ]------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks Rev 5, baton `0x04`, Rung-1/2A seals, fence/depth ceilings & 20B/16B POD sizes at compile.    | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero-cost static calipers catch ABI or constant drift before any lexer runs at runtime.             | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Seven compile-time `const _: () = assert!(...)` expressions spanning Rung 1 -> 2A -> 2C.            | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Compile-Time Revision, Downward Baton & ABI Assertions ([MIN/REQ]) ]------------------------------- | || [A.1.1] CALIPER ||
// || | - - [ Group A.1.1.a: Seven Static Calipers for Rung 2C Lexers ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(LEX_REV == 5);                                                                                 // | || [A.1] CHK_REV   ||
const _: () = assert!(LEX_BATON_BIT == 0x04);                                                                        // | || [A.1] CHK_BTN   ||
const _: () = assert!(ERROR_SEALED == 1 && ASCII_SEALED == 1 && ascii_static_proof());                               // | || [A.1] CHK_SLD   ||
const _: () = assert!(MD_FENCE_MIN_LEN == 3 && LEX_MAX_BLOCK_DEPTH == 64 && MAX_LINE_COLS == 100);                   // | || [A.1] CHK_LIM   ||
const _: () = assert!(                                                                                               // | || [A.1] CHK_D12A  ||
    DIAG_LEX_UNCLOSED_BLOCK.subcode == 701 && DIAG_LEX_DEPTH_OVERFLOW.subcode == 702                                 // | || [A.1] CHK_D12B  ||
);                                                                                                                   // | || [A.1] CHK_D12E  ||
const _: () = assert!(                                                                                               // | || [A.1] CHK_D34A  ||
    DIAG_LEX_MALFORMED_FENCE.subcode == 703 && DIAG_LEX_SELF_AUDIT.subcode == 704                                    // | || [A.1] CHK_D34B  ||
);                                                                                                                   // | || [A.1] CHK_D34E  ||
const _: () = assert!(                                                                                               // | || [A.1] CHK_SZ0   ||
    core::mem::size_of::<LexFlightCard>() == 20 && core::mem::size_of::<LexProofSheet>() == 16                       // | || [A.1] CHK_SZ1   ||
);                                                                                                                 // ==| || [A.1] CHK_SZE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Non-Destructive Lexical Self-Audit | Z=0 RUNTIME_AUDIT ]------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Probes `#`, C/C++, nested Rust, doc-window, fence, C/Rust/Go token & state classifiers safely.      | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees every shared lexer obeys string boundaries before releasing earned Rung-2C baton `0x04`. | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive `lex_self_audit` returning `Err("... (E-CORE-0704)")` on any regression.            | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive Rung-2C Lexical Self-Audit ([MIN/REQ]) ]------------------------------------------- | || [A.2.1] SELF_FN ||
// || | - - [ Group A.2.1.a: Quote-Safe Stripper, Fence & Scanner Verification ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * Runs a non-destructive self-audit verifying all `common::lex` strippers, windows, and scanners.
 *
 * # Arguments
 * - None; exercises `#`, C/C++, nested Rust, doc-window, fence, C/Rust/Go token, and state checks
 *   purely in memory.
 *
 * # Returns
 * - `Ok(())` when all lexical strippers and scanners preserve string boundaries cleanly.
 *
 * # Errors
 * - Returns `Err(&'static str)` tagged `E-CORE-0704` if any lexical invariant drifts.
 *
 * # Panics & Invariants
 * - Never panics; non-destructive, zero filesystem I/O.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0704 | Tryte5 243/0xF3 Halt | NULL:HALT]`: lexical helper self-audit trip.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn lex_self_audit() -> Result<(), &'static str> {                                                                // | || [A.2] FN_SA     ||
    let mut c_blk = false;                                                                                           // | || [A.2] SA_CB     ||
    let mut r_dep = 0usize;                                                                                          // | || [A.2] SA_RD     ||
    let mut g_blk = false;                                                                                           // | || [A.2] SA_GB     ||
    let go_res = scan_go_import_line("import \"github.com/pkg/errors\"", &mut g_blk);                                // | || [A.2] SA_GO     ||
    if strip_unquoted_hash("k = \"a#b\" # tail").trim() != "k = \"a#b\""                                             // | || [A.2] SA_C1     ||
        || strip_c_comments_on_line("int x = 1; /* hi */ // tail", &mut c_blk).trim()                                // | || [A.2] SA_C2A    ||
            != "int x = 1;"                                                                                          // | || [A.2] SA_C2B    ||
        || strip_rust_comments_on_line("let x = 1; /* a /* b */ c */", &mut r_dep).trim()                            // | || [A.2] SA_C3     ||
            != "let x = 1;"                                                                                          // | || [A.2] SA_C4     ||
        || c_blk                                                                                                     // | || [A.2] SA_C5     ||
        || r_dep != 0                                                                                                // | || [A.2] SA_C6     ||
        || !is_multiline_doc_window_open("/**")                                                                      // | || [A.2] SA_C7     ||
        || is_multiline_doc_window_open("/** one-liner */")                                                          // | || [A.2] SA_C8     ||
        || md_fence_marker("```rust") != Some((b'`', 3))                                                             // | || [A.2] SA_C9     ||
        || !has_c_call_token("malloc(16)", "malloc")                                                                 // | || [A.2] SA_C10    ||
        || !has_rust_heap_alloc("Vec::new()")                                                                        // | || [A.2] SA_C11    ||
        || go_res != (false, true)                                                                                   // | || [A.2] SA_C12    ||
    {                                                                                                                // | || [A.2] SA_CB1    ||
        return Err("common::lex self-audit failed: lexical helper drifted (E-CORE-0704)");                           // | || [A.2] SA_E1     ||
    }                                                                                                                // | || [A.2] SA_CE1    ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Assertions, Signal Triad & DAR Map | AUDIT --> CLOSING ]----------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `lex_triad_gate` over live lexical state and pins 4-Signal Quad + O(1) `DAR_MAP`.              | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) on preflight or depth overflow before Block 5 issues a Flight Card.           | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `lex_self_audit()` then routes `(in_c_block, rust_depth, doc_window)` to `LexStatus`.         | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Rung-2C Signal Triad Gate & DAR Coordinates ([STD]) ]---------------------------------------------- | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: Lexical Triad Interlock & O(1) DAR Fault Map ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
/**
 * Runs the `common::lex` Signal Triad gate over active lexical state, returning [`LexStatus`].
 *
 * # Arguments
 * - `in_c_block`: `true` if a C/C++ block comment remains unclosed.
 * - `rust_depth`: Active Rust nested block-comment depth (`0` when closed).
 * - `doc_window`: `true` if inside an Option A multi-line doc window.
 *
 * # Returns
 * - [`LexStatus::Halt`] on self-audit failure or `rust_depth > 64`, else the live
 *   [`eval_lex_state_status`] verdict.
 *
 * # Panics & Invariants
 * - Never panics; fails closed (`Halt`) when [`lex_self_audit`] fails before reading inputs.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0701 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: unclosed C/Rust block comment.
 * - `[E-CORE-0702 | Tryte5 249/0xF9 TrapBounds | NULL:HALT]`: nested Rust depth `> 64`.
 * - `[E-CORE-0704 | Tryte5 243/0xF3 Halt | NULL:HALT]`: preflight self-audit failure.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn lex_triad_gate(in_c_block: bool, rust_depth: usize, doc_window: bool) -> LexStatus {                          // | || [A.3] FN_TG     ||
    if lex_self_audit().is_err() {                                                                                   // | || [A.3] TG_CHK    ||
        return LexStatus::Halt;                                                                                      // | || [A.3] TG_HALT   ||
    }                                                                                                                // | || [A.3] TG_CE     ||
    eval_lex_state_status(in_c_block, rust_depth, doc_window).0                                                    // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Rung-2C Lexical Signal Semantics                    | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_pins_20B@R20 | A.2=lex_self_audit@R10 | A.3=triad_gate@R15 | A.4=lex_unit_suite@R5           | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Four-Section Inline Lexer Unit Suite | Z=0 UNIT_TESTS ]---------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Runs 4 inline `#[cfg(test)]` tests covering comment strippers, scanners, faults & 16B Proof Sheet.  | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms string-literal preservation and exact `E-CORE-0701..0704` routing under `cargo test`.      | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Strictly `#[cfg(test)]` inside Block 4; zero test leakage into production builds.                   | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Lexer Unit Tests ([STD]) ]------------------------------------------------------------ | || [A.4.1] UNIT_MOD||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] CLIPPY    ||
mod tests {                                                                                                          // | || [A.4] MOD_OPEN  ||
    use super::*;                                                                                                    // | || [A.4] USE_SUPER ||
    /**
     * Sec 1 (Always Pass): verifies quote-safe `#` stripping, doc-window/fence recognition,
     * C.1 Flight Card clearance, and C.4 hash commit (`B.1`/`B.2`/`C.1`/`C.4`).
     *
     * # Arguments
     * - None (`#[test]` harness entry point).
     *
     * # Returns
     * - `()` on assertion success.
     *
     * # Panics & Invariants
     * - Panics via `assert*!` if nominal stripping or commit fails on balanced state.
     *
     * # Diagnostic & DAR Codes
     * - `[E-CORE-0701..0704 | Tryte5 243..249]`: verifies clean `+1:PROCEED` (`0` faults).
     */                                                                                                              // | || [A.4] T1_DOC    ||
    #[test]                                                                                                          // | || [A.4] T1_ATTR   ||
    fn test_lex_sec1_always_pass_strippers_and_commit() {                                                            // | || [A.4] SEC1_PASS ||
        let card = lex_flight_card(false, 0, false);                                                                 // | || [A.4] T1_CARD   ||
        assert_eq!(strip_unquoted_hash("val = 'x#y' # cmt").trim(), "val = 'x#y'");                                  // | || [A.4] T1_HSH    ||
        assert!(is_multiline_doc_window_open("/*!"));                                                                // | || [A.4] T1_MDW    ||
        assert_eq!(md_fence_marker("~~~~"), Some((b'~', 4)));                                                        // | || [A.4] T1_FNC    ||
        assert_eq!(project_lex_rail_label(&card), "CLEAR:PROCEED");                                                  // | || [A.4] T1_RAIL   ||
        assert!(can_commit_lex_card(&card));                                                                         // | || [A.4] T1_CAN    ||
        assert_eq!(commit_stripped_hash(&card, "k = 1 # ok"), Ok("k = 1 "));                                         // | || [A.4] T1_CMT    ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Sec 2 (Never Fail): proves unclosed C block comments trigger `E-CORE-0701` rollback and
     * nested Rust depth `> 64` triggers `E-CORE-0702` halt with zero baton (`B.2`/`C.1`/`C.4`).
     *
     * # Arguments
     * - None (`#[test]` harness entry point).
     *
     * # Returns
     * - `()` on assertion success.
     *
     * # Panics & Invariants
     * - Panics via `assert*!` if fault cards project wrong DAR tags or release non-zero baton.
     *
     * # Diagnostic & DAR Codes
     * - `[E-CORE-0701 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: unclosed block comment.
     * - `[E-CORE-0702 | Tryte5 249/0xF9 TrapBounds | NULL:HALT]`: depth overflow `> 64`.
     */                                                                                                              // | || [A.4] T2_DOC    ||
    #[test]                                                                                                          // | || [A.4] T2_ATTR   ||
    fn test_lex_sec2_never_fail_unclosed_and_depth_overflow() {                                                      // | || [A.4] SEC2_FAIL ||
        let unc = lex_flight_card(true, 0, false);                                                                   // | || [A.4] T2_UNC    ||
        let ovf = lex_flight_card(false, LEX_MAX_BLOCK_DEPTH + 1, false);                                            // | || [A.4] T2_OVF    ||
        assert_eq!(project_lex_rail_label(&unc), "THROW:ROLLBACK");                                                  // | || [A.4] T2_UR     ||
        assert_eq!(project_lex_diag_tag(&unc), "E-CORE-0701");                                                       // | || [A.4] T2_UT     ||
        assert_eq!(commit_stripped_hash(&unc, "a = 1"), Err("E-CORE-0701"));                                         // | || [A.4] T2_UC     ||
        assert_eq!(project_lex_rail_label(&ovf), "TRIP:HALT");                                                       // | || [A.4] T2_OR     ||
        assert_eq!(project_lex_diag_tag(&ovf), "E-CORE-0702");                                                       // | || [A.4] T2_OT     ||
        assert_eq!(ovf.baton_mask, 0);                                                                               // | || [A.4] T2_OB     ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Sec 3 (Invariants): proves C, Rust `std`/heap, and Go import scanners ignore quoted
     * string payloads while detecting genuine unquoted tokens (`B.3`).
     *
     * # Arguments
     * - None (`#[test]` harness entry point).
     *
     * # Returns
     * - `()` on assertion success.
     *
     * # Panics & Invariants
     * - Panics via `assert*!` if string literals cause false positives or real tokens are missed.
     *
     * # Diagnostic & DAR Codes
     * - `[E-CORE-0704 | Tryte5 243/0xF3 Halt | NULL:HALT]`: quote-boundary lexer invariants.
     */                                                                                                              // | || [A.4] T3_DOC    ||
    #[test]                                                                                                          // | || [A.4] T3_ATTR   ||
    fn test_lex_sec3_invariants_c_rust_go_quote_boundaries() {                                                       // | || [A.4] SEC3_INV  ||
        let mut go_blk = false;                                                                                      // | || [A.4] T3_GB     ||
        assert!(!has_standalone_c_ident("\"float\" int x;", "float"));                                               // | || [A.4] T3_CID    ||
        assert!(!has_rust_std_import("let s = \"use std::fs;\";"));                                                  // | || [A.4] T3_RSTD   ||
        assert!(has_rust_std_import("use std::path::Path;"));                                                        // | || [A.4] T3_RSTD2  ||
        assert!(!has_rust_heap_alloc("let s = \"Vec::new()\";"));                                                    // | || [A.4] T3_RHP    ||
        assert_eq!(scan_go_import_line("import \"C\"", &mut go_blk), (true, false));                                 // | || [A.4] T3_GOC    ||
        assert_eq!(scan_go_import_line("import \"fmt\"", &mut go_blk), (false, false));                              // | || [A.4] T3_GOF    ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Sec 4 (Emergence): verifies `is_lex_ready`, `lex_status`, `LEX_MODULE_ID`, and 16-byte
     * `lex_proof_sheet` baton issuance across Proceed, Await, and Rollback (`A.5`/`C.1`/`C.3`).
     *
     * # Arguments
     * - None (`#[test]` harness entry point).
     *
     * # Returns
     * - `()` on assertion success.
     *
     * # Panics & Invariants
     * - Panics via `assert*!` if Proof Sheet fails to emit `0x04` on clean/await states or fails
     *   to withhold `earned_baton` (`escalation_code = 701`) on unclosed block state.
     *
     * # Diagnostic & DAR Codes
     * - `[E-CORE-0701 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: `ps_bad.escalation_code`.
     */                                                                                                              // | || [A.4] T4_DOC    ||
    #[test]                                                                                                          // | || [A.4] T4_ATTR   ||
    fn test_lex_sec4_emergence_proof_sheet_and_readiness() {                                                         // | || [A.4] SEC4_EMER ||
        let ps_ok = lex_proof_sheet(false, 0, false);                                                                // | || [A.4] T4_OK     ||
        let ps_aw = lex_proof_sheet(false, 0, true);                                                                 // | || [A.4] T4_AW     ||
        let ps_bad = lex_proof_sheet(true, 0, false);                                                                // | || [A.4] T4_BAD    ||
        assert!(is_lex_ready());                                                                                     // | || [A.4] T4_RDY    ||
        assert_eq!(lex_status(), "READY");                                                                           // | || [A.4] T4_STS    ||
        assert_eq!(ps_ok.earned_baton >> 16, LEX_BATON_BIT);                                                         // | || [A.4] T4_B1     ||
        assert_eq!(ps_aw.t4_verdict, 0);                                                                             // | || [A.4] T4_AW0    ||
        assert_ne!(ps_aw.earned_baton, 0);                                                                           // | || [A.4] T4_AWB    ||
        assert_eq!(ps_bad.earned_baton, 0);                                                                          // | || [A.4] T4_BB     ||
        assert_eq!(ps_bad.escalation_code, 701);                                                                     // | || [A.4] T4_BE     ||
        assert_eq!(LEX_MODULE_ID, "omnicode.track7.validator.omnicheck.common.lex");                                 // | || [A.4] T4_ID     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesizer (1x Eval & Baton Relay) | Z=0 PROOF SYNTHESIS ]-------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `LexProofSheet` evaluating Sec 1..4 once (`1x`) and releasing `earned_baton`.       | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Interlocks downward on Rung 1 (`ERROR_SEALED`) and Rung 2A (`ASCII_SEALED`) for `common/mod.rs`.    | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - `lex_static_proof` certifies Sec 1 at compile time; `lex_proof_sheet` drives `C.1` in `1x`.         | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: Section Verdicts, `lex_static_proof` & `lex_proof_sheet` ] - - - - - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Compile-time `const` proof certifying Rung-1/2A seals, Rev 5, limits, and 20B/16B POD sizes.
 *
 * # Arguments
 * - None; pure compile-time check evaluated over `O.3`, `O.4`, and downward `ERROR_SEALED` /
 *   `ASCII_SEALED` constants.
 *
 * # Returns
 * - `true` iff all Rung-2C static calipers and downward Rung-1/2A seals hold.
 *
 * # Panics & Invariants
 * - Never panics; pure `const fn`, `O(1)`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0704 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `false` trips `sec1_verify = -2`.
 */                                                                                                                  // | || [A.5] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.5] MU_SP     ||
pub const fn lex_static_proof() -> bool {                                                                            // | || [A.5] FN_SP     ||
    ERROR_SEALED == 1                                                                                                // | || [A.5] SP_1      ||
        && ASCII_SEALED == 1                                                                                         // | || [A.5] SP_2      ||
        && ascii_static_proof()                                                                                      // | || [A.5] SP_3      ||
        && LEX_REV == 5                                                                                              // | || [A.5] SP_4      ||
        && LEX_BATON_BIT == 0x04                                                                                     // | || [A.5] SP_5      ||
        && MD_FENCE_MIN_LEN == 3                                                                                     // | || [A.5] SP_6      ||
        && LEX_MAX_BLOCK_DEPTH == 64                                                                                 // | || [A.5] SP_7      ||
        && core::mem::size_of::<LexFlightCard>() == 20                                                               // | || [A.5] SP_8      ||
        && core::mem::size_of::<LexProofSheet>() == 16                                                             // ==| || [A.5] SP_9      ||
}                                                                                                                    // | || [A.5] FN_SPE    ||
/**
 * Evaluates Block 4 criteria once (`1x`) and synthesizes a 16-byte [`LexProofSheet`].
 *
 * Combines compile-time [`lex_static_proof`] (Sec 1), [`lex_self_audit`] (Sec 2),
 * [`eval_lex_state_status`] (Sec 3), and emergent readiness (Sec 4) in one pass.
 *
 * # Arguments
 * - `in_c_block`: `true` if a C/C++ block comment remains unclosed.
 * - `rust_depth`: Active Rust nested block-comment depth (`0` when closed).
 * - `doc_window`: `true` if inside an Option A multi-line doc window.
 *
 * # Returns
 * - Fixed 16-byte [`LexProofSheet`] releasing `LEX_BATON_BIT` (`0x04`) in the upper 16 bits of
 *   `earned_baton` strictly when `validity > 0 && t4_verdict >= 0`.
 *
 * # Panics & Invariants
 * - Never panics; monotone meet `t4_verdict = min(sec1..4)`, fails closed on Sec 1/2 drift.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0701 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: `escalation_code = 701`.
 * - `[E-CORE-0702 | Tryte5 249/0xF9 TrapBounds | NULL:HALT]`: `escalation_code = 702`.
 * - `[E-CORE-0704 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `escalation_code = 704` on audit trip.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn lex_proof_sheet(in_c_block: bool, rust_depth: usize, doc_window: bool) -> LexProofSheet {                     // | || [A.5] FN_PS     ||
    let sec1: i8 = if lex_static_proof() { 1 } else { -2 };                                                          // | || [A.5] PS_S1     ||
    let sec2: i8 = if sec1 > 0 && lex_self_audit().is_ok() { 1 } else { -2 };                                        // | || [A.5] PS_S2     ||
    let (ev_st, _, ev_code) = if sec2 > 0 {                                                                          // | || [A.5] PS_S3A    ||
        eval_lex_state_status(in_c_block, rust_depth, doc_window)                                                    // | || [A.5] PS_S3B    ||
    } else {                                                                                                         // | || [A.5] PS_S3C    ||
        (LexStatus::Halt, 0, 704)                                                                                    // | || [A.5] PS_S3D    ||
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
        704                                                                                                          // | || [A.5] PS_E3     ||
    } else {                                                                                                         // | || [A.5] PS_E4     ||
        ev_code                                                                                                      // | || [A.5] PS_E5     ||
    };                                                                                                               // | || [A.5] PS_EE     ||
    let earned_baton: u32 = if validity > 0 && t4 >= 0 {                                                             // | || [A.5] PS_B0     ||
        (LEX_BATON_BIT << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                                        // ==| || [A.5] PS_B1     ||
    } else {                                                                                                         // | || [A.5] PS_B2     ||
        0                                                                                                            // | || [A.5] PS_B3     ||
    };                                                                                                               // | || [A.5] PS_BE     ||
    LexProofSheet {                                                                                                  // | || [A.5] PS_LIT    ||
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
// ||   : For Everyday Builders: Confirms comment, fence, and import scanners protect strings before any file scan.     : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs 7 const calipers, non-destructive `lex_self_audit`, Signal Triad, DAR_MAP, : || [A.6] INTERMED  ||
// ||   :   4-section tests & 1x `lex_proof_sheet` driving Block 5 Flight Cards and `commit_stripped_hash`.             : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-2C DAR airlock interlocking downward on Rung 1 and 2A     : || [A.6] ENGINE    ||
// ||   :   and releasing earned baton `0x04` upward to `vault.rs` and `common/mod.rs` with zero upward imports.        : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & Readiness : `lex_flight_card`, `execute_lex_state`, `is_lex_ready`.          | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors   : Live Double-Rail / Tryte5 / DiagTag projectors + 4 T4 exits.     | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Module Seal      : `LEX_MODULE_ID`, `LEX_SEALED` baton & Block 4 A.5 proof ref.     | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate      : `can_commit_lex_card`, `commit_stripped_hash` & contract.        | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rdKey: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.      | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Flight Card, Execution & Readiness Probes | Z=0 EXEC ]-------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `lex_proof_sheet` once (`1x`), populates 20B `LexFlightCard` & readiness probes.       | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Sandwich Effect guarantees callers never accept unbalanced lexical state before Block 4 clears it.  | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `lex_flight_card`, `execute_lex_state`, `is_lex_ready` & `lex_status` gate Rung-2C outputs.         | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Flight Card & Audit-Gated Lexical Execution Port ([MIN/REQ]) ]-------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Execution & Readiness Handshake ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Populates a 20-byte stack [`LexFlightCard`] from Block 4 `A.5` [`lex_proof_sheet`] (`1x`).
 *
 * # Arguments
 * - `in_c_block` - Whether a C-style block comment remains unclosed at EOF.
 * - `rust_depth` - Current nested Rust block-comment depth (`<= MAX_BLOCK_COMMENT_DEPTH`).
 * - `doc_window` - Whether a multi-line doc-comment window is currently open.
 *
 * # Returns
 * A stack-allocated [`LexFlightCard`] carrying earned baton bit `0x04`, clamped depth, state
 * bitflags, Tryte5 trunk byte, and Double-Rail Macro/Micro posture.
 *
 * # Panics & Invariants
 * Never panics. Runs [`lex_proof_sheet`] once (`1x`) and zeroes `baton_mask` on failure.
 *
 * # Diagnostic & DAR Codes
 * - `[T-CORE-0700 | Tryte5 246 Proceed]` - Balanced state (`baton_mask = 0x04`).
 * - `[I-CORE-0700 | Tryte5 245 Await]` - Open doc window resting calmly (`baton_mask = 0x04`).
 * - `[E-CORE-0701 | Tryte5 249 TrapBounds]` - Unclosed comment (`dar_code = 701`).
 * - `[E-CORE-0702 | Tryte5 249 TrapBounds]` - Depth `> 64` (`dar_code = 702`).
 * - `[E-CORE-0704 | Tryte5 243 Halt]` - Self-audit or seal trip (`dar_code = 704`).
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn lex_flight_card(in_c_block: bool, rust_depth: usize, doc_window: bool) -> LexFlightCard {                     // | || [C.1] FN_FC     ||
    let ps = lex_proof_sheet(in_c_block, rust_depth, doc_window);                                                    // | || [C.1] FC_PS     ||
    let ready = ps.earned_baton != 0;                                                                                // | || [C.1] FC_RDY    ||
    let (_, state_flags, _) = eval_lex_state_status(in_c_block, rust_depth, doc_window);                             // | || [C.1] FC_FLG    ||
    let trunk = match ps.escalation_code {                                                                           // | || [C.1] FC_T0     ||
        701 | 702 => Tryte5Trunk::TrapBounds.as_u8(),                                                                // | || [C.1] FC_T1     ||
        703 => Tryte5Trunk::TrapBus.as_u8(),                                                                         // | || [C.1] FC_T2     ||
        704 => Tryte5Trunk::Halt.as_u8(),                                                                            // | || [C.1] FC_T3     ||
        _ if ps.t4_verdict == 0 => Tryte5Trunk::Await.as_u8(),                                                       // | || [C.1] FC_T4     ||
        _ => Tryte5Trunk::Proceed.as_u8(),                                                                           // | || [C.1] FC_T5     ||
    };                                                                                                               // | || [C.1] FC_TE     ||
    let depth_u32 = u32::try_from(rust_depth).unwrap_or(u32::MAX);                                                   // | || [C.1] FC_DEP    ||
    LexFlightCard {                                                                                                  // | || [C.1] FC_LIT    ||
        rev: LEX_REV,                                                                                                // | || [C.1] FC_REV    ||
        baton_mask: if ready { LEX_BATON_BIT } else { 0x00 },                                                        // | || [C.1] FC_BTN    ||
        block_depth: depth_u32,                                                                                      // | || [C.1] FC_D      ||
        dar_code: ps.escalation_code,                                                                                // | || [C.1] FC_DAR    ||
        state_flags,                                                                                                 // | || [C.1] FC_SF     ||
        tryte5_trunk: trunk,                                                                                         // | || [C.1] FC_TRK    ||
        macro_cpi: ps.sec2_validate,                                                                                 // | || [C.1] FC_MC     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_MS     ||
        has_input: u8::from(state_flags != 0),                                                                       // | || [C.1] FC_HI     ||
        reserved: 0,                                                                                                 // | || [C.1] FC_PAD    ||
    }                                                                                                                // | || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Runs Block 4 [`lex_triad_gate`] on lexical state and returns `Ok(())` or its [`LexStatus`].
 *
 * # Arguments
 * - `in_c_block` - Whether a C-style block comment remains open.
 * - `rust_depth` - Current nested Rust block-comment depth.
 * - `doc_window` - Whether a multi-line doc-comment window is currently open.
 *
 * # Returns
 * `Ok(())` when the Signal Triad evaluates to `Proceed` or `Await`.
 *
 * # Errors
 * Returns `Err(LexStatus::Rollback)` on unclosed comment state, or `Err(LexStatus::Halt)` on
 * nest-depth overflow or preflight self-audit failure.
 *
 * # Panics & Invariants
 * Never panics. Zero allocations; delegates directly to Block 4 `A.3` [`lex_triad_gate`].
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0701 | Tryte5 249 TrapBounds]` - Unclosed comment (`LexStatus::Rollback`).
 * - `[E-CORE-0702 | Tryte5 249 TrapBounds]` - Nest depth overflow (`LexStatus::Halt`).
 * - `[E-CORE-0704 | Tryte5 243 Halt]` - Preflight self-audit trip (`LexStatus::Halt`).
 */                                                                                                                  // | || [C.1] DOC_EX    ||
pub fn execute_lex_state(                                                                                            // | || [C.1] FN_EX     ||
    in_c_block: bool,                                                                                                // | || [C.1] EX_A1     ||
    rust_depth: usize,                                                                                               // | || [C.1] EX_A2     ||
    doc_window: bool,                                                                                                // | || [C.1] EX_A3     ||
) -> Result<(), LexStatus> {                                                                                         // | || [C.1] EX_SIG    ||
    match lex_triad_gate(in_c_block, rust_depth, doc_window) {                                                       // | || [C.1] EX_M      ||
        LexStatus::Proceed | LexStatus::Await => Ok(()),                                                           // ==| || [C.1] EX_OK     ||
        fault => Err(fault),                                                                                         // | || [C.1] EX_ERR    ||
    }                                                                                                                // | || [C.1] EX_ME     ||
}                                                                                                                    // | || [C.1] FN_EXE    ||
/**
 * Returns `true` when `common::lex` earns a non-zero baton via [`lex_proof_sheet`] (`1x`).
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `true` when Block 4 `A.5` emits a non-zero `earned_baton` on balanced idle state.
 *
 * # Panics & Invariants
 * Never panics. Runs one `1x` preflight proof-sheet pass with zero allocations.
 *
 * # Diagnostic & DAR Codes
 * - `[T-CORE-0700 | Tryte5 246 Proceed]` - `true` (Rung-2C leaf ready).
 * - `[E-CORE-0704 | Tryte5 243 Halt]` - `false` (preflight self-audit or seal trip).
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_lex_ready() -> bool {                                                                                      // | || [C.1] FN_RDY    ||
    lex_proof_sheet(false, 0, false).earned_baton != 0                                                               // | || [C.1] RDY_B     ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for lightweight Rung-2C telemetry probes.
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `"READY"` when [`is_lex_ready`] succeeds; otherwise `"UNAVAILABLE"`.
 *
 * # Panics & Invariants
 * Never panics. Always returns a static 7-bit ASCII uppercase telemetry token.
 *
 * # Diagnostic & DAR Codes
 * - `[T-CORE-0700 | Tryte5 246 Proceed]` - `"READY"` telemetry status.
 * - `[E-CORE-0704 | Tryte5 243 Halt]` - `"UNAVAILABLE"` telemetry status.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn lex_status() -> &'static str {                                                                                // | || [C.1] FN_STS    ||
    if is_lex_ready() { "READY" } else { "UNAVAILABLE" }                                                             // | || [C.1] STS_B     ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Live Double-Rail DAR Projectors | Z=0 PROJECT ]--------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `LexFlightCard` onto 4 safe-stop exits, Double-Rail posture, Tryte5 & DAR fault tags.      | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe stopping routes unclosed comments and depth overflows straight to exact Tryte5 DAR codes.      | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Const projectors walk `Closing <-- Audit <-- Body` onto `CLEAR/THROW/TRIP`, `243..255` & tags.      | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Live DAR Projectors ([MIN/REQ]) ]------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits, Reverse-Walk Rails & Projection Functions ] - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Balanced comments/fences -> baton 0x04 & FlightCard clear )                         | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Open multi-line doc window resting calmly at Tryte5 245 Await )                     | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Unclosed block E-CORE-0701 or malformed fence E-CORE-0703 routed to DAR )           | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Depth overflow E-CORE-0702 or self-audit E-CORE-0704 locks closed )                 | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects a [`LexFlightCard`] onto its Double-Rail `Macro CPI- : Micro -SI` posture label.
 *
 * # Arguments
 * - `card` - Reference to the [`LexFlightCard`] emitted by [`lex_flight_card`].
 *
 * # Returns
 * One of `"TRIP:HALT"`, `"THROW:ROLLBACK"`, `"CLEAR:AWAIT"`, or `"CLEAR:PROCEED"`.
 *
 * # Panics & Invariants
 * Never panics. Pure `const fn` prioritizing `macro_cpi <= 0` fail-closed before micro checks.
 *
 * # Diagnostic & DAR Codes
 * - `[T-CORE-0700 | Tryte5 246 Proceed]` - `"CLEAR:PROCEED"` posture.
 * - `[I-CORE-0700 | Tryte5 245 Await]` - `"CLEAR:AWAIT"` posture.
 * - `[E-CORE-0701 | Tryte5 249 TrapBounds]` - `"THROW:ROLLBACK"` posture (also `0703`).
 * - `[E-CORE-0702 | Tryte5 249 TrapBounds]` - `"TRIP:HALT"` posture (also `0704`).
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_lex_rail_label(card: &LexFlightCard) -> &'static str {                                          // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= (LexStatus::Halt as i8) {                                             // | || [C.2] PRL_H     ||
        "TRIP:HALT"                                                                                                  // | || [C.2] PRL_HR    ||
    } else if card.micro_si == (LexStatus::Rollback as i8) {                                                         // | || [C.2] PRL_R     ||
        "THROW:ROLLBACK"                                                                                             // | || [C.2] PRL_RR    ||
    } else if card.micro_si == (LexStatus::Await as i8) {                                                            // | || [C.2] PRL_A     ||
        "CLEAR:AWAIT"                                                                                                // | || [C.2] PRL_AR    ||
    } else {                                                                                                         // | || [C.2] PRL_P     ||
        "CLEAR:PROCEED"                                                                                            // ==| || [C.2] PRL_PR    ||
    }                                                                                                                // | || [C.2] PRL_END   ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Projects a [`LexFlightCard`] onto its guaranteed in-band Tryte5 sentinel byte (`243..=255`).
 *
 * # Arguments
 * - `card` - Reference to the [`LexFlightCard`] to project.
 *
 * # Returns
 * A byte guaranteed to lie in `243..=255` (`Tryte5Trunk::Halt` when `macro_cpi <= 0`,
 * `card.tryte5_trunk` when `>= 243`, or `Tryte5Trunk::NullSentinel` otherwise).
 *
 * # Panics & Invariants
 * Never panics. Pure `const fn` clamping out-of-band values to `255` (`NullSentinel`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0704 | Tryte5 243 Halt]` - Forced when `card.macro_cpi <= 0`.
 * - `[E-CORE-0701 | Tryte5 249 TrapBounds]` - Passed through for unclosed/overflow faults.
 * - `[E-CORE-0703 | Tryte5 248 TrapBus]` - Passed through for malformed fence faults.
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_lex_tryte5(card: &LexFlightCard) -> u8 {                                                        // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= 0 {                                                                                         // | || [C.2] PT5_MC    ||
        Tryte5Trunk::Halt.as_u8()                                                                                    // | || [C.2] PT5_MCR   ||
    } else if card.tryte5_trunk >= 243 {                                                                             // | || [C.2] PT5_OK    ||
        card.tryte5_trunk                                                                                          // ==| || [C.2] PT5_RET   ||
    } else {                                                                                                         // | || [C.2] PT5_BAD   ||
        Tryte5Trunk::NullSentinel.as_u8()                                                                            // | || [C.2] PT5_NULL  ||
    }                                                                                                                // | || [C.2] PT5_END   ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
/**
 * Projects a [`LexFlightCard`] onto its canonical Rung-2C diagnostic tag string.
 *
 * # Arguments
 * - `card` - Reference to the [`LexFlightCard`] to map.
 *
 * # Returns
 * Static tag `"E-CORE-0701"`, `"E-CORE-0702"`, `"E-CORE-0703"`, `"E-CORE-0704"`,
 * `"I-CORE-0700"`, or `"T-CORE-0700"`.
 *
 * # Panics & Invariants
 * Never panics. Pure `const fn`; `macro_cpi <= 0` always resolves to `"E-CORE-0704"`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0701 | Tryte5 249 TrapBounds]` - Unclosed comment tag.
 * - `[E-CORE-0702 | Tryte5 249 TrapBounds]` - Comment nesting depth overflow tag.
 * - `[E-CORE-0703 | Tryte5 248 TrapBus]` - Malformed fence tag.
 * - `[E-CORE-0704 | Tryte5 243 Halt]` - Self-audit or seal trip tag.
 */                                                                                                                  // | || [C.2] DOC_PDT   ||
#[must_use]                                                                                                          // | || [C.2] MU_PDT    ||
pub const fn project_lex_diag_tag(card: &LexFlightCard) -> &'static str {                                            // | || [C.2] FN_PDT    ||
    if card.macro_cpi <= 0 || card.dar_code == 704 {                                                                 // | || [C.2] PDT_704   ||
        "E-CORE-0704"                                                                                                // | || [C.2] PDT_R4    ||
    } else {                                                                                                         // | || [C.2] PDT_M0    ||
        match card.dar_code {                                                                                        // | || [C.2] PDT_M     ||
            701 => "E-CORE-0701",                                                                                    // | || [C.2] PDT_701   ||
            702 => "E-CORE-0702",                                                                                    // | || [C.2] PDT_702   ||
            703 => "E-CORE-0703",                                                                                    // | || [C.2] PDT_703   ||
            _ if card.micro_si == (LexStatus::Await as i8) => "I-CORE-0700",                                         // | || [C.2] PDT_AW    ||
            _ => "T-CORE-0700",                                                                                    // ==| || [C.2] PDT_PR    ||
        }                                                                                                            // | || [C.2] PDT_ME    ||
    }                                                                                                                // | || [C.2] PDT_END   ||
}                                                                                                                    // | || [C.2] FN_PDTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Module Seal & Earned Rung-2C Baton | Z=0 RECORD ]-----------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `LEX_MODULE_ID` matching Block 1 `@id` and `LEX_SEALED` earned Rung-2C baton.             | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives `common/vault.rs` and `common/mod.rs` an O(1) compile-time leaf seal (`LEX_SEALED == 1`).     | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of `C.4` `[COMMIT]`.       | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Identity Constant & Earned Baton ([MIN/REQ]) ]---------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Module ID & Sealed Baton ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Canonical dot-separated module identity constant for `common::lex` matching Block 1 `@id`.
 *
 * # Value & Invariants
 * `"omnicode.track7.validator.omnicheck.common.lex"`. Non-empty 7-bit ASCII string checked at
 * compile time in [`can_commit_lex_card`].
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0704 | Tryte5 243 Halt]` - Empty or mismatched identity fails Rung-2C commit gates.
 */                                                                                                                  // | || [C.3] DOC_ID    ||
pub const LEX_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.common.lex";                                    // | || [C.3] SEAL_ID   ||
/**
 * Earned compile-time joint baton certifying Block 1..5 closure for `common::lex` (`1`).
 *
 * # Value & Invariants
 * `1u32`. Read downward by `common::vault` and `common::mod` in `const` assertions to confirm
 * Rung-2C closure in `O(1)` without re-climbing.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0704 | Tryte5 243 Halt]` - Zero seal halts Rung-2C and dependent leaves.
 */                                                                                                                  // | || [C.3] DOC_SLD   ||
pub const LEX_SEALED: u32 = 1;                                                                                     // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Gate & @closing_contract | Z=0 COMMIT ]-----------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces the Commit Law in live code (`can_commit_lex_card` & `commit_stripped_hash`) + contract.   | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Blocks unbalanced comment states before downstream auditors strip or inspect active tokens.         | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_lex_card` checks 20B POD pins in `const fn`; `commit_stripped_hash` returns slice.      | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic Stripped-Line Gate ([STD]) ]----------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On / Rest Commit Predicate & Hash-Strip Emitter ] - - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may commit lexical outputs.
 *
 * # Arguments
 * - `card` - Reference to the [`LexFlightCard`] evaluated under Commit Law pins.
 *
 * # Returns
 * `true` only when `LEX_SEALED == 1`, [`lex_static_proof`] holds, `rev == LEX_REV`,
 * `baton_mask == LEX_BATON_BIT`, `macro_cpi > 0`, `micro_si >= Await`, `dar_code == 0`, and
 * `reserved == 0`.
 *
 * # Panics & Invariants
 * Never panics. Pure `const fn` rejecting `-1:ROLLBACK` and `NULL:HALT` cards unconditionally.
 *
 * # Diagnostic & DAR Codes
 * - `[T-CORE-0700 | Tryte5 246 Proceed]` - Commit permitted (`true`).
 * - `[E-CORE-0701 | Tryte5 249 TrapBounds]` - Refused when `dar_code != 0` (`false`).
 * - `[E-CORE-0704 | Tryte5 243 Halt]` - Refused when `macro_cpi <= 0` or seal invalid (`false`).
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_lex_card(card: &LexFlightCard) -> bool {                                                     // | || [C.4] FN_CAN    ||
    LEX_SEALED == 1                                                                                                  // | || [C.4] CAN_SLD   ||
        && lex_static_proof()                                                                                        // | || [C.4] CAN_SP    ||
        && !LEX_MODULE_ID.is_empty()                                                                                 // | || [C.4] CAN_ID    ||
        && card.rev == LEX_REV                                                                                       // | || [C.4] CAN_REV   ||
        && card.baton_mask == LEX_BATON_BIT                                                                          // | || [C.4] CAN_BTN   ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_MC    ||
        && card.micro_si >= (LexStatus::Await as i8)                                                                 // | || [C.4] CAN_MS    ||
        && card.dar_code == 0                                                                                        // | || [C.4] CAN_DAR   ||
        && card.reserved == 0                                                                                      // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_lex_card`] before returning `strip_unquoted_hash(line)`.
 *
 * # Type Parameters
 * - `'a` - Borrow lifetime linking the returned comment-stripped slice to `line`.
 *
 * # Arguments
 * - `card` - Precomputed [`LexFlightCard`] proving Rung-2C clearance.
 * - `line` - Source line stripped of any unquoted `#` trailing comment.
 *
 * # Returns
 * `Ok(&'a str)` containing the quote-safe active prefix of `line`.
 *
 * # Errors
 * Returns `Err(project_lex_diag_tag(card))` when [`can_commit_lex_card`] fails.
 *
 * # Panics & Invariants
 * Never panics. Zero allocations; borrows directly from `line` without copying.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0701 | Tryte5 249 TrapBounds]` - Unclosed comment refusal tag.
 * - `[E-CORE-0702 | Tryte5 249 TrapBounds]` - Nest depth overflow refusal tag.
 * - `[E-CORE-0704 | Tryte5 243 Halt]` - Self-audit or unsealed card refusal tag.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub fn commit_stripped_hash<'a>(                                                                                     // | || [C.4] FN_CMT    ||
    card: &LexFlightCard,                                                                                            // | || [C.4] CMT_A1    ||
    line: &'a str,                                                                                                   // | || [C.4] CMT_A2    ||
) -> Result<&'a str, &'static str> {                                                                                 // | || [C.4] CMT_SIG   ||
    if !can_commit_lex_card(card) {                                                                                  // | || [C.4] CMT_C1    ||
        return Err(project_lex_diag_tag(card));                                                                      // | || [C.4] CMT_ERR   ||
    }                                                                                                                // | || [C.4] CMT_CE    ||
    Ok(strip_unquoted_hash(line))                                                                                  // ==| || [C.4] CMT_OK    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL with E-CORE-0701..0704.     | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.lib | archetype=rust_closing_port | role=library_module                    | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=fn_exec | flight_card=true | readiness_probe=true | module_id=true                 | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                | || [C.4] CONTR_5   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Strips comments without touching quoted strings across every OmniCode language tool.   : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Hosts 13 quote-safe lexers, 20B/16B PODs, live `C.2` projectors, and `C.4`       : || [C.5] INTERMED  ||
// ||   :   commit gates cleanly under `class=rust_closing.lib`.                                                        : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-2C (`0x04`) leaf interlocking on `ERROR_SEALED` and       : || [C.5] ENGINE    ||
// ||   :   `ASCII_SEALED`, publishing `LEX_MODULE_ID`, `LEX_SEALED`, and ALGO-02 V2 3rd key with zero upward imports.  : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Balanced comment state commits stripped lines cleanly (`0x04`).            : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Open multi-line doc window rests calmly at Tryte5 245 awaiting `*/`.       : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Unclosed comment `0701` or malformed fence `0703` routes into DAR.         : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Nest depth overflow `0702` or self-audit `0704` locks closed.              : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Acts 9:10 (open:WEB) [C112.18[--+--]]                                                    : || [C.5] 3RD_KEY   ||
// ||   :   "Now there was a certain disciple at Damascus named Ananias. The Lord said to him in a vision,              : || [C.5] 3RD_TXT   ||
// ||   :    \"Ananias!\" He said, \"Behold, it's me, Lord.\""                                                          : || [C.5] 3RD_TXT+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
