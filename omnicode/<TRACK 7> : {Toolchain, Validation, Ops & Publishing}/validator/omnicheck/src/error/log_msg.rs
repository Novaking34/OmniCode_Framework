// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 7 Rung 1C Structured Log Emitter  | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/error/log_msg.rs                                                         | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.error.log_msg                                                | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung 1C - Deterministic Plain-ASCII & RFC 8259 JSON Log Emitter                          | || [M.2] LAYER     ||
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
// || | @role          Render Deterministic Plain-ASCII & RFC 8259 JSON Structured Log Records                          | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-1C Structured Log Leaf)                      | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(L) over rendered message length L with zero external JSON crates                               | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=Uncoded Line | IDEAL=Coded + DAR | MAX=JSON + ASCII Dual                    | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: error/mod.rs | below: codes.rs (0x01), dar_ticket.rs (0x02) | consumers: cli/render      | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Zero external JSON crates; strict RFC 8259 escaping for quotes, slashes & control bytes.      | || [M.6] INVAR 2   ||
// || |                3. Empty target (0301), empty msg (0302) & code/DAR drift (0303) refused before C.4 commit.      | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Proverbs 12:22                                                                                 : || [Z:-1] KJV (0)  ||
// ||   :   "Lying lips are abomination to the LORD: but they that deal truly are his delight."                         : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web John 1:8                                                                                       : || [Z:-1] WEB (+1) ||
// ||   :   "He was not the light, but was sent that he might testify about the light."                                 : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C68.217[++--0]] (Proverbs 12:22) | [C107.59[-+-0+]] (John 1:8) dual-witness coordinates       : || [Z:-1] ANCHOR   ||
// ||   : @principle     Truthful structured logs bear accurate witness to diagnostics without distortion               : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:2fb5142b40525bd0cd72657f:e855347693529cad85fff8fc54976bb999645268dd0b4c4e      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Prints clear single-line diagnostic logs (`[ERR E-META-0101] file:42 [B1:M.7]: ...`) : || [M.8] HUMAN     ||
// ||   :     and clean JSON records so humans and editors can read every fault calmly at a single glance.              : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Provides `StructuredLogRecord`, zero-dep `escape_json_ascii`, `format_ascii`,  : || [M.8] INTERMED  ||
// ||   :     `format_json`, live C.2 projectors, and C.4 commit gates rejecting malformed logs before output.          : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Zero-dep Rung-1C (`0x04`) telemetry emitter chaining `CODES_SEALED`   : || [M.8] ENGINE    ||
// ||   :     and `DAR_TICKET_SEALED` in O(1) with a 20B `#[repr(C)]` `LogMsgFlightCard` ready for Track 1 logging.     : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, bounded Rust ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.      : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Log Schema, Status & Flight POD   | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Mod Doc | O.2 Firewall | O.3 Pins | O.4 Types & PODs | O.5 Model | O.6 Gate     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Structured Log Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]------------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Zero-dep Rung-1C structured log record & telemetry ontology (`O.1..O.6`).         | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc       : Multi-line `/*! ... */` docs with log codes (`E-CORE-0301..0304`).  | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Downward Firewall    : Strictly Rung-1A `super::codes` + Rung-1B `super::dar_ticket`.      | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Immutable Log Pins   : Rev 5, RFC 8259 control ceiling (`0x20`) & `0x04` baton bit.        | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Types, PODs & Presets: `StructuredLogRecord`, `LogMsgStatus`, 20B Card & presets.          | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module-Level Multi-Line Rustdoc Header | Z=0 THRESHOLD ]-----------------------------------------------+ || [O.1] MOD_DOC   ||
// || | DOC: WHAT - Documents Rung-1C structured ASCII/JSON log emission and module diagnostic codes (`0301..0304`).    | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps rustdoc crystal clear on RFC 8259 escaping, record structure & commit-gate fault codes.       | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Uses Option A multi-line `/*! ... */` docstring window (`<= 100` cols, zero rail pollution).        | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Module Documentation ([MIN/REQ]) ]----------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Tri-Audience Rustdoc Header & Log Diagnostic Codes ] - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/*!
 * Deterministic plain-ASCII and RFC 8259 JSON structured log emitters for `omnicheck` and DAR.
 *
 * # Rung-1C Diagnostic & DAR Codes
 * - `E-CORE-0301` (`Tryte5 248 / 0xF8 TrapBus`, `-1:ROLLBACK`): empty or whitespace-only target.
 * - `E-CORE-0302` (`Tryte5 249 / 0xF9 TrapBounds`, `-1:ROLLBACK`): empty or whitespace-only msg.
 * - `E-CORE-0303` (`Tryte5 251 / 0xFB TrapParityCrc`, `-1:ROLLBACK`): code/level or DAR mismatch.
 * - `E-CORE-0304` (`Tryte5 243 / 0xF3 Halt`, `NULL:HALT`): `log_msg_self_audit()` tripped.
 *
 * # For Everyday Builders & Non-Programmers
 * Formats uniform diagnostic lines (`[ERR E-META-0101] file:42 [B1:M.7]: ...`) alongside clean
 * machine-readable JSON objects without pulling in any third-party serialization library.
 *
 * # For Systems Programmers & Crate Architects
 * Chains Rung-1A `CODES_SEALED` (`0x01`) and Rung-1B `DAR_TICKET_SEALED` (`0x02`) in O(1) while
 * exporting a 20-byte `#[repr(C)]` `LogMsgFlightCard`, live `C.2` projectors, and `C.4` gates.
 */                                                                                                                  // | || [O.1] DOC_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Downward-DAG Import Firewall | Z=0 FIREWALL ]----------------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Imports strictly downward from sealed Rung-1A `super::codes` and Rung-1B `super::dar_ticket`.       | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Preserves strict acyclic ordering inside `src/error/` (`codes -> dar_ticket -> log_msg -> mod`).    | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports only; zero upward `crate::core`, `cli`, or external crate dependencies.      | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Sealed Rung-1A & Rung-1B Imports ([MIN/REQ]) ]----------------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Sibling Code & DAR Ticket Seams ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
use super::codes::{                                                                                                  // | || [O.2] USE_C1    ||
    CODES_BATON_BIT, CODES_SEALED, DiagLevel, OmniDiagCode, Tryte5Trunk, codes_proof_sheet,                          // | || [O.2] USE_C2    ||
    codes_static_proof, is_valid_tryte5_trunk,                                                                       // | || [O.2] USE_C3    ||
};                                                                                                                   // | || [O.2] USE_CE    ||
#[cfg(test)]                                                                                                         // | || [O.2] USE_CT1   ||
use super::codes::DiagDomain;                                                                                        // | || [O.2] USE_CT2   ||
use super::dar_ticket::{                                                                                             // | || [O.2] USE_D1    ||
    DAR_TICKET_BATON_BIT, DAR_TICKET_SEALED, DarRepairTicket, DarTicketStatus,                                       // | || [O.2] USE_D2    ||
    dar_ticket_proof_sheet, eval_dar_ticket_status,                                                                  // | || [O.2] USE_D3    ||
};                                                                                                                   // | || [O.2] USE_DE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Log Revision, Control Boundary & Baton Pins | Z=0 PINS ]-------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks `LOG_MSG_REV = 5`, RFC 8259 control ceiling (`0x20`) & Rung-1C baton bit (`0x04`).            | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates magic literals in JSON escaping and guarantees disjoint leaf batons (`0x01|0x02|0x04`).  | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Verified statically in Block 4 `A.1` const assertions ahead of `log_msg_self_audit`.                | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Log Schema Revision & Disjoint Baton Constants ([MIN/REQ]) ]--------------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Rev 5, RFC 8259 Control Ceiling & Rung-1C Baton ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * Structured log messaging schema revision pin (`Rev 5`).
 *
 * # Value & Invariants
 * - Fixed at `5` (`u32`), checked compile-time in Block 4 `A.1` and stamped onto every
 *   [`LogMsgFlightCard::rev`] ahead of Block 5 `C.4` [`can_commit_log_card`].
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0304 | Tryte5 243/0xF3 Halt | NULL:HALT]`: stamped rev mismatch or self-audit trip.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const LOG_MSG_REV: u32 = 5;                                                                                    // ==| || [PIN] REV=5     ||
/**
 * Earned Rung-1C leaf baton bit for `error::log_msg` (`0x04`, disjoint from `0x01` and `0x02`).
 *
 * # Value & Invariants
 * - Fixed at `0x04` (`u32`), bitwise-disjoint from [`CODES_BATON_BIT`] and
 *   [`DAR_TICKET_BATON_BIT`]; stamped onto [`LogMsgProofSheet`] strictly when `t4_verdict >= 0`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0304 | Tryte5 243/0xF3 Halt | NULL:HALT]`: baton overlap or self-audit failure.
 */                                                                                                                  // | || [O.3] DOC_BTN   ||
pub const LOG_MSG_BATON_BIT: u32 = 0x04;                                                                           // ==| || [PIN] BATON=04  ||
/**
 * Exclusive upper bound of ASCII control characters escaped as `\u00XX` per RFC 8259 (`0x20`).
 *
 * # Value & Invariants
 * - Fixed at `0x20` (`u32`, ASCII space); every code point `< 0x20` is emitted as an RFC 8259
 *   control escape (`\n`, `\r`, `\t`, or `\u00XX`) by `escape_json_ascii`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0304 | Tryte5 243/0xF3 Halt | NULL:HALT]`: JSON control-escape self-audit drift.
 */                                                                                                                  // | || [O.3] DOC_CTL   ||
pub const JSON_CTRL_CEILING: u32 = 0x20;                                                                           // ==| || [PIN] CTL=0x20  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Structured Log Record, Quad-State Status, 20B POD & Diagnostic Presets | Z=0 ONTOLOGY ]----------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `StructuredLogRecord`, `LogMsgStatus`, 20B `LogMsgFlightCard` & `DIAG_LOG_*` presets.       | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Unites human-readable diagnostics, machine JSON, and stack-only DAR Flight Cards under one schema.  | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Keeps exact 6 public fields on `StructuredLogRecord` for `cli/render.rs` and pins 20B POD layout.   | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: StructuredLogRecord & Quad-State LogMsgStatus ([MIN/REQ]) ]---------------------------------------- | || [O.4.1] TYPES   ||
// || | - - [ Group O.4.1.a: Six-Field Log Record & T4 Status Enum ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/**
 * Deterministic structured log record uniting level, target, line, message, code, and DAR ticket.
 *
 * # Fields
 * - `level`: Diagnostic severity ([`DiagLevel`]).
 * - `target`: Logical target path or subsystem label (must be non-whitespace on commit).
 * - `line`: Optional 1-based line number inside `target`.
 * - `message`: Human-readable plain-ASCII diagnostic message (must be non-whitespace on commit).
 * - `code`: Optional [`OmniDiagCode`] carrying hierarchical ID and Tryte5 trunk.
 * - `dar_ticket`: Optional [`DarRepairTicket`] carrying block/room coordinates and repair tier.
 *
 * # Invariants
 * - Committed records have non-empty trimmed `target` and `message`, valid `code` matching
 *   `level`, and (if `dar_ticket` is attached) a `Proceed` DAR ticket sharing the same `code`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0301 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: empty or whitespace-only `target`.
 * - `[E-CORE-0302 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: empty or whitespace-only `message`.
 * - `[E-CORE-0303 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: code/level or DAR mismatch.
 */                                                                                                                  // | || [O.4] DOC_REC   ||
#[derive(Debug, Clone, PartialEq, Eq)]                                                                               // | || [O.4] REC_DRV   ||
pub struct StructuredLogRecord {                                                                                     // | || [O.4] REC_DEF   ||
    /**
     * Diagnostic severity level (`Error`, `Warn`, `Info`, `Trace`).
     */                                                                                                              // | || [O.4] REC_F1    ||
    pub level: DiagLevel,                                                                                            // | || [O.4] REC_LVL   ||
    /**
     * Logical target path or subsystem label (must be non-empty before commit).
     */                                                                                                              // | || [O.4] REC_F2    ||
    pub target: String,                                                                                              // | || [O.4] REC_TGT   ||
    /**
     * Optional 1-based line number within `target`.
     */                                                                                                              // | || [O.4] REC_F3    ||
    pub line: Option<usize>,                                                                                         // | || [O.4] REC_LN    ||
    /**
     * Human-readable plain-ASCII diagnostic message (must be non-empty before commit).
     */                                                                                                              // | || [O.4] REC_F4    ||
    pub message: String,                                                                                             // | || [O.4] REC_MSG   ||
    /**
     * Optional structured hierarchical code and Tryte5 sentinel trunk.
     */                                                                                                              // | || [O.4] REC_F5    ||
    pub code: Option<OmniDiagCode>,                                                                                  // | || [O.4] REC_CD    ||
    /**
     * Optional actionable DAR localization and repair ticket.
     */                                                                                                              // | || [O.4] REC_F6    ||
    pub dar_ticket: Option<DarRepairTicket>,                                                                         // | || [O.4] REC_DAR   ||
}                                                                                                                    // | || [O.4] REC_END   ||
/**
 * Quad-state T4 outcome for `error::log_msg` validation and commit gates (`+1/0/-1/-2`).
 *
 * # Variants
 * - `Proceed (+1)`: Record fields, optional code, and optional DAR ticket all cleared cleanly.
 * - `Await (0)`: Optional log slot absent (`None`) resting cleanly at `Tryte5 245`.
 * - `Rollback (-1)`: Empty target (`0301`), empty msg (`0302`), or code/DAR drift (`0303`).
 * - `Halt (-2)`: Out-of-band Tryte5 (`0101`) or self-audit drift (`0304`).
 *
 * # ABI & Memory Layout
 * `#[repr(i8)]` signed 1-byte POD matching Track 0 T4 weights (`+1`, `0`, `-1`, `-2`).
 *
 * # Invariants
 * - Strictly ordered `Proceed > Await > Rollback > Halt`; only `>= 0` earns `LOG_MSG_BATON_BIT`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0301..0303 | Tryte5 248/249/251 | -1:ROLLBACK]`
 * - `[E-CORE-0101 | Tryte5 255/0xFF NullSentinel]`, `[E-CORE-0304 | Tryte5 243/0xF3 Halt]`
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum LogMsgStatus {                                                                                              // | || [O.4] ST_DEF    ||
    /**
     * Log record validated cleanly and may emit ASCII or JSON (`+1:PROCEED`).
     */                                                                                                              // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /**
     * Optional log record slot is empty and rests cleanly (`0:AWAIT`).
     */                                                                                                              // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /**
     * Target, message, code level, or DAR ticket failed validation (`-1:ROLLBACK`).
     */                                                                                                              // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /**
     * Invalid Tryte5 sentinel or self-audit invariant tripped fail-closed (`NULL:HALT`).
     */                                                                                                              // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
// || | ---[ O.4.2: 20B LogMsgFlightCard POD & Rung-1C Diagnostic Presets ([STD]) ]------------------------------------ | || [O.4.2] POD_PRS ||
// || | - - [ Group O.4.2.a: Zero-Padding 20B Flight Card & Canonical Log Codes ] - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.2.a   ||
/**
 * Fixed 20-byte `#[repr(C)]` zero-padding Flight Card POD for `error::log_msg`.
 *
 * # Fields
 * - `rev`, `baton_mask`, `dar_code`: Schema rev (`5`), baton (`0x04`/`0`), and DAR subcode.
 * - `level_code`, `tryte5_trunk`, `has_code`, `has_dar`: Severity, Tryte5 byte & slot flags.
 * - `macro_cpi`, `micro_si`, `line_present`, `reserved`: Dual-rail clarity, line flag & 3B pad.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact `20` bytes, alignment `4`, zero implicit padding (pinned in Block 4 `A.1`).
 *
 * # Invariants
 * - `baton_mask == LOG_MSG_BATON_BIT` iff `macro_cpi > 0 && micro_si >= 0 && reserved == [0; 3]`.
 * - `tryte5_trunk` is guaranteed inside `243..=255` on every card synthesized by Block 5 `C.1`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0101 | Tryte5 255/0xFF NullSentinel | NULL:HALT]` (upstream Tryte5 lockout)
 * - `[E-CORE-0301..0304 | Tryte5 248/249/251/243]` (gated in Block 5 `C.4` [`can_commit_log_card`])
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct LogMsgFlightCard {                                                                                        // | || [O.4] FC_DEF    ||
    /**
     * Log schema revision (`LOG_MSG_REV == 5`).
     */                                                                                                              // | || [O.4] FC_F1     ||
    pub rev: u32,                                                                                                    // | || [POD] REV       ||
    /**
     * Earned Rung-1C baton (`LOG_MSG_BATON_BIT = 0x04`) when clear, else `0x00`.
     */                                                                                                              // | || [O.4] FC_F2     ||
    pub baton_mask: u32,                                                                                             // | || [POD] BATON     ||
    /**
     * Module DAR sub-code (`0` clear, `101`, or `301..=304` on fault).
     */                                                                                                              // | || [O.4] FC_F3     ||
    pub dar_code: u16,                                                                                               // | || [POD] DAR_CODE  ||
    /**
     * Numeric `DiagLevel` discriminant (`0..=3`), or `0` when absent/faulted.
     */                                                                                                              // | || [O.4] FC_F4     ||
    pub level_code: u8,                                                                                              // | || [POD] LEVEL     ||
    /**
     * Active Track 0 Tryte5 sentinel byte (`243..=255`).
     */                                                                                                              // | || [O.4] FC_F5     ||
    pub tryte5_trunk: u8,                                                                                            // | || [POD] TRYTE5    ||
    /**
     * `1` when an `OmniDiagCode` is attached to the record, else `0`.
     */                                                                                                              // | || [O.4] FC_F6     ||
    pub has_code: u8,                                                                                                // | || [POD] HAS_CD    ||
    /**
     * `1` when a `DarRepairTicket` is attached to the record, else `0`.
     */                                                                                                              // | || [O.4] FC_F7     ||
    pub has_dar: u8,                                                                                                 // | || [POD] HAS_DAR   ||
    /**
     * Macro CPI- rail clarity (`+1` clear, `-2` trip on self-audit failure).
     */                                                                                                              // | || [O.4] FC_F8     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /**
     * Micro -SI rail verdict (`+1/0/-1/-2` matching `LogMsgStatus`).
     */                                                                                                              // | || [O.4] FC_F9     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /**
     * `1` when a 1-based line number is attached, else `0`.
     */                                                                                                              // | || [O.4] FC_F10    ||
    pub line_present: u8,                                                                                            // | || [POD] HAS_LN    ||
    /**
     * Explicit zero alignment pad bytes locking exact 20-byte ABI size.
     */                                                                                                              // | || [O.4] FC_F11    ||
    pub reserved: [u8; 3],                                                                                           // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Rung-1C Proof Sheet POD synthesized in Block 4 `A.5`.
 *
 * Interlocks downward on Rung-1A [`codes_proof_sheet`] and Rung-1B [`dar_ticket_proof_sheet`]
 * before checking `target`, `message`, and severity alignment in a single `1x` pass.
 *
 * # Fields
 * - `earned_baton`, `criteria_mask`, `escalation_code`: Baton word, `A.1..A.4` mask & fault ID.
 * - `sec1_verify..sec4_emerge`: Four section T4 verdicts (`+1`, `0`, `-1`, `-2`).
 * - `validity`, `soundness`, `t4_verdict`, `reserved`: Soundness/validity meet & zero tail pad.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact `16` bytes, alignment `4`, zero implicit padding (pinned in Block 4 `A.1`).
 *
 * # Invariants
 * - `earned_baton == LOG_MSG_BATON_BIT` iff `validity > 0 && t4_verdict >= 0 && reserved == 0`.
 * - `t4_verdict == min(sec1_verify, sec2_validate, sec3_triad, sec4_emerge)`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0101 | Tryte5 255/0xFF NullSentinel | NULL:HALT]` (upstream code lockout)
 * - `[E-CORE-0301..0304 | Tryte5 248/249/251/243]` (local target, msg, mismatch, or audit fault)
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct LogMsgProofSheet {                                                                                        // | || [O.4] PS_DEF    ||
    /**
     * Earned Rung-1C baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
     */                                                                                                              // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /**
     * Four-bit pass mask across `A.1..A.4` (`0x000F` when all 4 sections hold).
     */                                                                                                              // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /**
     * Zero when clean, else DAR subcode (`101` or `301..=304`).
     */                                                                                                              // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /**
     * Section 1 (`A.1` static seals and calipers) T4 verdict (`+1` or `-2`).
     */                                                                                                              // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /**
     * Section 2 (`A.2` self-audit escape gate) T4 verdict (`+1` or `-2`).
     */                                                                                                              // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /**
     * Section 3 (`A.3` record and lower-baton check) T4 verdict (`+1`, `0`, `-1`, `-2`).
     */                                                                                                              // | || [O.4] PS_F6     ||
    pub sec3_triad: i8,                                                                                              // | || [POD] PS_S3     ||
    /**
     * Section 4 (`A.4` emergent readiness invariant) T4 verdict (`+1`, `0`, `-1`, `-2`).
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
pub use super::codes::{                                                                                              // | || [O.4] D300_U0   ||
    DIAG_LOG_CODE_MISMATCH, DIAG_LOG_EMPTY_MSG, DIAG_LOG_EMPTY_TARGET, DIAG_LOG_SELF_AUDIT,                          // | || [O.4] D300_U1   ||
};                                                                                                                 // ==| || [O.4] D300_UE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Defines one tidy record shape so every error prints clearly in text and JSON.          : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Separates `StructuredLogRecord`, 4-state `LogMsgStatus`, 20B `LogMsgFlightCard`, : || [O.5] INTERMED  ||
// ||   :   and `DIAG_LOG_*` presets (`E-CORE-0301..0304`) before Block 3 implements escaping and formatters.           : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-1C (`0x04`) leaf depending strictly downward on Rung-1A   : || [O.5] ENGINE    ||
// ||   :   `codes` (`0x01`) and Rung-1B `dar_ticket` (`0x02`) with exact `20B` `#[repr(C)]` Flight Card layout.        : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | repr_c=true | zero_unsafe=true                      : || [O.6] POSTURE   ||
// ||   : @intake_posture+ no_leak=true | audience=tri | schema_tier=standard | subsections=5 | groups=5                : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | RFC 8259 Escaper & Record Emitters        | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] JSON Escape | [B.2] Record Format | [B.3] Status Eval | [B.4] WHY/Contract    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]-----+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] JSON Escaper  : `escape_json_ascii` strictly quoting slashes, quotes & controls.   | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Record Format : `StructuredLogRecord` builders, `format_ascii` & `format_json`.    | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Status Eval   : `eval_log_record_status` classifying records into T4 verdicts.     | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY   : Pure Y-Space protocol boundary free of tests or CLI I/O.           | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Strict RFC 8259 JSON String Escaping | Z=0 INVARIANT GUARD ]----------------------------------+ || [B.1] ESCAPE    ||
// || | DOC: WHAT - Escapes quotes, backslashes, CR/LF/TAB and all control bytes `< 0x20` for deterministic JSON.       | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero external JSON crates requires rock-solid escaping so arbitrary diagnostic prose never breaks.  | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Single linear pass `O(L)` over `raw.chars()` using `JSON_CTRL_CEILING` (`0x20`).                    | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Zero-Dependency RFC 8259 ASCII Escaper ([MIN/REQ]) ]----------------------------------------------- | || [B.1.1] ESC_FN  ||
// || | - - [ Group B.1.1.a: Control-Byte & Quote Escaping Routine ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
/**
 * Escapes quotes, backslashes, and control bytes (`< 0x20`) for strict RFC 8259 JSON strings.
 *
 * # Arguments
 * - `raw`: Arbitrary UTF-8/ASCII text slice to escape for embedding inside JSON double quotes.
 *
 * # Returns
 * - Escaped owned `String` safe for direct inclusion inside `"..."` JSON string literals.
 *
 * # Panics & Invariants
 * - Never panics; single linear pass `O(L)`; encodes every byte `< JSON_CTRL_CEILING` (`0x20`).
 *
 * # Diagnostic & DAR Codes
 * - Exercised by [`log_escape_probe`] and [`log_msg_self_audit`] (`[E-CORE-0304 | Tryte5 243]`).
 */                                                                                                                  // | || [B.1] DOC_ESC   ||
#[must_use]                                                                                                          // | || [B.1] MU_ESC    ||
pub fn escape_json_ascii(raw: &str) -> String {                                                                      // | || [B.1] FN_ESC    ||
    let mut out = String::with_capacity(raw.len());                                                                  // | || [B.1] ESC_BUF   ||
    for ch in raw.chars() {                                                                                          // | || [B.1] ESC_FOR   ||
        match ch {                                                                                                   // | || [B.1] ESC_M     ||
            '\\' => out.push_str("\\\\"),                                                                            // | || [B.1] ESC_BS    ||
            '"' => out.push_str("\\\""),                                                                             // | || [B.1] ESC_QT    ||
            '\n' => out.push_str("\\n"),                                                                             // | || [B.1] ESC_LF    ||
            '\r' => out.push_str("\\r"),                                                                             // | || [B.1] ESC_CR    ||
            '\t' => out.push_str("\\t"),                                                                             // | || [B.1] ESC_TB    ||
            c if (c as u32) < JSON_CTRL_CEILING => {                                                                 // | || [B.1] ESC_CT1   ||
                out.push_str(&format!("\\u{:04x}", c as u32));                                                       // | || [B.1] ESC_CT2   ||
            }                                                                                                        // | || [B.1] ESC_CTE   ||
            c => out.push(c),                                                                                        // | || [B.1] ESC_OK    ||
        }                                                                                                            // | || [B.1] ESC_ME    ||
    }                                                                                                                // | || [B.1] ESC_END   ||
    out                                                                                                            // ==| || [B.1] ESC_RET   ||
}                                                                                                                    // | || [B.1] FN_ESCE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> StructuredLogRecord Builders, Plain-ASCII & JSON Emitters | Z=0 EMITTERS ]------------------+ || [B.2] EMITTERS  ||
// || | DOC: WHAT - Provides fluent `StructuredLogRecord` builders alongside deterministic `format_ascii`/`format_json`.| || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Preserves exact CLI line compatibility while emitting structured code + DAR telemetry for agents.   | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - `format_ascii` renders `[LVL TAG] path:ln [B#:R]: msg`; `format_json` emits compact RFC 8259 JSON.  | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Record Constructors & Dual-Format Renderers ([MIN/REQ]) ]------------------------------------------ | || [B.2.1] REC_FNS ||
// || | - - [ Group B.2.1.a: Fluent Builders, Plain-ASCII & Compact JSON Methods ] - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
impl StructuredLogRecord {                                                                                           // | || [B.2] IMPL_REC  ||
    /**
     * Constructs a base [`StructuredLogRecord`] with `code: None` and `dar_ticket: None`.
     *
     * # Arguments
     * - `level`: Diagnostic severity ([`DiagLevel`]).
     * - `target`: File path or logical subsystem target (`impl Into<String>`).
     * - `line`: Optional 1-based line coordinate inside `target`.
     * - `message`: Human-readable plain-ASCII diagnostic prose (`impl Into<String>`).
     *
     * # Returns
     * - Newly constructed [`StructuredLogRecord`] ready for `.with_code()` / `.with_dar()`.
     *
     * # Panics & Invariants
     * - Never panics; total builder (`target`/`message` emptiness checked by
     *   [`eval_log_record_status`]).
     *
     * # Diagnostic & DAR Codes
     * - Blank `target` trips `[E-CORE-0301 | Tryte5 248]`; blank `message` trips
     *   `[E-CORE-0302 | Tryte5 249]`.
     */                                                                                                              // | || [B.2] DOC_NEW   ||
    #[must_use]                                                                                                      // | || [B.2] MU_NEW    ||
    pub fn new(                                                                                                      // | || [B.2] FN_NEW1   ||
        level: DiagLevel,                                                                                            // | || [B.2] FN_NEW2   ||
        target: impl Into<String>,                                                                                   // | || [B.2] FN_NEW3   ||
        line: Option<usize>,                                                                                         // | || [B.2] FN_NEW4   ||
        message: impl Into<String>,                                                                                  // | || [B.2] FN_NEW5   ||
    ) -> Self {                                                                                                      // | || [B.2] FN_NEW6   ||
        Self {                                                                                                       // | || [B.2] NEW_LIT   ||
            level,                                                                                                   // | || [B.2] NEW_L     ||
            target: target.into(),                                                                                   // | || [B.2] NEW_T     ||
            line,                                                                                                    // | || [B.2] NEW_LN    ||
            message: message.into(),                                                                                 // | || [B.2] NEW_M     ||
            code: None,                                                                                              // | || [B.2] NEW_CD    ||
            dar_ticket: None,                                                                                        // | || [B.2] NEW_DR    ||
        }                                                                                                            // | || [B.2] NEW_END   ||
    }                                                                                                                // | || [B.2] FN_NEWE   ||
    /**
     * Attaches a structured [`OmniDiagCode`] to this log record cleanly.
     *
     * # Arguments
     * - `self`: Owned [`StructuredLogRecord`] being enriched.
     * - `code`: Structured 6-byte [`OmniDiagCode`] whose `level` should match `self.level`.
     *
     * # Returns
     * - Updated [`StructuredLogRecord`] with `self.code == Some(code)`.
     *
     * # Panics & Invariants
     * - Never panics; pure `const fn`, `O(1)`, zero allocation.
     *
     * # Diagnostic & DAR Codes
     * - `code.level != self.level` or invalid subcode trips `[E-CORE-0303 | Tryte5 251]`;
     *   Tryte5 `< 243` trips `[E-CORE-0101 | Tryte5 255]`.
     */                                                                                                              // | || [B.2] DOC_WC    ||
    #[must_use]                                                                                                      // | || [B.2] MU_WC     ||
    pub const fn with_code(mut self, code: OmniDiagCode) -> Self {                                                   // | || [B.2] FN_WC     ||
        self.code = Some(code);                                                                                      // | || [B.2] WC_SET    ||
        self                                                                                                         // | || [B.2] WC_RET    ||
    }                                                                                                                // | || [B.2] FN_WCE    ||
    /**
     * Attaches a [`DarRepairTicket`] to this log record cleanly.
     *
     * # Arguments
     * - `self`: Owned [`StructuredLogRecord`] being enriched.
     * - `ticket`: Actionable [`DarRepairTicket`] localizing the fault and repair tier.
     *
     * # Returns
     * - Updated [`StructuredLogRecord`] with `self.dar_ticket == Some(ticket)`.
     *
     * # Panics & Invariants
     * - Never panics; `O(1)` move, zero cloning.
     *
     * # Diagnostic & DAR Codes
     * - Unsound ticket trips `[E-CORE-0303 | Tryte5 251]` (or `[E-CORE-0101 | 255]` on bad trunk).
     */                                                                                                              // | || [B.2] DOC_WD    ||
    #[must_use]                                                                                                      // | || [B.2] MU_WD     ||
    pub fn with_dar(mut self, ticket: DarRepairTicket) -> Self {                                                     // | || [B.2] FN_WD     ||
        self.dar_ticket = Some(ticket);                                                                              // | || [B.2] WD_SET    ||
        self                                                                                                         // | || [B.2] WD_RET    ||
    }                                                                                                                // | || [B.2] FN_WDE    ||
    /**
     * Constructs a [`StructuredLogRecord`] directly from a localized [`DarRepairTicket`].
     *
     * Copies `ticket.code` and `ticket.coord.line` automatically so code, line coordinate, room
     * tag, repair tier, and recovery hint stay synchronized in one call.
     *
     * # Arguments
     * - `level`: Diagnostic severity ([`DiagLevel`], should match `ticket.code.level`).
     * - `target`: File path or subsystem target (`impl Into<String>`).
     * - `message`: Plain-ASCII diagnostic explanation (`impl Into<String>`).
     * - `ticket`: Localized [`DarRepairTicket`] supplying `code`, `line`, and DAR guidance.
     *
     * # Returns
     * - Synchronized [`StructuredLogRecord`] carrying both `code` and `dar_ticket`.
     *
     * # Panics & Invariants
     * - Never panics; synchronizes `record.code` and `record.line` directly from `ticket`.
     *
     * # Diagnostic & DAR Codes
     * - Mismatched `ticket.code.level != level` trips `[E-CORE-0303 | Tryte5 251 TrapParityCrc]`
     *   in [`eval_log_record_status`].
     */                                                                                                              // | || [B.2] DOC_FDT   ||
    #[must_use]                                                                                                      // | || [B.2] MU_FDT    ||
    pub fn from_dar_ticket(                                                                                          // | || [B.2] FN_FDT1   ||
        level: DiagLevel,                                                                                            // | || [B.2] FN_FDT2   ||
        target: impl Into<String>,                                                                                   // | || [B.2] FN_FDT3   ||
        message: impl Into<String>,                                                                                  // | || [B.2] FN_FDT4   ||
        ticket: DarRepairTicket,                                                                                     // | || [B.2] FN_FDT5   ||
    ) -> Self {                                                                                                      // | || [B.2] FN_FDT6   ||
        let line = ticket.coord.line;                                                                                // | || [B.2] FDT_LN    ||
        let code = ticket.code;                                                                                      // | || [B.2] FDT_CD    ||
        Self::new(level, target, line, message).with_code(code).with_dar(ticket)                                   // ==| || [B.2] FDT_RET   ||
    }                                                                                                                // | || [B.2] FN_FDTE   ||
    /**
     * Renders a deterministic single-line plain-ASCII log message with optional DAR repair hint.
     *
     * Preserves exact [`StructuredLogRecord::format_ascii`] prefix and appends
     * `" [DAR <tier> -> <action_hint>]"` whenever a [`DarRepairTicket`] is attached.
     *
     * # Arguments
     * - `&self`: Reference to [`StructuredLogRecord`] to format.
     *
     * # Returns
     * - Owned single-line plain-ASCII `String` with DAR hint suffix when non-empty.
     *
     * # Panics & Invariants
     * - Never panics; `O(L)` formatting; skips DAR suffix if `action_hint.trim().is_empty()`.
     *
     * # Diagnostic & DAR Codes
     * - Emits attached [`OmniDiagCode`] tag and DAR tier; gated by `[E-CORE-0301..0304]` on commit.
     */                                                                                                              // | || [B.2] DOC_ASH   ||
    #[must_use]                                                                                                      // | || [B.2] MU_ASH    ||
    pub fn format_ascii_with_hint(&self) -> String {                                                                 // | || [B.2] FN_ASH    ||
        let base = self.format_ascii();                                                                              // | || [B.2] ASH_BS    ||
        match self.dar_ticket.as_ref() {                                                                             // | || [B.2] ASH_MT    ||
            Some(t) if !t.action_hint.trim().is_empty() => {                                                         // | || [B.2] ASH_SM    ||
                format!("{base} [DAR {} -> {}]", t.tier.as_str(), t.action_hint.trim())                              // | || [B.2] ASH_FM    ||
            }                                                                                                        // | || [B.2] ASH_SE    ||
            _ => base,                                                                                               // | || [B.2] ASH_NO    ||
        }                                                                                                          // ==| || [B.2] ASH_RET   ||
    }                                                                                                                // | || [B.2] FN_ASHE   ||
    /**
     * Renders a deterministic single-line plain-ASCII log message.
     *
     * Coded grammar: `"[<LVL> <TAG>] <target>[:<line>][ [B<n>:<room>]]: <message>"`.
     * Uncoded grammar: `"[<BRACKET_4>] <target>[:<line>][ [B<n>:<room>]]: <message>"`.
     *
     * # Arguments
     * - `&self`: Reference to [`StructuredLogRecord`] to render.
     *
     * # Returns
     * - Owned deterministic plain-ASCII CLI line `String`.
     *
     * # Panics & Invariants
     * - Never panics; `O(L)` formatting; drops invalid block indices (`0`/`>5`) cleanly.
     *
     * # Diagnostic & DAR Codes
     * - Formats `[<LVL>-<DOM>-<NNNN>]` tags and `[B<n>:<room>]`; audited by `[E-CORE-0304]`.
     */                                                                                                              // | || [B.2] DOC_ASC   ||
    #[must_use]                                                                                                      // | || [B.2] MU_ASC    ||
    pub fn format_ascii(&self) -> String {                                                                           // | || [B.2] FN_ASC    ||
        let header = match self.code {                                                                               // | || [B.2] ASC_HDR   ||
            Some(c) => {                                                                                             // | || [B.2] ASC_H1    ||
                let lbl = self.level.bracket_label().trim();                                                         // | || [B.2] ASC_H2    ||
                format!("[{lbl} {}]", c.format_tag())                                                                // | || [B.2] ASC_H3    ||
            }                                                                                                        // | || [B.2] ASC_H4    ||
            None => format!("[{}]", self.level.bracket_label()),                                                     // | || [B.2] ASC_H5    ||
        };                                                                                                           // | || [B.2] ASC_HE    ||
        let loc = match self.line {                                                                                  // | || [B.2] ASC_LOC   ||
            Some(ln) => format!("{}:{ln}", self.target),                                                             // | || [B.2] ASC_L1    ||
            None => self.target.clone(),                                                                             // | || [B.2] ASC_L2    ||
        };                                                                                                           // | || [B.2] ASC_LE    ||
        let room = self                                                                                              // | || [B.2] ASC_R1    ||
            .dar_ticket                                                                                              // | || [B.2] ASC_R2    ||
            .as_ref()                                                                                                // | || [B.2] ASC_R3    ||
            .and_then(|t| t.coord.format_block_room())                                                               // | || [B.2] ASC_R4    ||
            .map(|r| format!(" {r}"))                                                                                // | || [B.2] ASC_R5    ||
            .unwrap_or_default();                                                                                    // | || [B.2] ASC_R6    ||
        format!("{header} {loc}{room}: {}", self.message)                                                          // ==| || [B.2] ASC_RET   ||
    }                                                                                                                // | || [B.2] FN_ASCE   ||
    /**
     * Renders a deterministic compact RFC 8259 JSON object string.
     *
     * Emits exact keys `level`, `target`, `line`, `code` (`{tag,tryte5}` or `null`),
     * `dar` (`{tier,room,hint}` or `null`), and `msg`.
     *
     * # Arguments
     * - `&self`: Reference to [`StructuredLogRecord`] to serialize.
     *
     * # Returns
     * - Compact single-line RFC 8259 JSON object `String` with all string values escaped.
     *
     * # Panics & Invariants
     * - Never panics; zero external JSON crate dependencies; escapes every string via
     *   [`escape_json_ascii`].
     *
     * # Diagnostic & DAR Codes
     * - Serializes `code.tag` + `code.tryte5`; escaping verified by `[E-CORE-0304 | Tryte5 243]`.
     */                                                                                                              // | || [B.2] DOC_JSN   ||
    #[must_use]                                                                                                      // | || [B.2] MU_JSN    ||
    pub fn format_json(&self) -> String {                                                                            // | || [B.2] FN_JSN    ||
        let level_str = self.level.bracket_label().trim();                                                           // | || [B.2] JSN_LVL   ||
        let line_json = self                                                                                         // | || [B.2] JSN_L1    ||
            .line                                                                                                    // | || [B.2] JSN_L2    ||
            .map_or_else(|| "null".to_string(), |ln| ln.to_string());                                                // | || [B.2] JSN_L3    ||
        let code_json = self.code.map_or_else(                                                                       // | || [B.2] JSN_C1    ||
            || "null".to_string(),                                                                                   // | || [B.2] JSN_C2    ||
            |c| {                                                                                                    // | || [B.2] JSN_C3    ||
                format!(                                                                                             // | || [B.2] JSN_C4    ||
                    "{{\"tag\":\"{}\",\"tryte5\":{}}}",                                                              // | || [B.2] JSN_C5    ||
                    escape_json_ascii(&c.format_tag()),                                                              // | || [B.2] JSN_C6    ||
                    c.tryte5_trunk                                                                                   // | || [B.2] JSN_C7    ||
                )                                                                                                    // | || [B.2] JSN_C8    ||
            },                                                                                                       // | || [B.2] JSN_C9    ||
        );                                                                                                           // | || [B.2] JSN_CE    ||
        let dar_json = self.dar_ticket.as_ref().map_or_else(                                                         // | || [B.2] JSN_D1    ||
            || "null".to_string(),                                                                                   // | || [B.2] JSN_D2    ||
            |t| {                                                                                                    // | || [B.2] JSN_D3    ||
                let room = t.coord.format_block_room().map_or_else(                                                  // | || [B.2] JSN_D4    ||
                    || "null".to_string(),                                                                           // | || [B.2] JSN_D5    ||
                    |r| format!("\"{}\"", escape_json_ascii(&r)),                                                    // | || [B.2] JSN_D6    ||
                );                                                                                                   // | || [B.2] JSN_D7    ||
                format!(                                                                                             // | || [B.2] JSN_D8    ||
                    "{{\"tier\":\"{}\",\"room\":{},\"hint\":\"{}\"}}",                                               // | || [B.2] JSN_D9    ||
                    escape_json_ascii(t.tier.as_str()),                                                              // | || [B.2] JSN_D10   ||
                    room,                                                                                            // | || [B.2] JSN_D11   ||
                    escape_json_ascii(&t.action_hint)                                                                // | || [B.2] JSN_D12   ||
                )                                                                                                    // | || [B.2] JSN_D13   ||
            },                                                                                                       // | || [B.2] JSN_D14   ||
        );                                                                                                           // | || [B.2] JSN_DE    ||
        format!(                                                                                                     // | || [B.2] JSN_F1    ||
            concat!(                                                                                                 // | || [B.2] JSN_F2    ||
                "{{\"level\":\"{}\",\"target\":\"{}\",\"line\":{},",                                                 // | || [B.2] JSN_F3    ||
                "\"code\":{},\"dar\":{},\"msg\":\"{}\"}}"                                                            // | || [B.2] JSN_F4    ||
            ),                                                                                                       // | || [B.2] JSN_F5    ||
            escape_json_ascii(level_str),                                                                            // | || [B.2] JSN_F6    ||
            escape_json_ascii(&self.target),                                                                         // | || [B.2] JSN_F7    ||
            line_json,                                                                                               // | || [B.2] JSN_F8    ||
            code_json,                                                                                               // | || [B.2] JSN_F9    ||
            dar_json,                                                                                                // | || [B.2] JSN_F10   ||
            escape_json_ascii(&self.message),                                                                        // | || [B.2] JSN_F11   ||
        )                                                                                                          // ==| || [B.2] JSN_RET   ||
    }                                                                                                                // | || [B.2] FN_JSNE   ||
}                                                                                                                    // | || [B.2] IMPL_RECE ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Quad-State Structured Log Record Evaluator | Z=0 PROTOCOL SURFACE ]----------------------+ || [B.3] DISPATCH  ||
// || | DOC: WHAT - Evaluates `Option<&StructuredLogRecord>` into `Proceed`, `Await`, `Rollback`, or `Halt`.            | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Blocks blank targets, blank messages, level drift & broken DAR tickets before telemetry emission.   | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Checks Tryte5 (`Halt`), then target/message/code/DAR (`Rollback`), `None` (`Await`), else `Proceed`.| || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Quad-State Log Soundness Evaluator ([STD]) ]------------------------------------------------------- | || [B.3.1] EVAL_FN ||
// || | - - [ Group B.3.1.a: Target, Message, Code & DAR Consistency Validator ] - - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/**
 * Evaluates an optional [`StructuredLogRecord`] into its quad-state [`LogMsgStatus`].
 *
 * # Arguments
 * - `record`: Optional reference to a [`StructuredLogRecord`] (`None` for empty standby slot).
 *
 * # Returns
 * - `LogMsgStatus::Await` (`None`), `LogMsgStatus::Halt` (Tryte5 `< 243`),
 *   `LogMsgStatus::Rollback` (blank target/message, mismatched level, or bad DAR), or `Proceed`.
 *
 * # Panics & Invariants
 * - Never panics; pure non-allocating inspection (`O(L)` trim), checks Tryte5 before fields.
 *
 * # Diagnostic & DAR Codes
 * - `None` -> `LogMsgStatus::Await` (`0:AWAIT`).
 * - Tryte5 `< 243` on `code` or `dar_ticket.code` -> `[E-CORE-0101 | Tryte5 255/0xFF Halt]`.
 * - Blank `target` -> `[E-CORE-0301 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`.
 * - Blank `message` -> `[E-CORE-0302 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`.
 * - Invalid `code`, `code.level != record.level`, or unsound `dar_ticket` ->
 *   `[E-CORE-0303 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub fn eval_log_record_status(record: Option<&StructuredLogRecord>) -> LogMsgStatus {                                // | || [B.3] FN_EV     ||
    let Some(r) = record else {                                                                                      // | || [B.3] EV_NONE   ||
        return LogMsgStatus::Await;                                                                                  // | || [B.3] EV_AW     ||
    };                                                                                                               // | || [B.3] EV_NE     ||
    if r.code.is_some_and(|c| !is_valid_tryte5_trunk(c.tryte5_trunk)) {                                              // | || [B.3] EV_T5C    ||
        return LogMsgStatus::Halt;                                                                                   // | || [B.3] EV_HC     ||
    }                                                                                                                // | || [B.3] EV_T5CE   ||
    if r.dar_ticket.as_ref().is_some_and(|t| !is_valid_tryte5_trunk(t.code.tryte5_trunk)) {                          // | || [B.3] EV_T5D    ||
        return LogMsgStatus::Halt;                                                                                   // | || [B.3] EV_HD     ||
    }                                                                                                                // | || [B.3] EV_T5DE   ||
    if r.target.trim().is_empty() || r.message.trim().is_empty() {                                                   // | || [B.3] EV_EMP    ||
        return LogMsgStatus::Rollback;                                                                               // | || [B.3] EV_RB1    ||
    }                                                                                                                // | || [B.3] EV_EMPE   ||
    if r.code.is_some_and(|c| !c.is_valid() || c.level != r.level) {                                                 // | || [B.3] EV_CD     ||
        return LogMsgStatus::Rollback;                                                                               // | || [B.3] EV_RB2    ||
    }                                                                                                                // | || [B.3] EV_CDE    ||
    if let Some(t) = r.dar_ticket.as_ref() {                                                                         // | || [B.3] EV_DR     ||
        if eval_dar_ticket_status(Some(t)) != DarTicketStatus::Proceed {                                             // | || [B.3] EV_DR1    ||
            return LogMsgStatus::Rollback;                                                                           // | || [B.3] EV_RB3    ||
        }                                                                                                            // | || [B.3] EV_DR2    ||
    }                                                                                                                // | || [B.3] EV_DRE    ||
    LogMsgStatus::Proceed                                                                                          // ==| || [B.3] EV_OK     ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Keeps human log lines and JSON records uniform, safe, and easy to trust.               : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Separates RFC 8259 string escaping, dual ASCII/JSON record rendering, and        : || [B.4] INTERMED  ||
// ||   :   `eval_log_record_status` cleanly ahead of Block 4 self-audit and Block 5 atomic commit gates.               : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep, zero-unsafe `rust_body.lib` enforcing downward DAG order      : || [B.4] ENGINE    ||
// ||   :   over Rung-1A `codes` and Rung-1B `dar_ticket` with `no_leak=true` separation ahead of Block 4 calipers.     : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | archetype=operational | subsystems=3 | zero_deps=true                    : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri | schema_tier=standard                         : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ subsections=3 | groups=3                                                                      : || [B.4] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Structured Log 4x4 Bench| [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Structured Log 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]--------------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.lib : Rung-1C structured log emitter 4x4 proof bench, Triad & Proof Sheet.                 | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 7 compile-time calipers pinning Rev 5, upstream seals, `0x04` & PODs.        | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `log_escape_probe` & `log_msg_self_audit` proving RFC 8259 & ASCII fidelity. | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `log_msg_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP` pointers.      | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Unit Suite  : 4-section `#[cfg(test)]` suite covering JSON, controls, C.2 & C.4 commit.    | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `log_msg_proof_sheet` (16B POD, 1x eval, Rung-1A/1B interlock).   | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`domain=toolchain`, `AUDIT-->CLOSING`).| || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED | 0:AWAIT (None) | -1:ROLLBACK (E-CORE-0301..0303) | NULL:HALT (E-CORE-0101/0304).     | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (6 Compile-Time Log Calipers) | Z=0 CALIBERS ]------------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks 6 compile-time assertions for Rev 5, upstream seals, disjoint `0x04` bit & 20B POD size.      | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Certifies Rung-1A/1B seals in O(1) and locks RFC 8259 & POD invariants before compilation.          | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluated by `rustc` with zero runtime cost ahead of Block 5 Sandwich execution.                    | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Baton, Upstream Seal & Layout Calipers ([MIN/REQ]) ]---------------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Six Compile-Time Structured Log Invariants ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(LOG_MSG_REV == 5 && LOG_MSG_BATON_BIT == 0x04);                                              // ==| || [A.1] REV_PIN   ||
const _: () = assert!(CODES_SEALED == 1 && DAR_TICKET_SEALED == 1);                                                // ==| || [A.1] UP_SEALS  ||
const _: () = assert!((LOG_MSG_BATON_BIT & (CODES_BATON_BIT | DAR_TICKET_BATON_BIT)) == 0);                        // ==| || [A.1] DISJOINT  ||
const _: () = assert!(JSON_CTRL_CEILING == 0x20);                                                                  // ==| || [A.1] CTL_PIN   ||
const _: () = assert!(core::mem::size_of::<LogMsgFlightCard>() == 20);                                             // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<LogMsgProofSheet>() == 16);                                             // ==| || [A.1] PS_SIZE   ||
const _: () = assert!(                                                                                               // | || [A.1] T4_OPEN   ||
    (LogMsgStatus::Proceed as i8) == 1 && (LogMsgStatus::Await as i8) == 0                                           // | || [A.1] T4_POS    ||
        && (LogMsgStatus::Rollback as i8) == -1 && (LogMsgStatus::Halt as i8) == -2                                  // | || [A.1] T4_NEG    ||
);                                                                                                                 // ==| || [A.1] T4_PIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive Escape & Self-Audit) | Z=0 RUNTIME PROBE ]----------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Runs `log_escape_probe` and `log_msg_self_audit` verifying JSON escaping, ASCII lines & fault traps.| || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves malformed quotes/controls escape cleanly and blank records invert to `Rollback` determinist. | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive pure checks invoked by `log_msg_triad_gate` and `error::mod::error_self_audit`.     | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: RFC 8259 Escape Probe & Self-Audit Routine ([MIN/REQ]) ]------------------------------------------- | || [A.2.1] PROBES  ||
// || | - - [ Group A.2.1.a: Escape Integrity & Structured Log Self-Audit ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * Verifies RFC 8259 escaping on quotes, backslashes, and control bytes, returning [`LogMsgStatus`].
 *
 * # Arguments
 * - *None* (zero-argument deterministic escaping probe).
 *
 * # Returns
 * - `LogMsgStatus::Proceed` when escaping matches `"a\\\"b\\\\c\\n\\u0001"`, else `Halt`.
 *
 * # Panics & Invariants
 * - Never panics; non-destructive, tests quotes, backslashes, LF, and control byte `0x01`.
 *
 * # Diagnostic & DAR Codes
 * - Returns `LogMsgStatus::Halt` (`[E-CORE-0304 | Tryte5 243/0xF3 Halt]`) on escape drift.
 */                                                                                                                  // | || [A.2] DOC_EP    ||
#[must_use]                                                                                                          // | || [A.2] MU_EP     ||
pub fn log_escape_probe() -> LogMsgStatus {                                                                          // | || [A.2] FN_EP     ||
    if escape_json_ascii("a\"b\\c\n\x01") != "a\\\"b\\\\c\\n\\u0001" {                                               // | || [A.2] EP_CHK    ||
        return LogMsgStatus::Halt;                                                                                   // | || [A.2] EP_HL     ||
    }                                                                                                                // | || [A.2] EP_END    ||
    LogMsgStatus::Proceed                                                                                          // ==| || [A.2] EP_OK     ||
}                                                                                                                    // | || [A.2] FN_EPE    ||
/**
 * Verifies JSON escaping, plain-ASCII formatting, and record fault inversion for `error::log_msg`.
 *
 * # Arguments
 * - *None* (zero-argument Rung-1C self-audit).
 *
 * # Returns
 * - `Ok(())` when escaping, ASCII formatting, DAR hint suffix, and blank-record rejection hold.
 *
 * # Errors
 * - Returns `Err("error::log_msg self-audit failed: ... (E-CORE-0304)")` (`Tryte5 243/0xF3 Halt`)
 *   if RFC 8259 escaping, plain-ASCII formatting, or empty-field fault rejection drifts.
 *
 * # Panics & Invariants
 * - Never panics; non-destructive pure runtime check.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0304 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Rung-1C self-audit tripwire.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn log_msg_self_audit() -> Result<(), &'static str> {                                                            // | || [A.2] SELF      ||
    if !matches!(log_escape_probe(), LogMsgStatus::Proceed) {                                                        // | || [A.2] SA_ESC    ||
        return Err("error::log_msg self-audit failed: JSON escape drifted (E-CORE-0304)");                           // | || [A.2] SA_E1     ||
    }                                                                                                                // | || [A.2] SA_EE     ||
    let ok_rec = StructuredLogRecord::new(DiagLevel::Info, "self", Some(1), "ok");                                   // | || [A.2] SA_REC    ||
    if ok_rec.format_ascii() != "[INFO] self:1: ok" {                                                                // | || [A.2] SA_ASC    ||
        return Err("error::log_msg self-audit failed: ASCII log line drifted (E-CORE-0304)");                        // | || [A.2] SA_E2     ||
    }                                                                                                                // | || [A.2] SA_AE     ||
    let blank = StructuredLogRecord::new(DiagLevel::Error, "", None, "msg");                                         // | || [A.2] SA_BLK    ||
    let tkt = DarRepairTicket::for_framework_room(                                                                   // | || [A.2] SA_TK0    ||
        super::codes::DIAG_META_BANNER_MISSING, 1, "M.1", Some(1), Some(1),                                          // | || [A.2] SA_TK1    ||
        super::dar_ticket::DarRepairTier::Tier2Semantic, "Add BLOCK 1 banner",                                       // | || [A.2] SA_TK2    ||
    );                                                                                                               // | || [A.2] SA_TKE    ||
    let dar_rec = StructuredLogRecord::from_dar_ticket(DiagLevel::Error, "a.rs", "missing", tkt);                    // | || [A.2] SA_DR     ||
    if !matches!(eval_log_record_status(Some(&ok_rec)), LogMsgStatus::Proceed)                                       // | || [A.2] SA_P1     ||
        || !matches!(eval_log_record_status(None), LogMsgStatus::Await)                                              // | || [A.2] SA_P2     ||
        || !matches!(eval_log_record_status(Some(&blank)), LogMsgStatus::Rollback)                                   // | || [A.2] SA_P3     ||
        || !dar_rec.format_ascii_with_hint().contains("[DAR Tier2:Semantic -> Add BLOCK 1 banner]")                  // | || [A.2] SA_P4     ||
    {                                                                                                                // | || [A.2] SA_PB     ||
        return Err("error::log_msg self-audit failed: record status gate drifted (E-CORE-0304)");                    // | || [A.2] SA_E3     ||
    }                                                                                                                // | || [A.2] SA_PE     ||
    Ok(())                                                                                                         // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Assertions, Signal Triad & DAR Map | AUDIT --> CLOSING ]----------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `log_msg_triad_gate` over `Option<&StructuredLogRecord>` and binds 4-Signal Quad + `DAR_MAP`.  | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) when self-audit fails before any ASCII/JSON telemetry line may commit.        | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `log_msg_self_audit()`, then delegates to `eval_log_record_status(record)`.                   | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Signal Triad Interlock & DAR Fault Coordinates ([STD]) ]------------------------------------------- | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: Signal Triad Gate & O(1) DAR Map ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
/**
 * Runs the `error::log_msg` Signal Triad gate over `record`, returning [`LogMsgStatus`].
 *
 * # Arguments
 * - `record`: Optional reference to a [`StructuredLogRecord`] to validate.
 *
 * # Returns
 * - `LogMsgStatus::Halt` (self-audit or Tryte5 `< 243`), `Rollback`, `Await` (`None`), or
 *   `Proceed`.
 *
 * # Panics & Invariants
 * - Never panics; fails closed on [`log_msg_self_audit`] before [`eval_log_record_status`].
 *
 * # Diagnostic & DAR Codes
 * - Self-audit failure -> `LogMsgStatus::Halt` (`[E-CORE-0304 | Tryte5 243/0xF3 Halt]`).
 * - Delegates `[E-CORE-0301..0303]` (`Rollback`) and `[E-CORE-0101]` (`Halt`).
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] TG_MU     ||
pub fn log_msg_triad_gate(record: Option<&StructuredLogRecord>) -> LogMsgStatus {                                    // | || [A.3] TRIAD_FN  ||
    if log_msg_self_audit().is_err() {                                                                               // | || [A.3] GATE_WIRE ||
        return LogMsgStatus::Halt;                                                                                   // | || [A.3] HALT_RET  ||
    }                                                                                                                // | || [A.3] GATE_END  ||
    eval_log_record_status(record)                                                                                 // ==| || [A.3] EVAL_RET  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Log Emitter Signal Semantics                        | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_baton_20B@R20 | A.2=escape_json_ascii@R10 | A.3=triad_gate@R15 | A.4=log_unit_suite@R5       | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Four-Section Structured Log Unit Suite | Z=0 UNIT_TESTS ]-------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Runs 4 inline `#[cfg(test)]` tests covering coded/uncoded ASCII, JSON, C.2 projectors & C.4 commit. | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees RFC 8259 escaping, Tryte5 `251` parity, and commit-gate refusals never regress.          | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]`; zero test symbols leak outside Block 4.                     | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Inline Unit Suite ([STD]) ]----------------------------------------------------------- | || [A.4.1] UNIT_MOD||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] CLIPPY    ||
mod tests {                                                                                                          // | || [A.4] MOD_OPEN  ||
    use super::super::dar_ticket::{DarRepairTier, DiagCoord};                                                        // | || [A.4] USE_DT    ||
    use super::*;                                                                                                    // | || [A.4] USE_SUPER ||
    /**
     * Sec 1 (Always Pass): verifies coded + DAR `StructuredLogRecord` ASCII and RFC 8259 JSON
     * emission (`B.1`/`B.2`), `C.1`/`C.2` projection, and `C.4` `commit_log_{ascii,json}`.
     *
     * # Arguments
     * - *None* (inline `#[test]` harness).
     *
     * # Returns
     * - `()` on assertion success.
     *
     * # Panics & Invariants
     * - Panics via `assert_eq!`/`assert!` if coded ASCII, JSON fields, or Tryte5 `251` drift.
     *
     * # Diagnostic & DAR Codes
     * - Exercises `[E-META-0101 | Tryte5 251/0xFB TrapParityCrc]` with `Tier3:CovenantLocked`.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_ATTR   ||
    fn test_log_msg_sec1_always_pass_coded_ascii_and_json() {                                                        // | || [A.4] SEC1_PASS ||
        let code = OmniDiagCode::error(DiagDomain::Metadata, 101);                                                   // | || [A.4] T1_CODE   ||
        let coord = DiagCoord::in_block_room(1, "M.7", Some(12), Some(-1));                                          // | || [A.4] T1_CRD    ||
        let tkt = DarRepairTicket::covenant_locked(code, coord, "Verify seal via seal --verify");                    // | || [A.4] T1_TKT    ||
        let rec = StructuredLogRecord::new(DiagLevel::Error, "README.md", Some(12), "seal mismatch")                 // | || [A.4] T1_R1     ||
            .with_code(code)                                                                                         // | || [A.4] T1_R2     ||
            .with_dar(tkt);                                                                                          // | || [A.4] T1_R3     ||
        let card = log_msg_flight_card(Some(&rec));                                                                  // | || [A.4] T1_FC     ||
        assert_eq!(rec.format_ascii(), "[ERR E-META-0101] README.md:12 [B1:M.7]: seal mismatch");                    // | || [A.4] T1_ASC    ||
        let json = rec.format_json();                                                                                // | || [A.4] T1_JSN    ||
        assert!(json.contains("\"tag\":\"E-META-0101\""));                                                           // | || [A.4] T1_J1     ||
        assert!(json.contains("\"tryte5\":251"));                                                                    // | || [A.4] T1_J2     ||
        assert!(json.contains("\"tier\":\"Tier3:CovenantLocked\""));                                                 // | || [A.4] T1_J3     ||
        assert_eq!(project_log_rail_label(&card), "CLEAR:PROCEED");                                                  // | || [A.4] T1_RAIL   ||
        assert_eq!(project_log_tryte5(&card), Tryte5Trunk::TrapParityCrc.as_u8());                                   // | || [A.4] T1_T5     ||
        assert!(can_commit_log_card(&card));                                                                         // | || [A.4] T1_CMT    ||
        assert_eq!(commit_log_ascii(&card, &rec), Ok(rec.format_ascii()));                                           // | || [A.4] T1_CA     ||
        assert_eq!(commit_log_json(&card, &rec), Ok(json));                                                          // | || [A.4] T1_CJ     ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Sec 2 (Never Fail): verifies RFC 8259 control escaping and fail-closed rejection of blank
     * target, blank message, and mismatched severity across `B.1`/`B.3`/`C.2`/`C.4`.
     *
     * # Arguments
     * - *None* (inline `#[test]` harness).
     *
     * # Returns
     * - `()` on assertion success.
     *
     * # Panics & Invariants
     * - Panics via `assert_eq!`/`assert!` if malformed records commit or escape bytes drift.
     *
     * # Diagnostic & DAR Codes
     * - Exercises `[E-CORE-0301 | 248]`, `[E-CORE-0302 | 249]`, and `[E-CORE-0303 | 251]`.
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_ATTR   ||
    fn test_log_msg_sec2_never_fail_escapes_and_rejects_malformed() {                                                // | || [A.4] SEC2_FAIL ||
        assert_eq!(escape_json_ascii("\x01\t\r\n\"\\"), "\\u0001\\t\\r\\n\\\"\\\\");                                 // | || [A.4] T2_ESC    ||
        let no_tgt = StructuredLogRecord::new(DiagLevel::Error, "  ", None, "bad");                                  // | || [A.4] T2_NT     ||
        let no_msg = StructuredLogRecord::new(DiagLevel::Error, "a.rs", None, "");                                   // | || [A.4] T2_NM     ||
        let bad_lvl = StructuredLogRecord::new(DiagLevel::Info, "a.rs", None, "drift")                               // | || [A.4] T2_BL1    ||
            .with_code(DIAG_LOG_CODE_MISMATCH);                                                                      // | || [A.4] T2_BL2    ||
        let c1 = log_msg_flight_card(Some(&no_tgt));                                                                 // | || [A.4] T2_C1     ||
        let c2 = log_msg_flight_card(Some(&no_msg));                                                                 // | || [A.4] T2_C2     ||
        let c3 = log_msg_flight_card(Some(&bad_lvl));                                                                // | || [A.4] T2_C3     ||
        assert_eq!(project_log_diag_tag(&c1), "E-CORE-0301");                                                        // | || [A.4] T2_D1     ||
        assert_eq!(project_log_diag_tag(&c2), "E-CORE-0302");                                                        // | || [A.4] T2_D2     ||
        assert_eq!(project_log_diag_tag(&c3), "E-CORE-0303");                                                        // | || [A.4] T2_D3     ||
        assert!(!can_commit_log_card(&c1) && commit_log_ascii(&c1, &no_tgt).is_err());                               // | || [A.4] T2_R1     ||
        assert!(!can_commit_log_card(&c2) && commit_log_json(&c2, &no_msg).is_err());                                // | || [A.4] T2_R2     ||
        assert!(!can_commit_log_card(&c3) && commit_log_ascii(&c3, &bad_lvl).is_err());                              // | || [A.4] T2_R3     ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Sec 3 (Invariants & Limits): verifies uncoded compatibility rendering (`[ERR ] ...`, JSON
     * `"code":null,"dar":null`) and `DarRepairTier` label parity (`O.4`/`B.2`).
     *
     * # Arguments
     * - *None* (inline `#[test]` harness).
     *
     * # Returns
     * - `()` on assertion success.
     *
     * # Panics & Invariants
     * - Panics via `assert_eq!`/`assert!` if uncoded ASCII or JSON compatibility formats drift.
     *
     * # Diagnostic & DAR Codes
     * - Verifies backward-compatible uncoded records guarded by `[E-CORE-0304 | Tryte5 243]`.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_ATTR   ||
    fn test_log_msg_sec3_invariants_uncoded_compat_format() {                                                        // | || [A.4] SEC3_INV  ||
        let rec = StructuredLogRecord::new(DiagLevel::Error, "src/lib.rs", None, "missing block");                   // | || [A.4] T3_REC    ||
        assert_eq!(rec.format_ascii(), "[ERR ] src/lib.rs: missing block");                                          // | || [A.4] T3_ASC    ||
        assert!(rec.format_json().contains("\"code\":null,\"dar\":null"));                                           // | || [A.4] T3_JSN    ||
        assert_eq!(DarRepairTier::Tier1Mechanical.as_str(), "Tier1:Mechanical");                                     // | || [A.4] T3_TIER   ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Sec 4 (Emergence): verifies full Rung-1C readiness across `log_msg_self_audit`,
     * `log_msg_proof_sheet` (`A.5`), and Block 5 `C.1`/`C.3` seals.
     *
     * # Arguments
     * - *None* (inline `#[test]` harness).
     *
     * # Returns
     * - `()` on assertion success.
     *
     * # Panics & Invariants
     * - Panics via `assert_eq!`/`assert!` if Proof Sheet baton gating or `LOG_MSG_MODULE_ID`
     *   drifts.
     *
     * # Diagnostic & DAR Codes
     * - Exercises clean `0x04` baton, `CLEAR:AWAIT`, and escalation `301` (`[E-CORE-0301]`).
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_ATTR   ||
    fn test_log_msg_sec4_emergence_self_audit() {                                                                    // | || [A.4] SEC4_EMER ||
        let await_card = log_msg_flight_card(None);                                                                  // | || [A.4] T4_AW     ||
        let ok_rec = StructuredLogRecord::new(DiagLevel::Info, "build.rs", Some(1), "ok");                           // | || [A.4] T4_OKR    ||
        let ps_ok = log_msg_proof_sheet(Some(&ok_rec));                                                              // | || [A.4] T4_PSOK   ||
        let bad_rec = StructuredLogRecord::new(DiagLevel::Error, "", None, "no target");                             // | || [A.4] T4_BR     ||
        let ps_bad = log_msg_proof_sheet(Some(&bad_rec));                                                            // | || [A.4] T4_PSB    ||
        assert!(log_msg_self_audit().is_ok());                                                                       // | || [A.4] T4_SA     ||
        assert!(is_log_msg_ready() && log_msg_status() == "READY");                                                  // | || [A.4] T4_RDY    ||
        assert_eq!(project_log_rail_label(&await_card), "CLEAR:AWAIT");                                              // | || [A.4] T4_RAIL   ||
        assert!(can_commit_log_card(&await_card));                                                                   // | || [A.4] T4_CMT    ||
        assert_eq!(ps_ok.validity, 1);                                                                               // | || [A.4] T4_PSV    ||
        assert_eq!(ps_ok.criteria_mask, 0x000F);                                                                     // | || [A.4] T4_PSM    ||
        assert_eq!(ps_ok.escalation_code, 0);                                                                        // | || [A.4] T4_PSE    ||
        assert_ne!(ps_ok.earned_baton, 0);                                                                           // | || [A.4] T4_PSBN   ||
        assert_eq!(ps_bad.validity, -1);                                                                             // | || [A.4] T4_BV     ||
        assert_eq!(ps_bad.earned_baton, 0);                                                                          // | || [A.4] T4_BB     ||
        assert_eq!(ps_bad.escalation_code, 301);                                                                     // | || [A.4] T4_BE     ||
        assert_eq!(LOG_MSG_MODULE_ID, "omnicode.track7.validator.omnicheck.error.log_msg");                          // | || [A.4] T4_ID     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesizer (1x Eval & Rung-1A/1B Interlock) | Z=0 PROOF SYNTHESIS ]----+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `LogMsgProofSheet` evaluating A.1..A.4 once (`1x`) + lower-rung baton interlocks.   | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Short-circuits fail-fast if attached code or DAR ticket withholds its baton and avoids 2x audits.   | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `C.1` (`log_msg_flight_card`) and Rung-1D `error_proof_sheet`.               | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: Section Verdicts, Executable `log_msg_proof_sheet` & Baton Relay ] - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates Block 4 criteria once (`1x`) and synthesizes a 16-byte [`LogMsgProofSheet`].
 *
 * Interlocks downward on Rung-1A [`codes_proof_sheet`] and Rung-1B [`dar_ticket_proof_sheet`]
 * when optional `code` or `dar_ticket` fields are attached. Releases `earned_baton != 0` strictly
 * when `validity > 0` and `t4_verdict >= 0`.
 *
 * # Arguments
 * - `record`: Optional [`StructuredLogRecord`] (`None` yields a clean `0:AWAIT` proof sheet).
 *
 * # Returns
 * - 16-byte [`LogMsgProofSheet`] POD with `earned_baton`, `criteria_mask`, `escalation_code`,
 *   per-section T4 scores, `validity`, `soundness`, and monotone meet `t4_verdict`.
 *
 * # Panics & Invariants
 * - Never panics; single-pass `1x` synthesis, downward DAG interlock on Rungs 1A/1B.
 *
 * # Diagnostic & DAR Codes
 * - Stamps `escalation_code` matching `[E-CORE-0101 | 255]` or `[E-CORE-0301..0304]`.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn log_msg_proof_sheet(record: Option<&StructuredLogRecord>) -> LogMsgProofSheet {                               // | || [A.5] FN_PS     ||
    let sec1: i8 = if CODES_SEALED == 1 && DAR_TICKET_SEALED == 1 && codes_static_proof() {                          // | || [A.5] PS_S1A    ||
        1                                                                                                            // | || [A.5] PS_S1B    ||
    } else {                                                                                                         // | || [A.5] PS_S1C    ||
        -2                                                                                                           // | || [A.5] PS_S1D    ||
    };                                                                                                               // | || [A.5] PS_S1E    ||
    let sec2: i8 = if log_msg_self_audit().is_ok() { 1 } else { -2 };                                                // | || [A.5] PS_S2     ||
    let (sec3, esc_raw): (i8, u16) = if sec1 <= 0 || sec2 <= 0 {                                                     // | || [A.5] PS_S30    ||
        (LogMsgStatus::Halt as i8, 304)                                                                              // | || [A.5] PS_S31    ||
    } else if let Some(r) = record {                                                                                 // | || [A.5] PS_S32    ||
        let code_ps = r.code.as_ref().map(|c| codes_proof_sheet(Some(c)));                                           // | || [A.5] PS_S33    ||
        let dar_ps = r.dar_ticket.as_ref().map(|t| dar_ticket_proof_sheet(Some(t)));                                 // | || [A.5] PS_S34    ||
        let bad_t5 = code_ps.is_some_and(|p| p.escalation_code == 101)                                               // | || [A.5] PS_S35    ||
            || dar_ps.is_some_and(|p| p.escalation_code == 101);                                                     // | || [A.5] PS_S36    ||
        if bad_t5 {                                                                                                  // | || [A.5] PS_S37    ||
            (LogMsgStatus::Halt as i8, 101)                                                                          // | || [A.5] PS_S38    ||
        } else if r.target.trim().is_empty() {                                                                       // | || [A.5] PS_S39    ||
            (LogMsgStatus::Rollback as i8, 301)                                                                      // | || [A.5] PS_S3A    ||
        } else if r.message.trim().is_empty() {                                                                      // | || [A.5] PS_S3B    ||
            (LogMsgStatus::Rollback as i8, 302)                                                                      // | || [A.5] PS_S3C    ||
        } else if code_ps.is_some_and(|p| p.earned_baton == 0)                                                       // | || [A.5] PS_S3D    ||
            || r.code.is_some_and(|c| c.level != r.level)                                                            // | || [A.5] PS_S3E    ||
            || dar_ps.is_some_and(|p| p.earned_baton == 0)                                                           // | || [A.5] PS_S3F    ||
        {                                                                                                            // | || [A.5] PS_S3G    ||
            (LogMsgStatus::Rollback as i8, 303)                                                                      // | || [A.5] PS_S3H    ||
        } else {                                                                                                     // | || [A.5] PS_S3I    ||
            (LogMsgStatus::Proceed as i8, 0)                                                                         // | || [A.5] PS_S3J    ||
        }                                                                                                            // | || [A.5] PS_S3K    ||
    } else {                                                                                                         // | || [A.5] PS_S3L    ||
        (LogMsgStatus::Await as i8, 0)                                                                               // | || [A.5] PS_S3M    ||
    };                                                                                                               // | || [A.5] PS_S3N    ||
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
    let escalation_code: u16 = if validity > 0 { 0 } else { esc_raw };                                               // | || [A.5] PS_ESC    ||
    let earned_baton: u32 = if validity > 0 && t4 >= 0 {                                                             // | || [A.5] PS_B0     ||
        (LOG_MSG_BATON_BIT << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                                    // ==| || [A.5] PS_B1     ||
    } else {                                                                                                         // | || [A.5] PS_B2     ||
        0                                                                                                            // | || [A.5] PS_B3     ||
    };                                                                                                               // | || [A.5] PS_BE     ||
    LogMsgProofSheet {                                                                                               // | || [A.5] PS_LIT    ||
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
// ||   : For Everyday Builders: Proves every diagnostic line and JSON record prints accurately without garbled text.   : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs 6 const calipers (`CODES_SEALED`, `DAR_TICKET_SEALED`), `log_escape_probe`,: || [A.6] INTERMED  ||
// ||   :   `log_msg_self_audit`, Signal Triad, DAR_MAP & 4-section tests verifying C.2 projection and C.4 commit.      : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-1C airlock certifying disjoint `0x04` baton, 20B POD,     : || [A.6] ENGINE    ||
// ||   :   and strict RFC 8259 control escaping ahead of Block 5 Sandwich telemetry emission.                          : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & Readiness : `log_msg_flight_card`, `execute_log_record`, readiness probes.   | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors   : Live Double-Rail / Tryte5 / DiagTag projectors + 4 T4 positions. | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Module Seal      : `LOG_MSG_MODULE_ID`, `LOG_MSG_SEALED` & Block 4 A.5 proof ref.   | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate      : `can_commit_log_card`, `commit_log_{ascii,json}` & contract.     | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rdKey: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.      | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Flight Card, Execution & Readiness Probes | Z=0 EXEC ]-------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `log_msg_triad_gate`, populates 20B `LogMsgFlightCard` & exposes readiness probes.     | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Sandwich Effect guarantees no telemetry line commits until Block 4 clears escaping & record fields. | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `log_msg_flight_card`, `execute_log_record`, `is_log_msg_ready` & `log_msg_status`.                 | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Flight Card & Audit-Gated Log Port ([MIN/REQ]) ]---------------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Execution & Readiness Handshake ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Populates a 20B stack [`LogMsgFlightCard`] from Block 4 `A.5` [`log_msg_proof_sheet`] (`1x`).
 *
 * # Arguments
 * - `record`: Optional reference to a [`StructuredLogRecord`] (`None` for standby card).
 *
 * # Returns
 * - 20-byte [`LogMsgFlightCard`] POD stamped with `rev = 5`, `baton_mask`, `dar_code`,
 *   `tryte5_trunk`, and Double-Rail `(macro_cpi, micro_si)` state.
 *
 * # Panics & Invariants
 * - Never panics; single-pass `1x` synthesis, `ALLOC_ZERO_HEAP`, `reserved == [0; 3]`.
 *
 * # Diagnostic & DAR Codes
 * - Clean -> `dar_code = 0`, `baton_mask = 0x04`; `None` -> `Tryte5 245` (`Await`).
 * - Faults stamp `301` (`[E-CORE-0301]`), `302` (`[E-CORE-0302]`), `303` (`[E-CORE-0303]`),
 *   `101` (`[E-CORE-0101]`), or `304` (`[E-CORE-0304]`).
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn log_msg_flight_card(record: Option<&StructuredLogRecord>) -> LogMsgFlightCard {                               // | || [C.1] FN_FC     ||
    let ps = log_msg_proof_sheet(record);                                                                            // | || [C.1] FC_PS     ||
    let ready = ps.earned_baton != 0;                                                                                // | || [C.1] FC_RDY    ||
    let dar_code = ps.escalation_code;                                                                               // | || [C.1] FC_DAR0   ||
    let (lvl, trunk, has_c, has_d, has_l) = match record {                                                           // | || [C.1] FC_UNP    ||
        Some(r) if ready => {                                                                                        // | || [C.1] FC_S1     ||
            let default_t5 = match r.level {                                                                         // | || [C.1] FC_S2     ||
                DiagLevel::Trace => Tryte5Trunk::Proceed.as_u8(),                                                    // | || [C.1] FC_S3     ||
                DiagLevel::Info => Tryte5Trunk::Await.as_u8(),                                                       // | || [C.1] FC_S4     ||
                DiagLevel::Warn | DiagLevel::Error => Tryte5Trunk::Rollback.as_u8(),                                 // | || [C.1] FC_S5     ||
            };                                                                                                       // | || [C.1] FC_S6     ||
            let t5 = r.code.map_or(default_t5, |c| c.tryte5_trunk);                                                  // | || [C.1] FC_S7     ||
            (                                                                                                        // | || [C.1] FC_S8     ||
                r.level as u8,                                                                                       // | || [C.1] FC_S9     ||
                t5,                                                                                                  // | || [C.1] FC_S10    ||
                u8::from(r.code.is_some()),                                                                          // | || [C.1] FC_S11    ||
                u8::from(r.dar_ticket.is_some()),                                                                    // | || [C.1] FC_S12    ||
                u8::from(r.line.is_some()),                                                                          // | || [C.1] FC_S13    ||
            )                                                                                                        // | || [C.1] FC_S14    ||
        }                                                                                                            // | || [C.1] FC_SE     ||
        None if ready => (0, Tryte5Trunk::Await.as_u8(), 0, 0, 0),                                                   // | || [C.1] FC_NONE   ||
        _ => {                                                                                                       // | || [C.1] FC_B0     ||
            let t5 = match dar_code {                                                                                // | || [C.1] FC_B1     ||
                304 => Tryte5Trunk::Halt.as_u8(),                                                                    // | || [C.1] FC_B2     ||
                101 => Tryte5Trunk::NullSentinel.as_u8(),                                                            // | || [C.1] FC_B3     ||
                301 => Tryte5Trunk::TrapBus.as_u8(),                                                                 // | || [C.1] FC_B4     ||
                302 => Tryte5Trunk::TrapBounds.as_u8(),                                                              // | || [C.1] FC_B5     ||
                _ => Tryte5Trunk::TrapParityCrc.as_u8(),                                                             // | || [C.1] FC_B6     ||
            };                                                                                                       // | || [C.1] FC_B7     ||
            (0, t5, 0, 0, 0)                                                                                         // | || [C.1] FC_B8     ||
        }                                                                                                            // | || [C.1] FC_BE     ||
    };                                                                                                               // | || [C.1] FC_UNPE   ||
    LogMsgFlightCard {                                                                                               // | || [C.1] FC_LIT    ||
        rev: LOG_MSG_REV,                                                                                            // | || [C.1] FC_REV    ||
        baton_mask: if ready { LOG_MSG_BATON_BIT } else { 0x00 },                                                    // | || [C.1] FC_BTN    ||
        dar_code,                                                                                                    // | || [C.1] FC_DAR    ||
        level_code: lvl,                                                                                             // | || [C.1] FC_LVL    ||
        tryte5_trunk: trunk,                                                                                         // | || [C.1] FC_TRK    ||
        has_code: has_c,                                                                                             // | || [C.1] FC_HC     ||
        has_dar: has_d,                                                                                              // | || [C.1] FC_HD     ||
        macro_cpi: ps.sec2_validate,                                                                                 // | || [C.1] FC_MC     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_MS     ||
        line_present: has_l,                                                                                         // | || [C.1] FC_LN     ||
        reserved: [0; 3],                                                                                            // | || [C.1] FC_PAD    ||
    }                                                                                                                // | || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Runs Block 4 [`log_msg_triad_gate`] and returns a validated [`StructuredLogRecord`] or status.
 *
 * # Arguments
 * - `record`: Owned [`StructuredLogRecord`] to validate before emission.
 *
 * # Returns
 * - `Ok(record)` when `log_msg_triad_gate` resolves to `Proceed` or `Await`.
 *
 * # Errors
 * - Returns `Err(LogMsgStatus::Rollback)` (`E-CORE-0301..0303`) or `Err(LogMsgStatus::Halt)`
 *   (`E-CORE-0101` / `E-CORE-0304`) if the log record fails validation.
 *
 * # Panics & Invariants
 * - Never panics; moves `record` cleanly with zero clone overhead.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0301..0303 | Tryte5 248/249/251]` (`Rollback`) | `[E-CORE-0101]`/`[E-CORE-0304]`
 *   (`Halt`).
 */                                                                                                                  // | || [C.1] DOC_EX    ||
pub fn execute_log_record(                                                                                           // | || [C.1] FN_EX1    ||
    record: StructuredLogRecord,                                                                                     // | || [C.1] FN_EX2    ||
) -> Result<StructuredLogRecord, LogMsgStatus> {                                                                     // | || [C.1] FN_EX3    ||
    match log_msg_triad_gate(Some(&record)) {                                                                        // | || [C.1] EX_M      ||
        LogMsgStatus::Proceed | LogMsgStatus::Await => Ok(record),                                                 // ==| || [C.1] EX_OK     ||
        fault => Err(fault),                                                                                         // | || [C.1] EX_ERR    ||
    }                                                                                                                // | || [C.1] EX_ME     ||
}                                                                                                                    // | || [C.1] FN_EXE    ||
/**
 * Returns `true` when `error::log_msg` passes [`log_msg_self_audit`] without panicking.
 *
 * # Arguments
 * - *None* (zero-argument Rung-1C readiness probe).
 *
 * # Returns
 * - `true` iff [`log_msg_self_audit`] returns `Ok(())`; `false` otherwise.
 *
 * # Panics & Invariants
 * - Never panics; non-destructive readiness check consumed by `src/error/mod.rs`.
 *
 * # Diagnostic & DAR Codes
 * - Returns `false` when `[E-CORE-0304 | Tryte5 243/0xF3 Halt]` trips.
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_log_msg_ready() -> bool {                                                                                  // | || [C.1] FN_RDY    ||
    log_msg_self_audit().is_ok()                                                                                     // | || [C.1] RDY_B     ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for lightweight Rung-1C telemetry probes.
 *
 * # Arguments
 * - *None* (zero-argument telemetry label probe).
 *
 * # Returns
 * - `"READY"` when [`is_log_msg_ready`] holds, otherwise `"UNAVAILABLE"`.
 *
 * # Panics & Invariants
 * - Never panics; returns a `'static` ASCII slice with zero heap allocation.
 *
 * # Diagnostic & DAR Codes
 * - Returns `"UNAVAILABLE"` when `[E-CORE-0304 | Tryte5 243/0xF3 Halt]` trips.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn log_msg_status() -> &'static str {                                                                            // | || [C.1] FN_STS    ||
    if is_log_msg_ready() { "READY" } else { "UNAVAILABLE" }                                                         // | || [C.1] STS_B     ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Live Double-Rail DAR Projectors | Z=0 PROJECT ]--------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `LogMsgFlightCard` onto 4 safe-stop exits, Double-Rail posture, Tryte5 & DAR tags.         | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe stopping guarantees malformed targets, messages, or DAR mismatches emit exact `0301..0304`.    | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Const projectors walk `Closing <-- Audit <-- Body` onto `CLEAR/THROW/TRIP`, `243..255` & tags.      | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Live DAR Projectors ([MIN/REQ]) ]------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits, Reverse-Walk Rails & Projection Functions ] - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Valid target + msg + matching code/DAR -> baton 0x04 & 20B Card green )             | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Unattached optional log record resting calmly at Tryte5 245 Await )                 | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Empty target 0301 / msg 0302 / drift 0303 -> Closing <-- Audit localization )       | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Invalid Tryte5 0101 or self-audit 0304 locks telemetry emission closed )            | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects a [`LogMsgFlightCard`] onto its Double-Rail `Macro CPI- : Micro -SI` posture string.
 *
 * # Arguments
 * - `card`: Reference to a [`LogMsgFlightCard`] synthesized by [`log_msg_flight_card`].
 *
 * # Returns
 * - `"TRIP:HALT"`, `"THROW:ROLLBACK"`, `"CLEAR:AWAIT"`, or `"CLEAR:PROCEED"`.
 *
 * # Panics & Invariants
 * - Never panics; pure `const fn`, `O(1)`, `ALLOC_ZERO_HEAP`.
 *
 * # Diagnostic & DAR Codes
 * - `"TRIP:HALT"` (`[E-CORE-0101]`/`[E-CORE-0304]`), `"THROW:ROLLBACK"` (`[E-CORE-0301..0303]`),
 *   `"CLEAR:AWAIT"` (`0:AWAIT`), `"CLEAR:PROCEED"` (`+1:PROCEED`).
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_log_rail_label(card: &LogMsgFlightCard) -> &'static str {                                       // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= (LogMsgStatus::Halt as i8) {                                          // | || [C.2] PRL_H     ||
        "TRIP:HALT"                                                                                                  // | || [C.2] PRL_HR    ||
    } else if card.micro_si == (LogMsgStatus::Rollback as i8) {                                                      // | || [C.2] PRL_R     ||
        "THROW:ROLLBACK"                                                                                             // | || [C.2] PRL_RR    ||
    } else if card.micro_si == (LogMsgStatus::Await as i8) {                                                         // | || [C.2] PRL_A     ||
        "CLEAR:AWAIT"                                                                                                // | || [C.2] PRL_AR    ||
    } else {                                                                                                         // | || [C.2] PRL_P     ||
        "CLEAR:PROCEED"                                                                                            // ==| || [C.2] PRL_PR    ||
    }                                                                                                                // | || [C.2] PRL_END   ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Projects a [`LogMsgFlightCard`] onto its guaranteed in-band Tryte5 sentinel (`243..=255`).
 *
 * # Arguments
 * - `card`: Reference to a [`LogMsgFlightCard`] synthesized by [`log_msg_flight_card`].
 *
 * # Returns
 * - In-band Track 0 Tryte5 sentinel byte (`243..=255`): `243` on macro trip, `card.tryte5_trunk`
 *   when valid, or `255` (`NullSentinel`) fallback.
 *
 * # Panics & Invariants
 * - Never panics; pure `const fn`, `O(1)`, `ALLOC_ZERO_HEAP`, output always in `243..=255`.
 *
 * # Diagnostic & DAR Codes
 * - Macro trip -> `243` (`[E-CORE-0304]`); corrupt byte -> `255` (`[E-CORE-0101]`).
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_log_tryte5(card: &LogMsgFlightCard) -> u8 {                                                     // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= 0 {                                                                                         // | || [C.2] PT5_MC    ||
        Tryte5Trunk::Halt.as_u8()                                                                                    // | || [C.2] PT5_MCR   ||
    } else if is_valid_tryte5_trunk(card.tryte5_trunk) {                                                             // | || [C.2] PT5_OK    ||
        card.tryte5_trunk                                                                                          // ==| || [C.2] PT5_OKR   ||
    } else {                                                                                                         // | || [C.2] PT5_FB    ||
        Tryte5Trunk::NullSentinel.as_u8()                                                                            // | || [C.2] PT5_FBR   ||
    }                                                                                                                // | || [C.2] PT5_END   ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
/**
 * Projects a [`LogMsgFlightCard`] onto its canonical module-level DAR diagnostic tag string.
 *
 * # Arguments
 * - `card`: Reference to a [`LogMsgFlightCard`] synthesized by [`log_msg_flight_card`].
 *
 * # Returns
 * - Static ASCII tag: `"E-CORE-0301"`..`"E-CORE-0304"`, `"E-CORE-0101"`, `"I-CORE-0300"`, or
 *   `"T-CORE-0300"`.
 *
 * # Panics & Invariants
 * - Never panics; pure `const fn`, `O(1)`, `ALLOC_ZERO_HEAP`.
 *
 * # Diagnostic & DAR Codes
 * - Maps `301..=304` -> `[E-CORE-0301..0304]`, `101` -> `[E-CORE-0101]`, clean -> `I/T-CORE-0300`.
 */                                                                                                                  // | || [C.2] DOC_PDT   ||
#[must_use]                                                                                                          // | || [C.2] MU_PDT    ||
pub const fn project_log_diag_tag(card: &LogMsgFlightCard) -> &'static str {                                         // | || [C.2] FN_PDT    ||
    if card.macro_cpi <= 0 || card.dar_code == 304 {                                                                 // | || [C.2] PDT_304   ||
        "E-CORE-0304"                                                                                                // | || [C.2] PDT_R4    ||
    } else {                                                                                                         // | || [C.2] PDT_M0    ||
        match card.dar_code {                                                                                        // | || [C.2] PDT_M     ||
            301 => "E-CORE-0301",                                                                                    // | || [C.2] PDT_301   ||
            302 => "E-CORE-0302",                                                                                    // | || [C.2] PDT_302   ||
            303 => "E-CORE-0303",                                                                                    // | || [C.2] PDT_303   ||
            101 => "E-CORE-0101",                                                                                    // | || [C.2] PDT_101   ||
            _ if card.micro_si == (LogMsgStatus::Await as i8) => "I-CORE-0300",                                      // | || [C.2] PDT_AW    ||
            _ => "T-CORE-0300",                                                                                    // ==| || [C.2] PDT_PR    ||
        }                                                                                                            // | || [C.2] PDT_ME    ||
    }                                                                                                                // | || [C.2] PDT_END   ||
}                                                                                                                    // | || [C.2] FN_PDTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Module Seal & Earned Rung-1C Baton | Z=0 RECORD ]-----------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `LOG_MSG_MODULE_ID` matching Block 1 `@id` and `LOG_MSG_SEALED` earned baton.             | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives `src/error/mod.rs` an O(1) compile-time baton (`LOG_MSG_SEALED == 1`) without re-climbing.    | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of `C.4` `[COMMIT]`.       | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Identity Constant & Earned Baton ([MIN/REQ]) ]---------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Module ID & Sealed Baton ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Canonical dot-separated module identity constant for `error::log_msg` matching Block 1 `@id`.
 *
 * # Value & Invariants
 * - Fixed ASCII path `"omnicode.track7.validator.omnicheck.error.log_msg"`, checked non-empty
 *   by [`can_commit_log_card`] and mounted in `error::ERROR_SUBMODULES[2]`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0004 | Tryte5 251/0xFB TrapParityCrc | NULL:HALT]`: submodule roster ID drift.
 */                                                                                                                  // | || [C.3] DOC_ID    ||
pub const LOG_MSG_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.error.log_msg";                             // | || [C.3] SEAL_ID   ||
/**
 * Earned compile-time joint baton certifying Block 1..5 closure for `error::log_msg` (`1`).
 *
 * # Value & Invariants
 * - Fixed at `1` (`u32`), checked statically in `src/error/mod.rs` Block 4 `A.1` (`O(1)` seal).
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0304 | Tryte5 243/0xF3 Halt | NULL:HALT]`: unsealed latch blocks commit gates.
 */                                                                                                                  // | || [C.3] DOC_SLD   ||
pub const LOG_MSG_SEALED: u32 = 1;                                                                                 // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Gate & @closing_contract | Z=0 COMMIT ]-----------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces the Commit Law via `can_commit_log_card` & `commit_log_{ascii,json}` + contract.           | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Blocks blank targets, blank messages, or mismatched DAR tickets before stdout/JSON emission.        | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_log_card` checks 20B POD pins in `const fn`; `commit_log_*` emits only on `Proceed`.    | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic Dual-Format Emitters ([STD]) ]--------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On / Rest Predicate & Atomic ASCII/JSON Commit Gates ] - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may commit a structured log record.
 *
 * # Arguments
 * - `card`: Reference to a [`LogMsgFlightCard`] to verify prior to stdout/JSON emission.
 *
 * # Returns
 * - `true` strictly when `LOG_MSG_SEALED == 1`, `card.rev == 5`, `card.baton_mask == 0x04`,
 *   `card.macro_cpi > 0`, `card.micro_si >= 0`, `card.dar_code == 0`, `card.reserved == [0; 3]`,
 *   and `card.tryte5_trunk` is in `243..=255`; `false` otherwise.
 *
 * # Panics & Invariants
 * - Never panics; pure `const fn`, `O(1)`, `ALLOC_ZERO_HEAP`.
 *
 * # Diagnostic & DAR Codes
 * - Returns `false` on `[E-CORE-0101]` or `[E-CORE-0301..0304]` cards.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_log_card(card: &LogMsgFlightCard) -> bool {                                                  // | || [C.4] FN_CAN    ||
    LOG_MSG_SEALED == 1                                                                                              // | || [C.4] CAN_SLD   ||
        && !LOG_MSG_MODULE_ID.is_empty()                                                                             // | || [C.4] CAN_ID    ||
        && card.rev == LOG_MSG_REV                                                                                   // | || [C.4] CAN_REV   ||
        && card.baton_mask == LOG_MSG_BATON_BIT                                                                      // | || [C.4] CAN_BTN   ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_MC    ||
        && card.micro_si >= (LogMsgStatus::Await as i8)                                                              // | || [C.4] CAN_MS    ||
        && card.dar_code == 0                                                                                        // | || [C.4] CAN_DAR   ||
        && card.reserved[0] == 0                                                                                     // | || [C.4] CAN_P0    ||
        && card.reserved[1] == 0                                                                                     // | || [C.4] CAN_P1    ||
        && card.reserved[2] == 0                                                                                     // | || [C.4] CAN_P2    ||
        && is_valid_tryte5_trunk(card.tryte5_trunk)                                                                // ==| || [C.4] CAN_T5    ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_log_card`] + record soundness before rendering plain ASCII.
 *
 * # Arguments
 * - `card`: Preflight [`LogMsgFlightCard`] returned by [`log_msg_flight_card`].
 * - `record`: Candidate [`StructuredLogRecord`] to render on approval.
 *
 * # Returns
 * - `Ok(String)` containing `record.format_ascii()` when both `card` and `record` pass.
 *
 * # Errors
 * - Returns `Err(project_log_diag_tag(card))` (`"E-CORE-0301"`..`"E-CORE-0304"` or
 *   `"E-CORE-0101"`) when the Flight Card or log record fails commit verification.
 *
 * # Panics & Invariants
 * - Never panics; refuses malformed records atomically before allocating output text.
 *
 * # Diagnostic & DAR Codes
 * - Refuses commit with `[E-CORE-0301..0304]` or `[E-CORE-0101]`.
 */                                                                                                                  // | || [C.4] DOC_CA    ||
pub fn commit_log_ascii(                                                                                             // | || [C.4] FN_CA1    ||
    card: &LogMsgFlightCard,                                                                                         // | || [C.4] FN_CA2    ||
    record: &StructuredLogRecord,                                                                                    // | || [C.4] FN_CA3    ||
) -> Result<String, &'static str> {                                                                                  // | || [C.4] FN_CA4    ||
    if !can_commit_log_card(card)                                                                                    // | || [C.4] CA_C1     ||
        || eval_log_record_status(Some(record)) != LogMsgStatus::Proceed                                             // | || [C.4] CA_C2     ||
    {                                                                                                                // | || [C.4] CA_CB     ||
        return Err(project_log_diag_tag(card));                                                                      // | || [C.4] CA_ERR    ||
    }                                                                                                                // | || [C.4] CA_CE     ||
    Ok(record.format_ascii())                                                                                      // ==| || [C.4] CA_OK     ||
}                                                                                                                    // | || [C.4] FN_CAE    ||
/**
 * Atomically verifies [`can_commit_log_card`] + record soundness before rendering compact JSON.
 *
 * # Arguments
 * - `card`: Preflight [`LogMsgFlightCard`] returned by [`log_msg_flight_card`].
 * - `record`: Candidate [`StructuredLogRecord`] to render on approval.
 *
 * # Returns
 * - `Ok(String)` containing `record.format_json()` when both `card` and `record` pass.
 *
 * # Errors
 * - Returns `Err(project_log_diag_tag(card))` (`"E-CORE-0301"`..`"E-CORE-0304"` or
 *   `"E-CORE-0101"`) when the Flight Card or log record fails commit verification.
 *
 * # Panics & Invariants
 * - Never panics; refuses malformed records atomically before allocating RFC 8259 JSON.
 *
 * # Diagnostic & DAR Codes
 * - Refuses commit with `[E-CORE-0301..0304]` or `[E-CORE-0101]`.
 */                                                                                                                  // | || [C.4] DOC_CJ    ||
pub fn commit_log_json(                                                                                              // | || [C.4] FN_CJ1    ||
    card: &LogMsgFlightCard,                                                                                         // | || [C.4] FN_CJ2    ||
    record: &StructuredLogRecord,                                                                                    // | || [C.4] FN_CJ3    ||
) -> Result<String, &'static str> {                                                                                  // | || [C.4] FN_CJ4    ||
    if !can_commit_log_card(card)                                                                                    // | || [C.4] CJ_C1     ||
        || eval_log_record_status(Some(record)) != LogMsgStatus::Proceed                                             // | || [C.4] CJ_C2     ||
    {                                                                                                                // | || [C.4] CJ_CB     ||
        return Err(project_log_diag_tag(card));                                                                      // | || [C.4] CJ_ERR    ||
    }                                                                                                                // | || [C.4] CJ_CE     ||
    Ok(record.format_json())                                                                                       // ==| || [C.4] CJ_OK     ||
}                                                                                                                    // | || [C.4] FN_CJE    ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL with E-CORE-0301..0304.     | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.lib | archetype=rust_closing_port | role=library_module                    | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=fn_exec | flight_card=true | readiness_probe=true | module_id=true                 | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                | || [C.4] CONTR_5   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Turns raw error records into calm, clean human lines and trustworthy JSON logs.        : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Pairs `StructuredLogRecord`, RFC 8259 escaping, 20B `LogMsgFlightCard`, live     : || [C.5] INTERMED  ||
// ||   :   C.2 projectors, and C.4 ASCII/JSON commit gates cleanly under `class=rust_closing.lib`.                     : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-1C (`0x04`) telemetry leaf chaining `CODES_SEALED` and    : || [C.5] ENGINE    ||
// ||   :   `DAR_TICKET_SEALED` in O(1), exporting `LOG_MSG_MODULE_ID`, `LOG_MSG_SEALED` & ALGO-02 V2 3rd key.          : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Valid target, message, code & DAR ticket emit clean ASCII/JSON (`0x04`).   : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Unattached optional log record rests calmly at Tryte5 245 without panic.   : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Blank target 0301 / msg 0302 / drift 0303 returns exact DAR code.          : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Invalid Tryte5 0101 or self-audit 0304 locks telemetry emission closed.    : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Jeremiah 41:3 (open:WEB) [C82.38[-00-+]]                                                 : || [C.5] 3RD_KEY   ||
// ||   :   "Ishmael also killed all the Jews who were with him, [to wit], with Gedaliah, at Mizpah, and                : || [C.5] 3RD_TXT   ||
// ||   :    the Chaldeans who were found there, the men of war."                                                       : || [C.5] 3RD_TXT+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
