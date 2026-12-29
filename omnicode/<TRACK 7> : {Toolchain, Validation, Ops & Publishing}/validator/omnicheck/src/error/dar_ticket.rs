// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 7 Rung 1B DAR Coordinates & Ticket| [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/error/dar_ticket.rs                                                      | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.error.dar_ticket                                             | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung 1B - DAR Localization Coordinates & 3-Tier Repair Tickets                           | || [M.2] LAYER     ||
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
// || | @role          Attach Block/Room/Z Coordinates & Tier1..Tier3 DAR Guidance to Diagnostics                       | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-1B DAR Ticket Leaf)                          | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(1) per DAR localization coordinate & repair-ticket construction                                | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=1 (Block 1) | IDEAL=3 Tiers | MAX=5 (Block 5)                               | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: error/mod.rs | below: error/codes.rs (0x01) | consumers: log_msg, core, cli              | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Zero upward imports (`std::fmt` + sealed Rung-1A `super::codes` only).                        | || [M.6] INVAR 2   ||
// || |                3. Block indices clamped to `1..=5` (`E-CORE-0201`) & Z-relief to `-1..=+1` (`E-CORE-0202`).     | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Isaiah 21:12                                                                                   : || [Z:-1] KJV (0)  ||
// ||   :   "The watchman said, The morning cometh, and also the night: if ye will enquire, enquire ye: return, come."  : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Romans 2:2                                                                                     : || [Z:-1] WEB (+1) ||
// ||   :   "We know that the judgment of God is according to truth against those who practice such things."            : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C74.65[-+0-+]] (Isaiah 21:12) | [C115.27[-0---]] (Romans 2:2) dual-witness coordinates        : || [Z:-1] ANCHOR   ||
// ||   : @principle     Honest DAR coordinates pinpoint the exact block and tier so inquiry leads back to truth        : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:83ce907dc96c8e5e02a6aade:eb4745a47015b8d2149aac72ee29451710bb68ae1c589ee9      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Pinpoints which block and room failed and clearly distinguishes safe automatic       : || [M.8] HUMAN     ||
// ||   :     formatting (`Tier 1`), deliberate code edits (`Tier 2`), and covenant witness locks (`Tier 3`).           : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Attaches `DiagCoord`, `DarRepairTier`, and `DarRepairTicket` to `CheckIssue`   : || [M.8] INTERMED  ||
// ||   :     with live C.2 DAR projectors and C.4 commit gates preventing malformed tickets from reaching logs.        : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Zero-dep Rung-1B (`0x02`) `<Detect, Assess, Recover>` payload leaf    : || [M.8] ENGINE    ||
// ||   :     chaining Rung-1A `CODES_SEALED` in O(1) with a 20B `#[repr(C)]` `DarTicketFlightCard` POD.                : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, bounded Rust ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.      : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | DAR Coords, Tiers & Ticket POD    | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Mod Doc | O.2 Firewall | O.3 Pins | O.4 Types & PODs | O.5 Model | O.6 Gate     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & DAR Ticket Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]----------------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Zero-dep Rung-1B DAR coordinate & repair-ticket ontology (`O.1..O.6`).            | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc       : Multi-line `/*! ... */` docs with DAR codes (`E-CORE-0201..0204`).  | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Downward Firewall    : Strictly `std::fmt` + Rung-1A `super::codes` imports only.          | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Immutable Coord Pins : Rev 5, `1..=5` blocks, `-1..=+1` Z-relief & `0x02` baton bit.       | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Types, PODs & Presets: `DiagCoord`, `DarRepairTier`, `DarRepairTicket`, 20B Card & codes.  | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Documentation & DAR Ticket Charter | Z=0 THRESHOLD ]--------------------------------------------+ || [O.1] CRATE_DOC ||
// || | DOC: WHAT - Documents `DiagCoord`, 3-tier repairability safety, and `E-CORE-0201..0204` DAR codes.              | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `omnicheck`'s DAR repair guidance crystal-clear across humans, `fmt`, and CPI-SI agents.      | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Uses Option A multi-line docstring window (`/*!` .. ` */` on rail) keeping `cargo doc` clean.       | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Option A Module Rustdoc ([MIN/REQ]) ]------------------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Inner Module Documentation & DAR Diagnostic Map ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * DAR localization coordinates (`Block`, `Room`, `Line`, `Col`, `Z`) and 3-tier repair tickets.
 *
 * ### For Everyday Builders & Non-Programmers
 * Shows the exact 5-Block chamber where a check tripped (`[B1:M.7]`, `[B2:O.6]`, `[B3:B.1]`) and
 * labels whether the formatter may fix it safely (`Tier 1`), whether deliberate code edits are
 * needed (`Tier 2`), or whether a covenant witness seal requires review (`Tier 3`).
 *
 * ### For Systems Programmers & CPI-SI DAR Agents
 * Stands as Rung `1B` (baton `0x02`, consuming `CODES_SEALED` `0x01` in O(1)) supplying structured
 * `<Detect, Assess, Recover>` payloads attached to `core::CheckIssue` and `StructuredLogRecord`.
 *
 * ### Module Diagnostic & DAR Codes
 * - `[E-CORE-0201 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Block index outside `1..=5`.
 * - `[E-CORE-0202 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Z-relief zone outside `-1..=+1`.
 * - `[E-CORE-0203 | Tryte5 244/0xF4 Rollback   | -1:ROLLBACK]`: Empty `action_hint` in ticket.
 * - `[E-CORE-0204 | Tryte5 243/0xF3 Halt       | NULL:HALT]`: `dar_ticket_self_audit` tripwire.
 */                                                                                                                  // | || [O.1] MOD_DOC   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Downward-Only Import Firewall | Z=0 FIREWALL ]---------------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits strictly `std::fmt` and sealed Rung-1A peer `super::codes` symbols.                          | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Preserves strict downward DAG (`codes 0x01 -> dar_ticket 0x02`) with zero upward imports.           | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - All `use` declarations stay confined inside `O.2.1` with zero leakage into later blocks.            | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard Format & Rung-1A Code Imports ([MIN/REQ]) ]----------------------------------------------- | || [O.2.1] CORE_FW ||
// || | - - [ Group O.2.1.a: Std Display & Sealed Rung-1A Bindings ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
use std::fmt;                                                                                                        // | || [O.2] USE_FMT   ||
use super::codes::{                                                                                                  // | || [O.2] USE_C1    ||
    CODES_BATON_BIT, CODES_SEALED, OmniDiagCode, Tryte5Trunk, codes_proof_sheet,                                     // | || [O.2] USE_C2    ||
    codes_static_proof, is_valid_tryte5_trunk,                                                                       // | || [O.2] USE_C3    ||
};                                                                                                                 // ==| || [O.2] USE_CE    ||
#[cfg(test)]                                                                                                         // | || [O.2] USE_CT1   ||
use super::codes::DiagDomain;                                                                                        // | || [O.2] USE_CT2   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Block-Range, Z-Relief & Baton Pins | Z=0 PINS ]----------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, 5-Block bounds (`1..=5`), Z-relief bounds (`-1..=+1`) & Rung-1B baton bit (`0x02`).    | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates magic block/Z numbers across coordinate guards and Block 4 static assertions.            | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Checked statically in Block 4 `A.1` alongside `CODES_SEALED == 1`.                                  | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Interface Revision, Coordinate Corridors & Baton Mask ([MIN/REQ]) ]-------------------------------- | || [O.3.1] ABI_PIN ||
// || | - - [ Group O.3.1.a: Rev 5, Block 1..=5, Z -1..=+1 & Baton 0x02 ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
/**
 * Interface revision pin for `error::dar_ticket` (`Rev 5`).
 *
 * # Value & Invariants
 * - Fixed at `5` (`u32`), checked compile-time in Block 4 `A.1` and stamped onto every
 *   [`DarTicketFlightCard::rev`] before Block 5 `C.4` [`can_commit_dar_card`] allows commit.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0204 | Tryte5 243/0xF3 Halt | NULL:HALT]`: stamped rev mismatch or self-audit trip.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const DAR_TICKET_REV: u32 = 5;                                                                                 // ==| || [PIN] REV=5     ||
/**
 * Inclusive lower bound of OmniCode's 5-Block lifecycle index (`1` = Metadata Block).
 *
 * # Value & Invariants
 * - Fixed at `1` (`u8`); `0` is an unlocalized/invalid block index rejected by
 *   `is_valid_block_index` and `eval_dar_ticket_status`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0201 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: block index `0` rejected.
 */                                                                                                                  // | || [O.3] DOC_BMIN  ||
pub const BLOCK_INDEX_MIN: u8 = 1;                                                                                   // | || [PIN] BLK_MIN   ||
/**
 * Inclusive upper bound of OmniCode's 5-Block lifecycle index (`5` = Closing Block).
 *
 * # Value & Invariants
 * - Fixed at `5` (`u8`); strictly pairs with [`BLOCK_INDEX_MIN`] (`1..=5`) in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0201 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: block index `> 5` rejected.
 */                                                                                                                  // | || [O.3] DOC_BMAX  ||
pub const BLOCK_INDEX_MAX: u8 = 5;                                                                                   // | || [PIN] BLK_MAX   ||
/**
 * Inclusive minimum Option A Z-relief depth (`-1` = recessed sanctuary).
 *
 * # Value & Invariants
 * - Fixed at `-1` (`i8`); checked statically against [`Z_ZONE_MAX`] (`-1..=+1`) in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0202 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Z-relief `< -1` rejected.
 */                                                                                                                  // | || [O.3] DOC_ZMIN  ||
pub const Z_ZONE_MIN: i8 = -1;                                                                                       // | || [PIN] Z_MIN     ||
/**
 * Inclusive maximum Option A Z-relief depth (`+1` = outer vault hull).
 *
 * # Value & Invariants
 * - Fixed at `+1` (`i8`); strictly bounds balanced-ternary Z-relief (`-1`, `0`, `+1`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0202 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Z-relief `> +1` rejected.
 */                                                                                                                  // | || [O.3] DOC_ZMAX  ||
pub const Z_ZONE_MAX: i8 = 1;                                                                                        // | || [PIN] Z_MAX     ||
/**
 * Earned child baton bit assigned to `error::dar_ticket` inside `src/error/mod.rs` (`0x02`).
 *
 * # Value & Invariants
 * - Fixed at `0x02` (`u32`), strictly disjoint from [`CODES_BATON_BIT`] (`0x01`) and
 *   `LOG_MSG_BATON_BIT` (`0x04`); stamped only when [`dar_ticket_proof_sheet`] clears `>= 0`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0204 | Tryte5 243/0xF3 Halt | NULL:HALT]`: baton bit collision or audit trip.
 */                                                                                                                  // | || [O.3] DOC_BTN   ||
pub const DAR_TICKET_BATON_BIT: u32 = 0x02;                                                                          // | || [PIN] BATON=02  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Coordinate, Repair Tier, Ticket, Status & 20B Flight Card POD | Z=0 ONTOLOGY ]-------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `DiagCoord`, `DarRepairTier`, `DarRepairTicket`, 20B `DarTicketFlightCard` & DAR presets.   | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Unifies human-readable room tags (`[B1:M.7]`) with machine-readable 20B PODs & Tier1..3 safety.     | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `O.4.1` defines public structs/enums; `O.4.2` declares `DIAG_DAR_*` (`E-CORE-0201..0204`) codes.    | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Coordinates, Safety Tiers, Tickets & 20B Flight Card POD ([MIN/REQ]) ]----------------------------- | || [O.4.1] TYPES   ||
// || | - - [ Group O.4.1.a: DiagCoord, DarRepairTier & DarRepairTicket ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
/**
 * Pinpointed OmniCode structural coordinate inside a validated file.
 *
 * Combines 5-Block index (`1..=5`), chamber/room tag (`"M.7"`, `"O.6"`, `"B.1.1"`, `"C.4"`),
 * 1-based line/column coordinates, and Z-relief depth (`-1`, `0`, `+1`).
 *
 * # Fields
 * - `block`: Optional 5-Block index (`1..=5`).
 * - `room`: Optional chamber/room label (e.g. `"M.7"`, `"O.6"`, `"C.4"`).
 * - `line`: Optional 1-based source line number.
 * - `col`: Optional 1-based source column number.
 * - `z_zone`: Optional Option A Z-relief depth (`-1`, `0`, `+1`).
 *
 * # Invariants
 * - `block`, when `Some(b)`, must satisfy `BLOCK_INDEX_MIN <= b <= BLOCK_INDEX_MAX` (`1..=5`).
 * - `z_zone`, when `Some(z)`, must satisfy `Z_ZONE_MIN <= z <= Z_ZONE_MAX` (`-1..=+1`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0201 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: invalid `block` (`0` or `> 5`).
 * - `[E-CORE-0202 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: invalid `z_zone` (`< -1` or `> 1`).
 */                                                                                                                  // | || [O.4] DOC_CRD   ||
#[derive(Debug, Clone, PartialEq, Eq, Default)]                                                                      // | || [O.4] CRD_DRV   ||
pub struct DiagCoord {                                                                                               // | || [O.4] CRD_DEF   ||
    /**
     * OmniCode 5-Block index (`Some(1..=5)` when localized to a specific block).
     */                                                                                                              // | || [O.4] CRD_F1    ||
    pub block: Option<u8>,                                                                                           // | || [O.4] CRD_BLK   ||
    /**
     * Optional chamber or room tag (e.g. `"M.7"`, `"O.6"`, `"B.1.1"`, `"A.5"`, `"C.4"`).
     */                                                                                                              // | || [O.4] CRD_F2    ||
    pub room: Option<String>,                                                                                        // | || [O.4] CRD_RM    ||
    /**
     * Optional 1-based source line number within the audited file.
     */                                                                                                              // | || [O.4] CRD_F3    ||
    pub line: Option<usize>,                                                                                         // | || [O.4] CRD_LN    ||
    /**
     * Optional 1-based source column number within the audited line.
     */                                                                                                              // | || [O.4] CRD_F4    ||
    pub col: Option<usize>,                                                                                          // | || [O.4] CRD_COL   ||
    /**
     * Optional Z-relief depth (`+1` outer hull, `0` active floor, `-1` recessed sanctuary).
     */                                                                                                              // | || [O.4] CRD_F5    ||
    pub z_zone: Option<i8>,                                                                                          // | || [O.4] CRD_Z     ||
}                                                                                                                    // | || [O.4] CRD_END   ||
/**
 * Three-tier DAR repairability safety classification aligned with `omnicheck fmt`.
 *
 * # Variants
 * - `Tier1Mechanical (1)`: Safe mechanical formatting eligible for `omnicheck fmt --write`.
 * - `Tier2Semantic (2)`: Structural or semantic code issue requiring deliberate edit.
 * - `Tier3CovenantLocked (3)`: Covenant-locked witness (`@scripture_*`, ALGO-02 seal) or ASCII.
 *
 * # ABI & Memory Layout
 * `#[repr(u8)]` single-byte POD (`1` byte, alignment `1`); strictly `Copy` and `ALLOC_ZERO_HEAP`.
 *
 * # Invariants
 * - Strictly ordered `Tier1Mechanical < Tier2Semantic < Tier3CovenantLocked`.
 * - Only `Tier1Mechanical` returns `true` from `is_auto_writable()`; Tiers 2 and 3 never mutate.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0203 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: missing repair hint for any tier.
 * - `[E-CORE-0204 | Tryte5 243/0xF3 Halt | NULL:HALT]`: self-audit detects auto-write drift.
 */                                                                                                                  // | || [O.4] DOC_TR    ||
#[repr(u8)]                                                                                                          // | || [O.4] TR_REPR   ||
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]                                                  // | || [O.4] TR_DRV    ||
pub enum DarRepairTier {                                                                                             // | || [O.4] TR_DEF    ||
    /**
     * Tier 1 (`1`): Safe mechanical formatting/alignment eligible for `omnicheck fmt --write`.
     *
     * Default syndrome trunk: `Tryte5Trunk::TrapBounds` (`249` / `0xF9`).
     */                                                                                                              // | || [O.4] TR_D1     ||
    Tier1Mechanical = 1,                                                                                             // | || [T1] MECH       ||
    /**
     * Tier 2 (`2`): Structural or semantic code/contract issue requiring deliberate edit.
     *
     * Default syndrome trunk: `Tryte5Trunk::Rollback` (`244` / `0xF4`).
     */                                                                                                              // | || [O.4] TR_D2     ||
    Tier2Semantic = 2,                                                                                               // | || [T2] SEMANTIC   ||
    /**
     * Tier 3 (`3`): Covenant-locked witness (`@scripture_*`, ALGO-02 seal) or non-ASCII lock.
     *
     * Never auto-mutated; default syndrome trunk: `Tryte5Trunk::TrapParityCrc` (`251` / `0xFB`).
     */                                                                                                              // | || [O.4] TR_D3     ||
    Tier3CovenantLocked = 3,                                                                                         // | || [T3] COVENANT   ||
}                                                                                                                    // | || [O.4] TR_END    ||
/**
 * Actionable DAR `<Detect, Assess, Recover>` ticket attached to a structured diagnostic.
 *
 * # Fields
 * - `code`: Hierarchical [`OmniDiagCode`] carrying severity, domain, subcode, and Tryte5 trunk.
 * - `coord`: Pinpointed [`DiagCoord`] inside the audited 5-Block file.
 * - `tier`: Repair safety tier ([`DarRepairTier`]) gating mechanical vs manual vs locked recovery.
 * - `action_hint`: Non-empty plain-ASCII recovery guidance for humans or CPI-SI agents.
 * - `verify_cmd`: Optional exact CLI command verifying recovery after repair.
 *
 * # Invariants
 * - `code.is_valid()` must hold (`Tryte5 243..=255`, `subcode 1..=9999`).
 * - `coord.block` (if `Some`) is `1..=5`, `coord.z_zone` (if `Some`) is `-1..=+1`, and
 *   `action_hint.trim()` is non-empty before [`commit_dar_ticket`] admits the ticket.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0101 | Tryte5 255/0xFF NullSentinel | NULL:HALT]` / `[E-CORE-0102 | Tryte5 249]`
 * - `[E-CORE-0201 | Tryte5 249]`, `[E-CORE-0202 | Tryte5 249]`, `[E-CORE-0203 | Tryte5 244]`
 */                                                                                                                  // | || [O.4] DOC_TKT   ||
#[derive(Debug, Clone, PartialEq, Eq)]                                                                               // | || [O.4] TKT_DRV   ||
pub struct DarRepairTicket {                                                                                         // | || [O.4] TKT_DEF   ||
    /**
     * Hierarchical diagnostic code and Track 0 Tryte5 sentinel trunk.
     */                                                                                                              // | || [O.4] TKT_F1    ||
    pub code: OmniDiagCode,                                                                                          // | || [O.4] TKT_CD    ||
    /**
     * Pinpointed 5-Block structural coordinate inside the audited file.
     */                                                                                                              // | || [O.4] TKT_F2    ||
    pub coord: DiagCoord,                                                                                            // | || [O.4] TKT_CR    ||
    /**
     * Safety tier governing mechanical vs semantic vs covenant-locked recovery.
     */                                                                                                              // | || [O.4] TKT_F3    ||
    pub tier: DarRepairTier,                                                                                         // | || [O.4] TKT_TR    ||
    /**
     * Concise plain-ASCII recovery guidance for humans or CPI-SI agents (must be non-empty).
     */                                                                                                              // | || [O.4] TKT_F4    ||
    pub action_hint: String,                                                                                         // | || [O.4] TKT_HNT   ||
    /**
     * Optional exact CLI verification command to confirm recovery after repair.
     */                                                                                                              // | || [O.4] TKT_F5    ||
    pub verify_cmd: Option<String>,                                                                                  // | || [O.4] TKT_CMD   ||
}                                                                                                                    // | || [O.4] TKT_END   ||
// || | - - [ Group O.4.1.b: DarTicketStatus & 20B `DarTicketFlightCard` POD ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.b   ||
/**
 * Quad-state T4 outcome governing `error::dar_ticket` validation and Flight Card synthesis.
 *
 * # Variants
 * - `Proceed (+1)`: Code, coordinate bounds, and non-empty hint all verified.
 * - `Await (0)`: Optional ticket absent (`None`), holding cleanly in compatible mode.
 * - `Rollback (-1)`: Recoverable bad block, Z-zone, subcode, or empty hint fault.
 * - `Halt (-2)`: Fail-closed invalid Tryte5 `< 243` or self-audit tripwire.
 *
 * # ABI & Memory Layout
 * `#[repr(i8)]` signed 1-byte POD matching Track 0 T4 weights (`+1`, `0`, `-1`, `-2`).
 *
 * # Invariants
 * - Strictly monotone: `Proceed > Await > Rollback > Halt`; only `>= 0` earns `0x02` baton.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0201 | Tryte5 249]`, `[E-CORE-0202 | Tryte5 249]`, `[E-CORE-0203 | Tryte5 244]`
 * - `[E-CORE-0101 | Tryte5 255/0xFF NullSentinel]`, `[E-CORE-0204 | Tryte5 243/0xF3 Halt]`
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum DarTicketStatus {                                                                                           // | || [O.4] ST_DEF    ||
    /**
     * Nominal `+1:PROCEED`: code, coordinate bounds, and non-empty hint all verified.
     */                                                                                                              // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /**
     * Balanced `0:AWAIT`: no DAR ticket attached (compatible uncoded finding).
     */                                                                                                              // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /**
     * Recoverable `-1:ROLLBACK`: bad block (`0201`), Z-zone (`0202`), or empty hint (`0203`).
     */                                                                                                              // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /**
     * Fail-closed `NULL:HALT` (`-2`): invalid Tryte5 `< 243` (`0101`) or self-audit (`0204`).
     */                                                                                                              // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/**
 * Fixed 20-byte `#[repr(C)]` zero-padding Flight Card POD emitted by Block 5 `C.1`.
 *
 * # Fields
 * - `rev`, `baton_mask`, `dar_code`: Revision (`5`), Rung-1B baton (`0x02`/`0`), and fault ID.
 * - `block_num`, `tier_id`, `tryte5_trunk`, `z_zone`: Localized block, tier, Tryte5 & Z depth.
 * - `macro_cpi`, `micro_si`, `auto_writable`, `reserved`: Dual-rail clarity, write flag & pad.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact `20` bytes, alignment `4`, zero implicit padding (pinned in Block 4 `A.1`).
 *
 * # Invariants
 * - `baton_mask == DAR_TICKET_BATON_BIT` iff `macro_cpi > 0 && micro_si >= 0 && reserved == 0`.
 * - `tryte5_trunk` always holds an in-band Track 0 sentinel byte (`243..=255`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0101 | Tryte5 255]`, `[E-CORE-0102 | Tryte5 249]` (upstream `codes` faults)
 * - `[E-CORE-0201..0204 | Tryte5 249/244/243]` (gated in Block 5 `C.4` [`can_commit_dar_card`])
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct DarTicketFlightCard {                                                                                     // | || [O.4] FC_DEF    ||
    /**
     * Interface revision stamped by preflight (`DAR_TICKET_REV == 5`).
     */                                                                                                              // | || [O.4] FC_F1     ||
    pub rev: u32,                                                                                                    // | || [POD] REV       ||
    /**
     * Earned child baton bit (`0x02` when `>= 0:AWAIT`, `0x00` on fault).
     */                                                                                                              // | || [O.4] FC_F2     ||
    pub baton_mask: u32,                                                                                             // | || [POD] BATON     ||
    /**
     * Numeric DAR fault indicator (`0` clean, `201..=204` or `101`/`102`).
     */                                                                                                              // | || [O.4] FC_F3     ||
    pub dar_code: u32,                                                                                               // | || [POD] DAR_CODE  ||
    /**
     * Localized block number (`1..=5`, or `0` when unlocalized / faulted).
     */                                                                                                              // | || [O.4] FC_F4     ||
    pub block_num: u8,                                                                                               // | || [POD] BLOCK     ||
    /**
     * Repair safety tier discriminant (`1..=3`, or `0` on `None`).
     */                                                                                                              // | || [O.4] FC_F5     ||
    pub tier_id: u8,                                                                                                 // | || [POD] TIER      ||
    /**
     * Guaranteed in-band Track 0 Tryte5 sentinel octet (`243..=255`).
     */                                                                                                              // | || [O.4] FC_F6     ||
    pub tryte5_trunk: u8,                                                                                            // | || [POD] TRYTE5    ||
    /**
     * Localized Z-relief depth (`-1`, `0`, or `+1`).
     */                                                                                                              // | || [O.4] FC_F7     ||
    pub z_zone: i8,                                                                                                  // | || [POD] Z_ZONE    ||
    /**
     * Macro `CPI-` ground clarity (`+1` self-audit clear, `-2` tripwire).
     */                                                                                                              // | || [O.4] FC_F8     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /**
     * Micro `-SI` ticket validation verdict (`+1`, `0`, `-1`, `-2`).
     */                                                                                                              // | || [O.4] FC_F9     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /**
     * Mechanical auto-write flag (`1` strictly on clean `Tier1Mechanical`, else `0`).
     */                                                                                                              // | || [O.4] FC_F10    ||
    pub auto_writable: u8,                                                                                           // | || [POD] AUTO_WR   ||
    /**
     * Explicit zero alignment pad byte locking exact 20-byte ABI size (`0`).
     */                                                                                                              // | || [O.4] FC_F11    ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Rung-1B Proof Sheet POD synthesized in Block 4 `A.5`.
 *
 * Interlocks downward on Rung-1A [`codes_proof_sheet`] so any bad diagnostic code short-circuits
 * fail-fast (`earned_baton == 0`) with its upstream subcode (`101`/`102`/`103`), while local
 * coordinate or hint faults stamp `201..=204`.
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
 * - `earned_baton == DAR_TICKET_BATON_BIT` iff `validity > 0 && t4_verdict >= 0 && reserved == 0`.
 * - `t4_verdict == min(sec1_verify, sec2_validate, sec3_triad, sec4_emerge)`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0101..0103 | Tryte5 255/249/243]` (propagated from Rung 1A [`codes_proof_sheet`])
 * - `[E-CORE-0201..0204 | Tryte5 249/244/243]` (local coordinate, hint, or self-audit faults)
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct DarTicketProofSheet {                                                                                     // | || [O.4] PS_DEF    ||
    /**
     * Earned Rung-1B baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
     */                                                                                                              // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /**
     * Four-bit pass mask across `A.1..A.4` (`0x000F` when all 4 sections hold).
     */                                                                                                              // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /**
     * Zero when clean, else DAR subcode (`101`/`102`/`103` or `201..=204`).
     */                                                                                                              // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /**
     * Section 1 (`A.1` static seals and calipers) T4 verdict (`+1` or `-2`).
     */                                                                                                              // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /**
     * Section 2 (`A.2` self-audit coord gate) T4 verdict (`+1` or `-2`).
     */                                                                                                              // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /**
     * Section 3 (`A.3` ticket and lower-baton check) T4 verdict (`+1`, `0`, `-1`, `-2`).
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
// || | ---[ O.4.2: Canonical Rung-1B DAR Ticket Diagnostic Code Presets ([STD]) ]------------------------------------- | || [O.4.2] PRESETS ||
// || | - - [ Group O.4.2.a: Coordinate & Ticket Validation Code Re-Exports ] - - - - - - - - - - - - - - - - - - - - - | || [GRP] O.4.2.a   ||
pub use super::codes::{                                                                                              // | || [O.4] D200_U0   ||
    DIAG_DAR_BAD_BLOCK, DIAG_DAR_BAD_ZZONE, DIAG_DAR_EMPTY_HINT, DIAG_DAR_SELF_AUDIT,                                // | || [O.4] D200_U1   ||
};                                                                                                                 // ==| || [O.4] D200_UE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Marks exact file location and safe repair tier so nobody breaks a sealed witness.      : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Pairs `DiagCoord` (`1..=5`, `-1..=+1`) and 3-tier `DarRepairTier` with 20B       : || [O.5] INTERMED  ||
// ||   :   `DarTicketFlightCard` PODs and canonical `E-CORE-0201..0204` presets ahead of Block 3 constructors.         : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-1B (`0x02`) intake anchoring downward `super::codes`      : || [O.5] ENGINE    ||
// ||   :   dependency (`CODES_SEALED`) and C-ABI Flight Card geometry cleanly inside Static Hemisphere X.              : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | repr_c=true | zero_unsafe=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=5 | groups=6                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Coordinate Guards & Ticket Builders       | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Coord Guards | [B.2] Tier & Ticket | [B.3] Status Eval | [B.4] WHY/Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]-----+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] Coord Guards  : `is_valid_block_index`, `is_valid_z_zone` & `DiagCoord` methods.   | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Tier & Ticket : `DarRepairTier` helpers & `DarRepairTicket` constructors.          | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Status Eval   : `eval_dar_ticket_status` classifying tickets into T4 verdicts.     | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY   : Pure Y-Space protocol boundary free of tests or CLI formatting.    | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Coordinate Bounds Predicates & DiagCoord Formatting | Z=0 INVARIANT GUARD ]-------------------+ || [B.1] COORD     ||
// || | DOC: WHAT - Validates 5-Block (`1..=5`) and Z-relief (`-1..=+1`) bounds and formats `[B<n>:<room>]` tags.       | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Rejecting out-of-range block or Z coordinates prevents corrupted room tags from entering logs.      | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - `is_valid_block_index` & `is_valid_z_zone` are pure `const fn`; `format_block_room` drops bad ids.  | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Coordinate Predicates & DiagCoord Builders ([MIN/REQ]) ]------------------------------------------- | || [B.1.1] CRD_FNS ||
// || | - - [ Group B.1.1.a: Const Bounds & Bracketed Room Formatter ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
/**
 * Returns `true` when `block` falls inside OmniCode's canonical 5-Block range (`1..=5`).
 *
 * # Arguments
 * - `block`: Candidate 1-based block index (`0..=255`).
 *
 * # Returns
 * - `true` iff `1 <= block <= 5`; `false` for `0` or `> 5`.
 *
 * # Panics & Invariants
 * - Never panics; pure `const fn`, `O(1)`, `ALLOC_ZERO_HEAP`.
 *
 * # Diagnostic & DAR Codes
 * - Out-of-range values (`0` or `> 5`) map to `[E-CORE-0201 | Tryte5 249/0xF9 TrapBounds]`.
 */                                                                                                                  // | || [B.1] DOC_VBLK  ||
#[must_use]                                                                                                          // | || [B.1] MU_VBLK   ||
pub const fn is_valid_block_index(block: u8) -> bool {                                                               // | || [B.1] FN_VBLK   ||
    block >= BLOCK_INDEX_MIN && block <= BLOCK_INDEX_MAX                                                           // ==| || [B.1] VBLK_RET  ||
}                                                                                                                    // | || [B.1] FN_VBLKE  ||
/**
 * Returns `true` when `z_zone` lies inside Option A's 3-plane Z-relief range (`-1..=+1`).
 *
 * # Arguments
 * - `z_zone`: Candidate signed Z-relief plane (`-128..=127`).
 *
 * # Returns
 * - `true` iff `-1 <= z_zone <= +1`; `false` otherwise.
 *
 * # Panics & Invariants
 * - Never panics; pure `const fn`, `O(1)`, `ALLOC_ZERO_HEAP`.
 *
 * # Diagnostic & DAR Codes
 * - Out-of-range values (`< -1` or `> +1`) map to `[E-CORE-0202 | Tryte5 249/0xF9 TrapBounds]`.
 */                                                                                                                  // | || [B.1] DOC_VZ    ||
#[must_use]                                                                                                          // | || [B.1] MU_VZ     ||
pub const fn is_valid_z_zone(z_zone: i8) -> bool {                                                                   // | || [B.1] FN_VZ     ||
    z_zone >= Z_ZONE_MIN && z_zone <= Z_ZONE_MAX                                                                   // ==| || [B.1] VZ_RET    ||
}                                                                                                                    // | || [B.1] FN_VZE    ||
impl DiagCoord {                                                                                                     // | || [B.1] IMPL_CRD  ||
    /**
     * Constructs a minimal coordinate pinned strictly to a 1-based line number.
     *
     * # Arguments
     * - `line`: 1-based source line number inside the audited file.
     *
     * # Returns
     * - [`DiagCoord`] with `line: Some(line)` and all other optional slots set to `None`.
     *
     * # Panics & Invariants
     * - Never panics; `O(1)`, `ALLOC_ZERO_HEAP`, always satisfies [`Self::is_sound`].
     *
     * # Diagnostic & DAR Codes
     * - Clean global-line coordinate; avoids `[E-CORE-0201]` and `[E-CORE-0202]`.
     */                                                                                                              // | || [B.1] DOC_ATL   ||
    #[must_use]                                                                                                      // | || [B.1] MU_ATL    ||
    pub fn at_line(line: usize) -> Self {                                                                            // | || [B.1] FN_ATL    ||
        Self {                                                                                                       // | || [B.1] ATL_LIT   ||
            line: Some(line),                                                                                        // | || [B.1] ATL_LN    ||
            ..Self::default()                                                                                        // | || [B.1] ATL_DEF   ||
        }                                                                                                            // | || [B.1] ATL_END   ||
    }                                                                                                                // | || [B.1] FN_ATLE   ||
    /**
     * Constructs a localized coordinate anchored to `(block, room, line, z_zone)`.
     *
     * # Arguments
     * - `block`: 1-based block index (`1..=5` for soundness).
     * - `room`: Chamber/room tag such as `"M.7"`, `"O.6"`, or `"B.1.1"` (`impl Into<String>`).
     * - `line`: Optional 1-based source line number.
     * - `z_zone`: Optional Option A Z-relief depth (`-1`, `0`, or `+1`).
     *
     * # Returns
     * - Newly constructed [`DiagCoord`] with `col: None`.
     *
     * # Panics & Invariants
     * - Never panics; total builder (`block`/`z_zone` validated downstream by [`Self::is_sound`]).
     *
     * # Diagnostic & DAR Codes
     * - Invalid `block` triggers `[E-CORE-0201 | 249]`; invalid `z_zone` triggers
     *   `[E-CORE-0202 | 249]`.
     */                                                                                                              // | || [B.1] DOC_IBR   ||
    #[must_use]                                                                                                      // | || [B.1] MU_IBR    ||
    pub fn in_block_room(                                                                                            // | || [B.1] FN_IBR1   ||
        block: u8,                                                                                                   // | || [B.1] FN_IBR2   ||
        room: impl Into<String>,                                                                                     // | || [B.1] FN_IBR3   ||
        line: Option<usize>,                                                                                         // | || [B.1] FN_IBR4   ||
        z_zone: Option<i8>,                                                                                          // | || [B.1] FN_IBR5   ||
    ) -> Self {                                                                                                      // | || [B.1] FN_IBR6   ||
        Self {                                                                                                       // | || [B.1] IBR_LIT   ||
            block: Some(block),                                                                                      // | || [B.1] IBR_B     ||
            room: Some(room.into()),                                                                                 // | || [B.1] IBR_R     ||
            line,                                                                                                    // | || [B.1] IBR_L     ||
            col: None,                                                                                               // | || [B.1] IBR_C     ||
            z_zone,                                                                                                  // | || [B.1] IBR_Z     ||
        }                                                                                                            // | || [B.1] IBR_END   ||
    }                                                                                                                // | || [B.1] FN_IBRE   ||
    /**
     * Returns `true` when any populated `block` (`1..=5`) and `z_zone` (`-1..=+1`) are in range.
     *
     * # Arguments
     * - `&self`: Reference to [`DiagCoord`] to verify.
     *
     * # Returns
     * - `true` iff `block` is `None` or in `1..=5`, AND `z_zone` is `None` or in `-1..=+1`.
     *
     * # Panics & Invariants
     * - Never panics; pure `const fn`, `O(1)`, `ALLOC_ZERO_HEAP`.
     *
     * # Diagnostic & DAR Codes
     * - Returns `false` on `[E-CORE-0201 | 249]` (bad block) or `[E-CORE-0202 | 249]` (bad Z).
     */                                                                                                              // | || [B.1] DOC_SND   ||
    #[must_use]                                                                                                      // | || [B.1] MU_SND    ||
    pub const fn is_sound(&self) -> bool {                                                                           // | || [B.1] FN_SND    ||
        let blk_ok = match self.block {                                                                              // | || [B.1] SND_B1    ||
            Some(b) => is_valid_block_index(b),                                                                      // | || [B.1] SND_B2    ||
            None => true,                                                                                            // | || [B.1] SND_B3    ||
        };                                                                                                           // | || [B.1] SND_BE    ||
        let z_ok = match self.z_zone {                                                                               // | || [B.1] SND_Z1    ||
            Some(z) => is_valid_z_zone(z),                                                                           // | || [B.1] SND_Z2    ||
            None => true,                                                                                            // | || [B.1] SND_Z3    ||
        };                                                                                                           // | || [B.1] SND_ZE    ||
        blk_ok && z_ok                                                                                             // ==| || [B.1] SND_RET   ||
    }                                                                                                                // | || [B.1] FN_SNDE   ||
    /**
     * Formats a compact bracketed location tag (e.g. `"[B1:M.7]"` or `"[B3]"`).
     *
     * Silently returns `None` when `block` is out of `1..=5` (`E-CORE-0201`) so invalid block
     * numbers never leak into formatted ASCII or JSON logs.
     *
     * # Arguments
     * - `&self`: Reference to [`DiagCoord`] to render.
     *
     * # Returns
     * - `Some(String)` containing `"[B<n>:<room>]"`, `"[B<n>]"`, or `"[<room>]"`; `None` when
     *   unlocalized or when `block` falls outside `1..=5`.
     *
     * # Panics & Invariants
     * - Never panics; filters out-of-range block indices fail-closed before formatting.
     *
     * # Diagnostic & DAR Codes
     * - Drops invalid block numbers (`[E-CORE-0201 | Tryte5 249/0xF9 TrapBounds]`).
     */                                                                                                              // | || [B.1] DOC_FBR   ||
    #[must_use]                                                                                                      // | || [B.1] MU_FBR    ||
    pub fn format_block_room(&self) -> Option<String> {                                                              // | || [B.1] FN_FBR    ||
        match (self.block, self.room.as_deref()) {                                                                   // | || [B.1] FBR_M     ||
            (Some(b), Some(r)) if is_valid_block_index(b) => Some(format!("[B{b}:{r}]")),                            // | || [B.1] FBR_BR    ||
            (Some(b), None) if is_valid_block_index(b) => Some(format!("[B{b}]")),                                   // | || [B.1] FBR_B     ||
            (None, Some(r)) => Some(format!("[{r}]")),                                                               // | || [B.1] FBR_R     ||
            _ => None,                                                                                               // | || [B.1] FBR_NONE  ||
        }                                                                                                            // | || [B.1] FBR_ME    ||
    }                                                                                                                // | || [B.1] FN_FBRE   ||
}                                                                                                                    // | || [B.1] IMPL_CRDE ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Repair Safety Tier Helpers & Ticket Constructors | Z=0 BUILDERS ]---------------------------+ || [B.2] BUILDERS  ||
// || | DOC: WHAT - Implements `DarRepairTier` labels/auto-write guards and `DarRepairTicket` constructors.             | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Tier 1 mechanical repairs sharply separated from Tier 2 edits and Tier 3 covenant locks.      | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Exposes `as_str`, `allows_auto_write`, `default_trunk`, `new`, `mechanical`, `semantic`, `covenant`.| || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Tier Predicates & Tiered DAR Ticket Constructors ([MIN/REQ]) ]------------------------------------- | || [B.2.1] TKT_FNS ||
// || | - - [ Group B.2.1.a: DarRepairTier Display/Safety & DarRepairTicket Builders ] - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
impl DarRepairTier {                                                                                                 // | || [B.2] IMPL_TR   ||
    /**
     * Returns the canonical ASCII tier label (`"Tier1:Mechanical"`, etc.).
     *
     * # Arguments
     * - `self`: [`DarRepairTier`] safety tier variant.
     *
     * # Returns
     * - Static ASCII label: `"Tier1:Mechanical"`, `"Tier2:Semantic"`, or `"Tier3:CovenantLocked"`.
     *
     * # Panics & Invariants
     * - Never panics; pure `const fn`, `O(1)`, `ALLOC_ZERO_HEAP`.
     *
     * # Diagnostic & DAR Codes
     * - Emitted by Rung-1C `StructuredLogRecord::format_json` and `format_ascii_with_hint`.
     */                                                                                                              // | || [B.2] DOC_STR   ||
    #[must_use]                                                                                                      // | || [B.2] MU_STR    ||
    pub const fn as_str(self) -> &'static str {                                                                      // | || [B.2] FN_STR    ||
        match self {                                                                                                 // | || [B.2] STR_M     ||
            Self::Tier1Mechanical => "Tier1:Mechanical",                                                             // | || [B.2] STR_1     ||
            Self::Tier2Semantic => "Tier2:Semantic",                                                                 // | || [B.2] STR_2     ||
            Self::Tier3CovenantLocked => "Tier3:CovenantLocked",                                                     // | || [B.2] STR_3     ||
        }                                                                                                            // | || [B.2] STR_ME    ||
    }                                                                                                                // | || [B.2] FN_STRE   ||
    /**
     * Returns `true` strictly for `Tier1Mechanical` (safe for `omnicheck fmt --write`).
     *
     * Always returns `false` for `Tier2Semantic` and `Tier3CovenantLocked`.
     *
     * # Arguments
     * - `self`: [`DarRepairTier`] safety tier variant.
     *
     * # Returns
     * - `true` iff `self == DarRepairTier::Tier1Mechanical`; `false` otherwise.
     *
     * # Panics & Invariants
     * - Never panics; pure `const fn`, `O(1)`, protects covenant witnesses from auto-mutation.
     *
     * # Diagnostic & DAR Codes
     * - Audited inside [`dar_ticket_self_audit`] (`[E-CORE-0204 | Tryte5 243/0xF3 Halt]`).
     */                                                                                                              // | || [B.2] DOC_AW    ||
    #[must_use]                                                                                                      // | || [B.2] MU_AW     ||
    pub const fn allows_auto_write(self) -> bool {                                                                   // | || [B.2] FN_AW     ||
        matches!(self, Self::Tier1Mechanical)                                                                      // ==| || [B.2] AW_RET    ||
    }                                                                                                                // | || [B.2] FN_AWE    ||
    /**
     * Returns the default Track 0 [`Tryte5Trunk`] syndrome associated with this repair tier.
     *
     * # Arguments
     * - `self`: [`DarRepairTier`] safety tier variant.
     *
     * # Returns
     * - `TrapBounds` (`Tier1`), `Rollback` (`Tier2`), or `TrapParityCrc` (`Tier3`).
     *
     * # Panics & Invariants
     * - Never panics; pure `const fn`, `O(1)`, always returns a recoverable `Tryte5Trunk`.
     *
     * # Diagnostic & DAR Codes
     * - Aligns Tier 1..3 defaults with `[E-CORE-0201..0204 | Tryte5 243..=251]`.
     */                                                                                                              // | || [B.2] DOC_DTR   ||
    #[must_use]                                                                                                      // | || [B.2] MU_DTR    ||
    pub const fn default_trunk(self) -> Tryte5Trunk {                                                                // | || [B.2] FN_DTR    ||
        match self {                                                                                                 // | || [B.2] DTR_M     ||
            Self::Tier1Mechanical => Tryte5Trunk::TrapBounds,                                                        // | || [B.2] DTR_1     ||
            Self::Tier2Semantic => Tryte5Trunk::Rollback,                                                            // | || [B.2] DTR_2     ||
            Self::Tier3CovenantLocked => Tryte5Trunk::TrapParityCrc,                                                 // | || [B.2] DTR_3     ||
        }                                                                                                            // | || [B.2] DTR_ME    ||
    }                                                                                                                // | || [B.2] FN_DTRE   ||
}                                                                                                                    // | || [B.2] IMPL_TRE  ||
impl fmt::Display for DarRepairTier {                                                                                // | || [B.2] IMPL_DSP  ||
    /**
     * Formats the tier label via [`DarRepairTier::as_str`].
     *
     * # Arguments
     * - `&self`: Reference to [`DarRepairTier`].
     * - `f`: Mutable [`fmt::Formatter`] sink receiving the static tier string.
     *
     * # Returns
     * - `Ok(())` on successful write; `Err(fmt::Error)` if the formatter rejects output.
     *
     * # Errors
     * - Propagates `fmt::Error` from `f.write_str`.
     *
     * # Panics & Invariants
     * - Never panics; `ALLOC_ZERO_HEAP`, delegates to [`DarRepairTier::as_str`].
     *
     * # Diagnostic & DAR Codes
     * - Used by [`commit_dar_ticket`] summaries (`[E-CORE-0201..0204]`).
     */                                                                                                              // | || [B.2] DOC_DSP   ||
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {                                                       // | || [B.2] FN_DSP    ||
        f.write_str(self.as_str())                                                                                   // | || [B.2] DSP_RET   ||
    }                                                                                                                // | || [B.2] FN_DSPE   ||
}                                                                                                                    // | || [B.2] IMPL_DSPE ||
impl DarRepairTicket {                                                                                               // | || [B.2] IMPL_TKT  ||
    /**
     * Constructs a new [`DarRepairTicket`] with explicit tier, hint, and optional verify command.
     *
     * # Arguments
     * - `code`: Structured 6-byte [`OmniDiagCode`].
     * - `coord`: Pinpointed 5-Block [`DiagCoord`].
     * - `tier`: Repairability safety tier ([`DarRepairTier`]).
     * - `action_hint`: Non-empty plain-ASCII recovery guidance (`impl Into<String>`).
     * - `verify_cmd`: Optional CLI command confirming recovery after editing.
     *
     * # Returns
     * - Newly constructed [`DarRepairTicket`].
     *
     * # Panics & Invariants
     * - Never panics; total builder (bounds/hint validated by [`eval_dar_ticket_status`]).
     *
     * # Diagnostic & DAR Codes
     * - Downstream validation maps faults to `[E-CORE-0101]`, `[E-CORE-0102]`, and
     *   `[E-CORE-0201..0203]`.
     */                                                                                                              // | || [B.2] DOC_NEW   ||
    #[must_use]                                                                                                      // | || [B.2] MU_NEW    ||
    pub fn new(                                                                                                      // | || [B.2] FN_NEW1   ||
        code: OmniDiagCode,                                                                                          // | || [B.2] FN_NEW2   ||
        coord: DiagCoord,                                                                                            // | || [B.2] FN_NEW3   ||
        tier: DarRepairTier,                                                                                         // | || [B.2] FN_NEW4   ||
        action_hint: impl Into<String>,                                                                              // | || [B.2] FN_NEW5   ||
        verify_cmd: Option<String>,                                                                                  // | || [B.2] FN_NEW6   ||
    ) -> Self {                                                                                                      // | || [B.2] FN_NEW7   ||
        Self {                                                                                                       // | || [B.2] NEW_LIT   ||
            code,                                                                                                    // | || [B.2] NEW_CD    ||
            coord,                                                                                                   // | || [B.2] NEW_CR    ||
            tier,                                                                                                    // | || [B.2] NEW_TR    ||
            action_hint: action_hint.into(),                                                                         // | || [B.2] NEW_HNT   ||
            verify_cmd,                                                                                              // | || [B.2] NEW_CMD   ||
        }                                                                                                            // | || [B.2] NEW_END   ||
    }                                                                                                                // | || [B.2] FN_NEWE   ||
    /**
     * Convenience builder for a `Tier1Mechanical` ticket eligible for `omnicheck fmt --write`.
     *
     * # Arguments
     * - `code`: Structured [`OmniDiagCode`].
     * - `coord`: Pinpointed [`DiagCoord`].
     * - `action_hint`: Plain-ASCII mechanical repair instruction (`impl Into<String>`).
     *
     * # Returns
     * - [`DarRepairTicket`] pinned to `DarRepairTier::Tier1Mechanical` with `verify_cmd: None`.
     *
     * # Panics & Invariants
     * - Never panics; delegates directly to [`Self::new`].
     *
     * # Diagnostic & DAR Codes
     * - Validated against `[E-CORE-0101]` and `[E-CORE-0201..0203]`.
     */                                                                                                              // | || [B.2] DOC_MCH   ||
    #[must_use]                                                                                                      // | || [B.2] MU_MCH    ||
    pub fn mechanical(                                                                                               // | || [B.2] FN_MCH1   ||
        code: OmniDiagCode,                                                                                          // | || [B.2] FN_MCH2   ||
        coord: DiagCoord,                                                                                            // | || [B.2] FN_MCH3   ||
        action_hint: impl Into<String>,                                                                              // | || [B.2] FN_MCH4   ||
    ) -> Self {                                                                                                      // | || [B.2] FN_MCH5   ||
        Self::new(code, coord, DarRepairTier::Tier1Mechanical, action_hint, None)                                    // | || [B.2] MCH_RET   ||
    }                                                                                                                // | || [B.2] FN_MCHE   ||
    /**
     * Convenience builder for a `Tier2Semantic` ticket requiring human or CPI-SI code edits.
     *
     * # Arguments
     * - `code`: Structured [`OmniDiagCode`].
     * - `coord`: Pinpointed [`DiagCoord`].
     * - `action_hint`: Plain-ASCII semantic repair guidance (`impl Into<String>`).
     * - `verify_cmd`: Optional CLI verification command after repair.
     *
     * # Returns
     * - [`DarRepairTicket`] pinned to `DarRepairTier::Tier2Semantic`.
     *
     * # Panics & Invariants
     * - Never panics; delegates directly to [`Self::new`] (`allows_auto_write() == false`).
     *
     * # Diagnostic & DAR Codes
     * - Validated against `[E-CORE-0101]` and `[E-CORE-0201..0203]`.
     */                                                                                                              // | || [B.2] DOC_SEM   ||
    #[must_use]                                                                                                      // | || [B.2] MU_SEM    ||
    pub fn semantic(                                                                                                 // | || [B.2] FN_SEM1   ||
        code: OmniDiagCode,                                                                                          // | || [B.2] FN_SEM2   ||
        coord: DiagCoord,                                                                                            // | || [B.2] FN_SEM3   ||
        action_hint: impl Into<String>,                                                                              // | || [B.2] FN_SEM4   ||
        verify_cmd: Option<String>,                                                                                  // | || [B.2] FN_SEM5   ||
    ) -> Self {                                                                                                      // | || [B.2] FN_SEM6   ||
        Self::new(code, coord, DarRepairTier::Tier2Semantic, action_hint, verify_cmd)                                // | || [B.2] SEM_RET   ||
    }                                                                                                                // | || [B.2] FN_SEME   ||
    /**
     * Convenience builder for a `Tier3CovenantLocked` ticket blocking automatic mutation.
     *
     * # Arguments
     * - `code`: Structured [`OmniDiagCode`].
     * - `coord`: Pinpointed [`DiagCoord`].
     * - `action_hint`: Plain-ASCII manual verification/remint guidance (`impl Into<String>`).
     *
     * # Returns
     * - [`DarRepairTicket`] pinned to `DarRepairTier::Tier3CovenantLocked` (`verify_cmd: None`).
     *
     * # Panics & Invariants
     * - Never panics; delegates directly to [`Self::new`] (`allows_auto_write() == false`).
     *
     * # Diagnostic & DAR Codes
     * - Protects Block 1 scripture-seal / ALGO-02 V2 seals; validated under `[E-CORE-0201..0203]`.
     */                                                                                                              // | || [B.2] DOC_COV   ||
    #[must_use]                                                                                                      // | || [B.2] MU_COV    ||
    pub fn covenant_locked(                                                                                          // | || [B.2] FN_COV1   ||
        code: OmniDiagCode,                                                                                          // | || [B.2] FN_COV2   ||
        coord: DiagCoord,                                                                                            // | || [B.2] FN_COV3   ||
        action_hint: impl Into<String>,                                                                              // | || [B.2] FN_COV4   ||
    ) -> Self {                                                                                                      // | || [B.2] FN_COV5   ||
        Self::new(code, coord, DarRepairTier::Tier3CovenantLocked, action_hint, None)                                // | || [B.2] COV_RET   ||
    }                                                                                                                // | || [B.2] FN_COVE   ||
    /**
     * Constructs a localized 5-Block framework [`DarRepairTicket`] pinned to `[B<block>:<room>]`.
     *
     * Maps Rung-6 Block `1..=5` verifiers (`metadata`, `opening`, `body`, `audit`, `closing`)
     * onto uniform `[B1:M.7]`, `[B2:O.6]`, `[B3:B.4]`, `[B4:A.6]`, and `[B5:C.4]` room
     * coordinates paired with [`DarRepairTier`] safety bounds and plain-ASCII recovery guidance.
     *
     * # Arguments
     * - `code`: Structured [`OmniDiagCode`] (`E-META-*` .. `E-CLOS-*`).
     * - `block`: 1-based OmniCode block number (`1..=5`).
     * - `room`: Chamber/room tag (`"M.1"`, `"O.6"`, `"B.4"`, `"A.6"`, `"C.4"`, etc.).
     * - `line`: Optional 1-based source line coordinate.
     * - `z_zone`: Optional Option A Z-relief depth (`-1`, `0`, or `+1`).
     * - `tier`: [`DarRepairTier`] safety classification.
     * - `action_hint`: Plain-ASCII recovery guidance (`impl Into<String>`).
     *
     * # Returns
     * - Localized [`DarRepairTicket`] with `coord = DiagCoord::in_block_room(...)`.
     *
     * # Panics & Invariants
     * - Never panics; total builder (`block`/`z_zone`/`action_hint` checked downstream).
     *
     * # Diagnostic & DAR Codes
     * - Invalid `block` (`0` or `> 5`): `[E-CORE-0201 | Tryte5 249/0xF9 TrapBounds]`.
     * - Invalid `z_zone` (`< -1` or `> +1`): `[E-CORE-0202 | Tryte5 249/0xF9 TrapBounds]`.
     * - Empty `action_hint`: `[E-CORE-0203 | Tryte5 244/0xF4 Rollback]`.
     */                                                                                                              // | || [B.2] DOC_FRM   ||
    #[must_use]                                                                                                      // | || [B.2] MU_FRM    ||
    pub fn for_framework_room(                                                                                       // | || [B.2] FN_FRM1   ||
        code: OmniDiagCode,                                                                                          // | || [B.2] FN_FRM2   ||
        block: u8,                                                                                                   // | || [B.2] FN_FRM3   ||
        room: &str,                                                                                                  // | || [B.2] FN_FRM4   ||
        line: Option<usize>,                                                                                         // | || [B.2] FN_FRM5   ||
        z_zone: Option<i8>,                                                                                          // | || [B.2] FN_FRM6   ||
        tier: DarRepairTier,                                                                                         // | || [B.2] FN_FRM7   ||
        action_hint: impl Into<String>,                                                                              // | || [B.2] FN_FRM8   ||
    ) -> Self {                                                                                                      // | || [B.2] FN_FRM9   ||
        let coord = DiagCoord::in_block_room(block, room, line, z_zone);                                             // | || [B.2] FRM_CRD   ||
        Self::new(code, coord, tier, action_hint, None)                                                            // ==| || [B.2] FRM_RET   ||
    }                                                                                                                // | || [B.2] FN_FRME   ||
}                                                                                                                    // | || [B.2] IMPL_TKTE ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Quad-State DAR Ticket Evaluator | Z=0 PROTOCOL SURFACE ]---------------------------------+ || [B.3] DISPATCH  ||
// || | DOC: WHAT - Evaluates `Option<&DarRepairTicket>` into `Proceed`, `Await`, `Rollback`, or `Halt`.                | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Ensures tickets carrying out-of-band Tryte5, bad block/Z coords, or empty hints never commit.       | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Checks Tryte5 first (`Halt`), then subcode/block/Z/hint (`Rollback`), `None` (`Await`), else `Ok`.  | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Quad-State Ticket Soundness Evaluator ([STD]) ]---------------------------------------------------- | || [B.3.1] EVAL_FN ||
// || | - - [ Group B.3.1.a: Code, Coordinate & Action-Hint Validator ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
/**
 * Evaluates an optional [`DarRepairTicket`] into its quad-state [`DarTicketStatus`].
 *
 * # Arguments
 * - `ticket`: Optional reference to a [`DarRepairTicket`] (`None` for unattached slot).
 *
 * # Returns
 * - `DarTicketStatus::Await` (`None`), `DarTicketStatus::Halt` (Tryte5 `< 243`),
 *   `DarTicketStatus::Rollback` (bad subcode, block, Z-zone, or blank hint), or `Proceed`.
 *
 * # Panics & Invariants
 * - Never panics; pure non-allocating check (`O(L)` hint trim), inspects Tryte5 first.
 *
 * # Diagnostic & DAR Codes
 * - `None` -> `DarTicketStatus::Await` (`0:AWAIT`).
 * - `code.tryte5_trunk < 243` -> `Halt` (`[E-CORE-0101 | Tryte5 255/0xFF NullSentinel]`).
 * - Bad `subcode`, `block` (`[E-CORE-0201]`), `z_zone` (`[E-CORE-0202]`), or empty `action_hint`
 *   (`[E-CORE-0203]`) -> `DarTicketStatus::Rollback`.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub fn eval_dar_ticket_status(ticket: Option<&DarRepairTicket>) -> DarTicketStatus {                                 // | || [B.3] FN_EV     ||
    let Some(t) = ticket else {                                                                                      // | || [B.3] EV_NONE   ||
        return DarTicketStatus::Await;                                                                               // | || [B.3] EV_AW     ||
    };                                                                                                               // | || [B.3] EV_NE     ||
    if !is_valid_tryte5_trunk(t.code.tryte5_trunk) {                                                                 // | || [B.3] EV_T5     ||
        return DarTicketStatus::Halt;                                                                                // | || [B.3] EV_HL     ||
    }                                                                                                                // | || [B.3] EV_T5E    ||
    if !t.code.is_valid() || !t.coord.is_sound() || t.action_hint.trim().is_empty() {                                // | || [B.3] EV_CHK    ||
        return DarTicketStatus::Rollback;                                                                            // | || [B.3] EV_RB     ||
    }                                                                                                                // | || [B.3] EV_CE     ||
    DarTicketStatus::Proceed                                                                                       // ==| || [B.3] EV_OK     ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Keeps location tags and Tier 1..3 safety rules tidy and easy to trust.                 : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Separates pure coordinate predicates, tiered ticket builders, and quad-state     : || [B.4] INTERMED  ||
// ||   :   `eval_dar_ticket_status` cleanly before Block 4 self-audit and Block 5 Flight Card commit gates.            : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep, zero-unsafe `rust_body.lib` enforcing strict downward DAG     : || [B.4] ENGINE    ||
// ||   :   over Rung-1A `super::codes` with `no_leak=true` separation ahead of Block 4 calipers.                       : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | archetype=operational | subsystems=3 | zero_deps=true                    : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri | schema_tier=standard                         : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ subsections=3 | groups=3                                                                      : || [B.4] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | DAR Ticket 4x4 Bench    | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & DAR Ticket 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]------------------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.lib : Rung-1B DAR coordinate & repair-ticket 4x4 proof bench, Triad & Proof Sheet.         | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 7 compile-time assertions pinning Rev 5, `CODES_SEALED`, bounds & PODs.      | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `dar_coord_bounds_probe` & `dar_ticket_self_audit` proving fault inversion.  | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `dar_ticket_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP` pointers.   | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Unit Suite  : 4-section `#[cfg(test)]` suite covering tiers, C.2 projectors & C.4 commit.  | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `dar_ticket_proof_sheet` (16B POD, 1x eval, Rung-1A interlock).   | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`domain=toolchain`, `AUDIT-->CLOSING`).| || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED | 0:AWAIT (None) | -1:ROLLBACK (E-CORE-0201..0203) | NULL:HALT (E-CORE-0101/0204).     | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (6 Compile-Time DAR Calipers) | Z=0 CALIBERS ]------------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks 6 compile-time assertions for Rev 5, O(1) `CODES_SEALED`, block/Z ranges & 20B POD size.      | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Certifies Rung-1A `codes` seal in O(1) and prevents coordinate/layout drift before compilation.     | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluated by `rustc` with zero runtime overhead prior to Block 5 execution.                         | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Baton, Coordinate Corridor & Layout Calipers ([MIN/REQ]) ]---------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Six Compile-Time DAR Ticket Invariants ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(DAR_TICKET_REV == 5 && DAR_TICKET_BATON_BIT == 0x02);                                        // ==| || [A.1] REV_PIN   ||
const _: () = assert!(CODES_SEALED == 1 && (CODES_BATON_BIT & DAR_TICKET_BATON_BIT) == 0);                         // ==| || [A.1] UP_BATON  ||
const _: () = assert!(BLOCK_INDEX_MIN == 1 && BLOCK_INDEX_MAX == 5);                                               // ==| || [A.1] BLK_PIN   ||
const _: () = assert!(Z_ZONE_MIN == -1 && Z_ZONE_MAX == 1);                                                        // ==| || [A.1] Z_PIN     ||
const _: () = assert!(core::mem::size_of::<DarTicketFlightCard>() == 20);                                          // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<DarTicketProofSheet>() == 16);                                          // ==| || [A.1] PS_SIZE   ||
const _: () = assert!(                                                                                               // | || [A.1] T4_OPEN   ||
    (DarTicketStatus::Proceed as i8) == 1 && (DarTicketStatus::Await as i8) == 0                                     // | || [A.1] T4_POS    ||
        && (DarTicketStatus::Rollback as i8) == -1 && (DarTicketStatus::Halt as i8) == -2                            // | || [A.1] T4_NEG    ||
);                                                                                                                 // ==| || [A.1] T4_PIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive DAR Bounds & Self-Audit) | Z=0 RUNTIME PROBE ]------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Runs `dar_coord_bounds_probe` and `dar_ticket_self_audit` across nominal and hostile coordinates.   | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves block `0`/`6` and Z `-2`/`+2` invert cleanly to `Rollback` instead of formatting garbage.    | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive pure checks invoked by `dar_ticket_triad_gate` and `error::mod::error_self_audit`.  | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Stack Coordinate Probe & DAR Ticket Self-Audit ([MIN/REQ]) ]--------------------------------------- | || [A.2.1] PROBES  ||
// || | - - [ Group A.2.1.a: Block/Z Corridor Probe & Ticket Formatting Self-Audit ] - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * Verifies `(block, z_zone)` bounds without allocation, returning [`DarTicketStatus`].
 *
 * # Arguments
 * - `block`: Candidate 1-based OmniCode 5-Block index (`0..=255`).
 * - `z_zone`: Candidate Option A Z-relief depth (`-128..=127`).
 *
 * # Returns
 * - `DarTicketStatus::Rollback` if `block` is outside `1..=5` or `z_zone` is outside `-1..=+1`;
 *   otherwise `DarTicketStatus::Proceed`.
 *
 * # Panics & Invariants
 * - Never panics; pure `const fn`, `O(1)`, `ALLOC_ZERO_HEAP`.
 *
 * # Diagnostic & DAR Codes
 * - `block` outside `1..=5` -> `Rollback` (`[E-CORE-0201 | Tryte5 249/0xF9 TrapBounds]`).
 * - `z_zone` outside `-1..=+1` -> `Rollback` (`[E-CORE-0202 | Tryte5 249/0xF9 TrapBounds]`).
 */                                                                                                                  // | || [A.2] DOC_BP    ||
#[must_use]                                                                                                          // | || [A.2] MU_BP     ||
pub const fn dar_coord_bounds_probe(block: u8, z_zone: i8) -> DarTicketStatus {                                      // | || [A.2] FN_BP     ||
    if !is_valid_block_index(block) || !is_valid_z_zone(z_zone) {                                                    // | || [A.2] BP_CHK    ||
        return DarTicketStatus::Rollback;                                                                            // | || [A.2] BP_RB     ||
    }                                                                                                                // | || [A.2] BP_CE     ||
    DarTicketStatus::Proceed                                                                                       // ==| || [A.2] BP_OK     ||
}                                                                                                                    // | || [A.2] FN_BPE    ||
/**
 * Executes non-destructive Rung-1B self-audit across coordinate bounds, tiers & room formatting.
 *
 * # Arguments
 * - *None* (zero-argument Rung-1B self-audit).
 *
 * # Returns
 * - `Ok(())` when `1..=5` block guards, `-1..=+1` Z bounds, tier auto-write quarantine, and
 *   `[B1:M.7]` / `[B1:M.1]` formatting all hold.
 *
 * # Errors
 * - Returns `Err("[E-CORE-0204] error::dar_ticket self-audit failed: ...")` (`Tryte5 243/0xF3`)
 *   if block range, Z-zone bounds, tier auto-write safety, or room formatting drift.
 *
 * # Panics & Invariants
 * - Never panics; non-destructive, zero filesystem I/O.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0204 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Rung-1B coordinate or tier audit trip.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn dar_ticket_self_audit() -> Result<(), &'static str> {                                                         // | || [A.2] SELF      ||
    let coord = DiagCoord::in_block_room(1, "M.7", Some(42), Some(-1));                                              // | || [A.2] SA_CRD    ||
    let fw_tkt = DarRepairTicket::for_framework_room(                                                                // | || [A.2] SA_FW0    ||
        super::codes::DIAG_META_BANNER_MISSING, 1, "M.1", Some(1), Some(1),                                          // | || [A.2] SA_FW1    ||
        DarRepairTier::Tier2Semantic, "Add BLOCK 1: METADATA banner",                                                // | || [A.2] SA_FW2    ||
    );                                                                                                               // | || [A.2] SA_FWE    ||
    if !is_valid_block_index(1)                                                                                      // | || [A.2] SA_C1     ||
        || !is_valid_block_index(5)                                                                                  // | || [A.2] SA_C2     ||
        || is_valid_block_index(0)                                                                                   // | || [A.2] SA_C3     ||
        || is_valid_block_index(6)                                                                                   // | || [A.2] SA_C4     ||
        || dar_coord_bounds_probe(1, -1) != DarTicketStatus::Proceed                                                 // | || [A.2] SA_C5     ||
        || dar_coord_bounds_probe(0, 0) != DarTicketStatus::Rollback                                                 // | || [A.2] SA_C6     ||
        || dar_coord_bounds_probe(2, 2) != DarTicketStatus::Rollback                                                 // | || [A.2] SA_C7     ||
        || !DarRepairTier::Tier1Mechanical.allows_auto_write()                                                       // | || [A.2] SA_C8     ||
        || DarRepairTier::Tier3CovenantLocked.allows_auto_write()                                                    // | || [A.2] SA_C9     ||
        || coord.format_block_room().as_deref() != Some("[B1:M.7]")                                                  // | || [A.2] SA_C10    ||
        || fw_tkt.coord.format_block_room().as_deref() != Some("[B1:M.1]")                                           // | || [A.2] SA_C11    ||
        || eval_dar_ticket_status(Some(&fw_tkt)) != DarTicketStatus::Proceed                                         // | || [A.2] SA_C12    ||
    {                                                                                                                // | || [A.2] SA_CB     ||
        return Err("[E-CORE-0204] error::dar_ticket self-audit failed: coord contract drifted");                     // | || [A.2] SA_ERR    ||
    }                                                                                                                // | || [A.2] SA_CE     ||
    Ok(())                                                                                                         // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Assertions, Signal Triad & DAR Map | AUDIT --> CLOSING ]----------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `dar_ticket_triad_gate` (`Catch`/`Throw`/`Tripwire`) and publishes 4-Signal Quad + `DAR_MAP`.  | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Halts fail-closed (`E-CORE-0204`) if self-audit breaks before Block 5 commits any repair ticket.    | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Composes `dar_ticket_self_audit` + `eval_dar_ticket_status` cleanly for Block 5 Flight Cards.       | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Live Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------- | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: Triad Interlock & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/**
 * Runs the live Signal Triad gate over `Option<&DarRepairTicket>`, returning [`DarTicketStatus`].
 *
 * # Arguments
 * - `ticket`: Optional reference to a [`DarRepairTicket`] (`None` for unattached standby slot).
 *
 * # Returns
 * - `DarTicketStatus::Halt` (self-audit or Tryte5 `< 243`), `Rollback`, `Await`, or `Proceed`.
 *
 * # Panics & Invariants
 * - Never panics; runs [`dar_ticket_self_audit`] fail-closed prior to [`eval_dar_ticket_status`].
 *
 * # Diagnostic & DAR Codes
 * - Self-audit failure -> `DarTicketStatus::Halt` (`[E-CORE-0204 | Tryte5 243/0xF3 Halt]`).
 * - Propagates `[E-CORE-0101]` (`Halt`) and `[E-CORE-0201..0203]` (`Rollback`) from ticket eval.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn dar_ticket_triad_gate(ticket: Option<&DarRepairTicket>) -> DarTicketStatus {                                  // | || [A.3] TRIAD_FN  ||
    if dar_ticket_self_audit().is_err() {                                                                            // | || [A.3] GATE_WIRE ||
        return DarTicketStatus::Halt;                                                                                // | || [A.3] HALT_RET  ||
    }                                                                                                                // | || [A.3] GATE_END  ||
    eval_dar_ticket_status(ticket)                                                                                 // ==| || [A.3] DISPATCH  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Audit Signal Semantics                              | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_coord_pins@R20 | A.2=dar_self_audit@R10 | A.3=dar_triad_gate@R15 | A.4=unit_suite@R5         | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Four-Section Ontological Unit Suite | Z=0 UNIT_TESTS ]----------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Runs 4 inline `#[cfg(test)]` tests (Always Pass, Never Fail, Invariants & Limits, Emergence).       | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Verifies coordinate tags, Tier1..3 ordering, C.2 DAR projectors & C.4 commit refusal on bad hints.  | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]`; zero test symbols leak into Blocks 2, 3, or 5.              | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Inline DAR Ticket Tests ([STD]) ]----------------------------------------------------- | || [A.4.1] UNIT_MOD||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] ALLOW_IT  ||
mod tests {                                                                                                          // | || [A.4] MOD_OPEN  ||
    use super::*;                                                                                                    // | || [A.4] USE_SUPER ||
    /**
     * Sec 1 (Always Pass): verifies nominal `DiagCoord` formatting, `DarRepairTicket::semantic`
     * construction (`B.1`/`B.2`), `C.1`/`C.2` projection, and `C.4` `commit_dar_ticket`.
     *
     * # Arguments
     * - *None* (inline `#[test]` harness).
     *
     * # Returns
     * - `()` on assertion success.
     *
     * # Panics & Invariants
     * - Panics via `assert_eq!`/`assert!` if room formatting or semantic commit gates regress.
     *
     * # Diagnostic & DAR Codes
     * - Exercises `[E-OPEN-0204 | Tryte5 244/0xF4 Rollback]` wrapped in a valid DAR ticket.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_ATTR   ||
    fn test_dar_ticket_sec1_always_pass_coord_and_ticket() {                                                         // | || [A.4] SEC1_PASS ||
        let code = OmniDiagCode::error(DiagDomain::Opening, 204);                                                    // | || [A.4] T1_CD     ||
        let ticket = DarRepairTicket::semantic(                                                                      // | || [A.4] T1_T1     ||
            code,                                                                                                    // | || [A.4] T1_T2     ||
            DiagCoord::in_block_room(2, "O.6", Some(88), Some(-1)),                                                  // | || [A.4] T1_T3     ||
            "Add missing @intake_posture declaration",                                                               // | || [A.4] T1_T4     ||
            Some("omnicheck opening -v <file>".to_string()),                                                         // | || [A.4] T1_T5     ||
        );                                                                                                           // | || [A.4] T1_TE     ||
        let card = dar_ticket_flight_card(Some(&ticket));                                                            // | || [A.4] T1_CARD   ||
        assert_eq!(ticket.coord.format_block_room().as_deref(), Some("[B2:O.6]"));                                   // | || [A.4] T1_BR     ||
        assert_eq!(ticket.tier.as_str(), "Tier2:Semantic");                                                          // | || [A.4] T1_TR     ||
        assert_eq!(project_dar_rail_label(&card), "CLEAR:PROCEED");                                                  // | || [A.4] T1_RAIL   ||
        assert!(can_commit_dar_card(&card) && commit_dar_ticket(&card, &ticket).is_ok());                            // | || [A.4] T1_CMT    ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Sec 2 (Never Fail): verifies out-of-range block `9` and blank `action_hint` omit invalid
     * room tags (`B.1`/`B.3`), project exact fault codes (`C.2`), and fail `C.4` commit gates.
     *
     * # Arguments
     * - *None* (inline `#[test]` harness).
     *
     * # Returns
     * - `()` on assertion success.
     *
     * # Panics & Invariants
     * - Panics via `assert_eq!`/`assert!` if invalid coordinates or blank hints pass commit gates.
     *
     * # Diagnostic & DAR Codes
     * - Exercises `[E-CORE-0201 | Tryte5 249/0xF9]` and `[E-CORE-0203 | Tryte5 244/0xF4]`.
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_ATTR   ||
    fn test_dar_ticket_sec2_never_fail_invalid_block_omitted() {                                                     // | || [A.4] SEC2_FAIL ||
        let bad = DiagCoord {                                                                                        // | || [A.4] T2_C1     ||
            block: Some(9),                                                                                          // | || [A.4] T2_C2     ||
            room: Some("X".to_string()),                                                                             // | || [A.4] T2_C3     ||
            ..DiagCoord::default()                                                                                   // | || [A.4] T2_C4     ||
        };                                                                                                           // | || [A.4] T2_CE     ||
        assert_eq!(bad.format_block_room(), None);                                                                   // | || [A.4] T2_NONE   ||
        let bad_tkt = DarRepairTicket::mechanical(DIAG_DAR_BAD_BLOCK, bad, "fix block");                             // | || [A.4] T2_BT     ||
        let c7 = DiagCoord::at_line(7);                                                                              // | || [A.4] T2_C7     ||
        let empty_tkt = DarRepairTicket::covenant_locked(DIAG_DAR_EMPTY_HINT, c7, "   ");                            // | || [A.4] T2_ET     ||
        let card_b = dar_ticket_flight_card(Some(&bad_tkt));                                                         // | || [A.4] T2_CB     ||
        let card_e = dar_ticket_flight_card(Some(&empty_tkt));                                                       // | || [A.4] T2_CE2    ||
        assert_eq!(project_dar_diag_tag(&card_b), "E-CORE-0201");                                                    // | || [A.4] T2_DB     ||
        assert_eq!(project_dar_diag_tag(&card_e), "E-CORE-0203");                                                    // | || [A.4] T2_DE     ||
        assert!(!can_commit_dar_card(&card_b) && commit_dar_ticket(&card_b, &bad_tkt).is_err());                     // | || [A.4] T2_NB     ||
        assert!(!can_commit_dar_card(&card_e) && commit_dar_ticket(&card_e, &empty_tkt).is_err());                   // | || [A.4] T2_NE     ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Sec 3 (Invariants & Limits): verifies strict `DarRepairTier` total ordering and quarantine
     * of `allows_auto_write()` strictly to `Tier1Mechanical` (`O.4`/`B.2`).
     *
     * # Arguments
     * - *None* (inline `#[test]` harness).
     *
     * # Returns
     * - `()` on assertion success.
     *
     * # Panics & Invariants
     * - Panics via `assert!` if `Tier2Semantic` or `Tier3CovenantLocked` ever permits auto-write.
     *
     * # Diagnostic & DAR Codes
     * - Guards covenant auto-write boundary checked by `[E-CORE-0204 | Tryte5 243/0xF3 Halt]`.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_ATTR   ||
    fn test_dar_ticket_sec3_invariants_tier_ordering() {                                                             // | || [A.4] SEC3_INV  ||
        assert!(DarRepairTier::Tier1Mechanical < DarRepairTier::Tier2Semantic);                                      // | || [A.4] T3_12     ||
        assert!(DarRepairTier::Tier2Semantic < DarRepairTier::Tier3CovenantLocked);                                  // | || [A.4] T3_23     ||
        assert!(DarRepairTier::Tier1Mechanical.allows_auto_write());                                                 // | || [A.4] T3_AW1    ||
        assert!(!DarRepairTier::Tier2Semantic.allows_auto_write());                                                  // | || [A.4] T3_AW2    ||
        assert!(!DarRepairTier::Tier3CovenantLocked.allows_auto_write());                                            // | || [A.4] T3_AW3    ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Sec 4 (Emergence): verifies full Rung-1B readiness across `dar_ticket_self_audit`,
     * `dar_ticket_proof_sheet` (`A.5`), and Block 5 `C.1`/`C.3` seals.
     *
     * # Arguments
     * - *None* (inline `#[test]` harness).
     *
     * # Returns
     * - `()` on assertion success.
     *
     * # Panics & Invariants
     * - Panics via `assert_eq!`/`assert!` if Proof Sheet baton gating or `DAR_TICKET_MODULE_ID`
     *   drifts.
     *
     * # Diagnostic & DAR Codes
     * - Exercises clean `0x02` baton, `CLEAR:AWAIT`, and escalation `203` (`[E-CORE-0203]`).
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_ATTR   ||
    fn test_dar_ticket_sec4_emergence_self_audit() {                                                                 // | || [A.4] SEC4_EMER ||
        let await_card = dar_ticket_flight_card(None);                                                               // | || [A.4] T4_AW     ||
        let ok_tkt = DarRepairTicket::mechanical(                                                                    // | || [A.4] T4_OK0    ||
            OmniDiagCode::error(DiagDomain::Fmt, 1),                                                                 // | || [A.4] T4_OK1    ||
            DiagCoord::in_block_room(2, "O.4", Some(10), Some(0)),                                                   // | || [A.4] T4_OK2    ||
            "Align Option A gutter",                                                                                 // | || [A.4] T4_OK3    ||
        );                                                                                                           // | || [A.4] T4_OKE    ||
        let ps_ok = dar_ticket_proof_sheet(Some(&ok_tkt));                                                           // | || [A.4] T4_PSOK   ||
        let bad_tkt = DarRepairTicket::mechanical(DIAG_DAR_EMPTY_HINT, DiagCoord::at_line(1), "");                   // | || [A.4] T4_BT     ||
        let ps_bad = dar_ticket_proof_sheet(Some(&bad_tkt));                                                         // | || [A.4] T4_PSB    ||
        assert!(dar_ticket_self_audit().is_ok());                                                                    // | || [A.4] T4_SA     ||
        assert!(is_dar_ticket_ready() && dar_ticket_status() == "READY");                                            // | || [A.4] T4_RDY    ||
        assert_eq!(project_dar_rail_label(&await_card), "CLEAR:AWAIT");                                              // | || [A.4] T4_RAIL   ||
        assert!(can_commit_dar_card(&await_card));                                                                   // | || [A.4] T4_CMT    ||
        assert_eq!(ps_ok.validity, 1);                                                                               // | || [A.4] T4_PSV    ||
        assert_eq!(ps_ok.criteria_mask, 0x000F);                                                                     // | || [A.4] T4_PSM    ||
        assert_eq!(ps_ok.escalation_code, 0);                                                                        // | || [A.4] T4_PSE    ||
        assert_ne!(ps_ok.earned_baton, 0);                                                                           // | || [A.4] T4_PSBN   ||
        assert_eq!(ps_bad.validity, -1);                                                                             // | || [A.4] T4_BV     ||
        assert_eq!(ps_bad.earned_baton, 0);                                                                          // | || [A.4] T4_BB     ||
        assert_eq!(ps_bad.escalation_code, 203);                                                                     // | || [A.4] T4_BE     ||
        assert_eq!(DAR_TICKET_MODULE_ID, "omnicode.track7.validator.omnicheck.error.dar_ticket");                    // | || [A.4] T4_ID     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesizer (1x Eval & Rung-1A Interlock) | Z=0 PROOF SYNTHESIS ]-------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `DarTicketProofSheet` evaluating A.1..A.4 once (`1x`) + Rung-1A baton interlock.    | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Short-circuits fail-fast if `codes_proof_sheet` withholds its baton and stops Block 5 re-runs.      | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `C.1` (`dar_ticket_flight_card`) and Rung-1C/1D parent proof sheets.         | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: Section Verdicts, Executable `dar_ticket_proof_sheet` & Baton Relay ] - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates Block 4 criteria once (`1x`) and synthesizes a 16-byte [`DarTicketProofSheet`].
 *
 * Interlocks downward on Rung-1A [`codes_proof_sheet`] when `ticket` is `Some`: if the embedded
 * [`OmniDiagCode`] withholds its lower-rung baton (`earned_baton == 0`), short-circuits fail-fast
 * with the upstream `escalation_code` (`101`/`102`/`103`) instead of continuing coordinate checks.
 *
 * # Arguments
 * - `ticket`: Optional reference to a [`DarRepairTicket`] (`None` yields `0:AWAIT` proof sheet).
 *
 * # Returns
 * - 16-byte [`DarTicketProofSheet`] POD carrying `earned_baton`, `criteria_mask`,
 *   `escalation_code`, per-section T4 scores, `validity`, `soundness`, and `t4_verdict`.
 *
 * # Panics & Invariants
 * - Never panics; single-pass `1x` synthesis, downward DAG interlock on Rung 1A.
 *
 * # Diagnostic & DAR Codes
 * - Propagates `[E-CORE-0101..0103]` or stamps `[E-CORE-0201..0204]` on coordinate/hint/audit
 *   faults.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn dar_ticket_proof_sheet(ticket: Option<&DarRepairTicket>) -> DarTicketProofSheet {                             // | || [A.5] FN_PS     ||
    let sec1: i8 = if CODES_SEALED == 1 && codes_static_proof() { 1 } else { -2 };                                   // | || [A.5] PS_S1     ||
    let sec2: i8 = if dar_ticket_self_audit().is_ok() { 1 } else { -2 };                                             // | || [A.5] PS_S2     ||
    let (sec3, esc_raw): (i8, u16) = if sec1 <= 0 || sec2 <= 0 {                                                     // | || [A.5] PS_S30    ||
        (DarTicketStatus::Halt as i8, 204)                                                                           // | || [A.5] PS_S31    ||
    } else if let Some(t) = ticket {                                                                                 // | || [A.5] PS_S32    ||
        let code_ps = codes_proof_sheet(Some(&t.code));                                                              // | || [A.5] PS_S33    ||
        if code_ps.earned_baton == 0 {                                                                               // | || [A.5] PS_S34    ||
            (code_ps.t4_verdict, code_ps.escalation_code)                                                            // | || [A.5] PS_S35    ||
        } else if t.coord.block.is_some_and(|b| !is_valid_block_index(b)) {                                          // | || [A.5] PS_S36    ||
            (DarTicketStatus::Rollback as i8, 201)                                                                   // | || [A.5] PS_S37    ||
        } else if t.coord.z_zone.is_some_and(|z| !is_valid_z_zone(z)) {                                              // | || [A.5] PS_S38    ||
            (DarTicketStatus::Rollback as i8, 202)                                                                   // | || [A.5] PS_S39    ||
        } else if t.action_hint.trim().is_empty() {                                                                  // | || [A.5] PS_S3A    ||
            (DarTicketStatus::Rollback as i8, 203)                                                                   // | || [A.5] PS_S3B    ||
        } else {                                                                                                     // | || [A.5] PS_S3C    ||
            (DarTicketStatus::Proceed as i8, 0)                                                                      // | || [A.5] PS_S3D    ||
        }                                                                                                            // | || [A.5] PS_S3E    ||
    } else {                                                                                                         // | || [A.5] PS_S3F    ||
        (DarTicketStatus::Await as i8, 0)                                                                            // | || [A.5] PS_S3G    ||
    };                                                                                                               // | || [A.5] PS_S3H    ||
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
        (DAR_TICKET_BATON_BIT << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                                 // ==| || [A.5] PS_B1     ||
    } else {                                                                                                         // | || [A.5] PS_B2     ||
        0                                                                                                            // | || [A.5] PS_B3     ||
    };                                                                                                               // | || [A.5] PS_BE     ||
    DarTicketProofSheet {                                                                                            // | || [A.5] PS_LIT    ||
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
// ||   : For Everyday Builders: Confirms block tags and Tier 1..3 safety rules work cleanly before reporting faults.   : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs 6 const calipers (`CODES_SEALED`), `dar_ticket_self_audit`, Signal Triad,  : || [A.6] INTERMED  ||
// ||   :   DAR_MAP & 4-section unit tests verifying C.2 projection and C.4 commit refusal on bad coordinates/hints.    : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-1B DAR airlock certifying disjoint `0x02` baton, 20B POD, : || [A.6] ENGINE    ||
// ||   :   and strict `Tier1Mechanical` auto-write quarantine ahead of Block 5 Sandwich execution.                     : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & Readiness : `dar_ticket_flight_card`, `execute_dar_ticket`, readiness.       | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors   : Live Double-Rail / Tryte5 / DiagTag projectors + 4 T4 positions. | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Module Seal      : `DAR_TICKET_MODULE_ID`, `DAR_TICKET_SEALED` & Block 4 A.5 ref.   | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate      : `can_commit_dar_card`, `commit_dar_ticket` & `@closing_contract`.| || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rdKey: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.      | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Flight Card, Execution & Readiness Probes | Z=0 EXEC ]-------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `dar_ticket_triad_gate`, populates 20B `DarTicketFlightCard` & exposes readiness.      | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Sandwich Effect guarantees no DAR ticket commits until Block 4 validates code, coord & hint.        | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `dar_ticket_flight_card`, `execute_dar_ticket`, `is_dar_ticket_ready` & `dar_ticket_status`.        | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Flight Card & Audit-Gated Ticket Port ([MIN/REQ]) ]------------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Execution & Readiness Handshake ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Populates a 20B stack [`DarTicketFlightCard`] from Block 4 `A.5` [`dar_ticket_proof_sheet`].
 *
 * Evaluates Block 4 criteria once (`1x`) without duplicate self-audit calls.
 *
 * # Arguments
 * - `ticket`: Optional reference to a [`DarRepairTicket`] (`None` for standby card).
 *
 * # Returns
 * - 20-byte [`DarTicketFlightCard`] POD stamped with `rev = 5`, `baton_mask`, `dar_code`,
 *   localized `block_num`, `tier_id`, `tryte5_trunk`, `z_zone`, `auto_writable`, and rails.
 *
 * # Panics & Invariants
 * - Never panics; single-pass `1x` synthesis, `ALLOC_ZERO_HEAP`, `reserved == 0`.
 *
 * # Diagnostic & DAR Codes
 * - Clean -> `dar_code = 0`, `baton_mask = 0x02`, `auto_writable = 1` on `Tier1Mechanical`.
 * - Faults stamp `201` (`[E-CORE-0201]`), `202` (`[E-CORE-0202]`), `203` (`[E-CORE-0203]`),
 *   `101`/`102` (upstream), or `204` (`[E-CORE-0204]`).
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn dar_ticket_flight_card(ticket: Option<&DarRepairTicket>) -> DarTicketFlightCard {                             // | || [C.1] FN_FC     ||
    let ps = dar_ticket_proof_sheet(ticket);                                                                         // | || [C.1] FC_PS     ||
    let ready = ps.earned_baton != 0;                                                                                // | || [C.1] FC_RDY    ||
    let dar_code = u32::from(ps.escalation_code);                                                                    // | || [C.1] FC_DAR0   ||
    let (blk, tier_id, trunk, z, auto_w) = match ticket {                                                            // | || [C.1] FC_UNP    ||
        Some(t) if ready => (                                                                                        // | || [C.1] FC_SOME   ||
            t.coord.block.unwrap_or(0),                                                                              // | || [C.1] FC_S1     ||
            t.tier as u8,                                                                                            // | || [C.1] FC_S2     ||
            t.code.tryte5_trunk,                                                                                     // | || [C.1] FC_S3     ||
            t.coord.z_zone.unwrap_or(0),                                                                             // | || [C.1] FC_S4     ||
            u8::from(t.tier.allows_auto_write()),                                                                    // | || [C.1] FC_S5     ||
        ),                                                                                                           // | || [C.1] FC_SE     ||
        None if ready => (0, 0, Tryte5Trunk::Await.as_u8(), 0, 0),                                                   // | || [C.1] FC_NONE   ||
        _ => (                                                                                                       // | || [C.1] FC_BAD    ||
            0,                                                                                                       // | || [C.1] FC_B1     ||
            0,                                                                                                       // | || [C.1] FC_B2     ||
            match dar_code {                                                                                         // | || [C.1] FC_B3     ||
                204 | 103 => Tryte5Trunk::Halt.as_u8(),                                                              // | || [C.1] FC_B4     ||
                101 => Tryte5Trunk::NullSentinel.as_u8(),                                                            // | || [C.1] FC_B5     ||
                201 | 202 | 102 => Tryte5Trunk::TrapBounds.as_u8(),                                                  // | || [C.1] FC_B6     ||
                _ => Tryte5Trunk::Rollback.as_u8(),                                                                  // | || [C.1] FC_B7     ||
            },                                                                                                       // | || [C.1] FC_B8     ||
            0,                                                                                                       // | || [C.1] FC_B9     ||
            0,                                                                                                       // | || [C.1] FC_B10    ||
        ),                                                                                                           // | || [C.1] FC_BE     ||
    };                                                                                                               // | || [C.1] FC_UNPE   ||
    DarTicketFlightCard {                                                                                            // | || [C.1] FC_LIT    ||
        rev: DAR_TICKET_REV,                                                                                         // | || [C.1] FC_REV    ||
        baton_mask: if ready { DAR_TICKET_BATON_BIT } else { 0x00 },                                                 // | || [C.1] FC_BTN    ||
        dar_code,                                                                                                    // | || [C.1] FC_DAR    ||
        block_num: blk,                                                                                              // | || [C.1] FC_BLK    ||
        tier_id,                                                                                                     // | || [C.1] FC_TR     ||
        tryte5_trunk: trunk,                                                                                         // | || [C.1] FC_TRK    ||
        z_zone: z,                                                                                                   // | || [C.1] FC_Z      ||
        macro_cpi: ps.sec2_validate,                                                                                 // | || [C.1] FC_MC     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_MS     ||
        auto_writable: auto_w,                                                                                       // | || [C.1] FC_AW     ||
        reserved: 0,                                                                                                 // | || [C.1] FC_PAD    ||
    }                                                                                                                // | || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Runs Block 4 [`dar_ticket_triad_gate`] and returns a validated [`DarRepairTicket`] or status.
 *
 * # Arguments
 * - `ticket`: Owned [`DarRepairTicket`] to validate before emission.
 *
 * # Returns
 * - `Ok(ticket)` when `dar_ticket_triad_gate` resolves to `Proceed` or `Await`.
 *
 * # Errors
 * - Returns `Err(DarTicketStatus::Rollback)` (`E-CORE-0201..0203`) or `Err(DarTicketStatus::Halt)`
 *   (`E-CORE-0101` / `E-CORE-0204`) if the ticket fails validation.
 *
 * # Panics & Invariants
 * - Never panics; moves `ticket` cleanly with zero clone overhead.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0201..0203]` (`Rollback`) | `[E-CORE-0101]` / `[E-CORE-0204]` (`Halt`).
 */                                                                                                                  // | || [C.1] DOC_EX    ||
pub fn execute_dar_ticket(ticket: DarRepairTicket) -> Result<DarRepairTicket, DarTicketStatus> {                     // | || [C.1] FN_EX     ||
    match dar_ticket_triad_gate(Some(&ticket)) {                                                                     // | || [C.1] EX_M      ||
        DarTicketStatus::Proceed | DarTicketStatus::Await => Ok(ticket),                                           // ==| || [C.1] EX_OK     ||
        fault => Err(fault),                                                                                         // | || [C.1] EX_ERR    ||
    }                                                                                                                // | || [C.1] EX_ME     ||
}                                                                                                                    // | || [C.1] FN_EXE    ||
/**
 * Returns `true` when `error::dar_ticket` passes [`dar_ticket_self_audit`] without panicking.
 *
 * # Arguments
 * - *None* (zero-argument Rung-1B readiness probe).
 *
 * # Returns
 * - `true` iff [`dar_ticket_self_audit`] returns `Ok(())`; `false` otherwise.
 *
 * # Panics & Invariants
 * - Never panics; non-destructive readiness check consumed by `src/error/mod.rs`.
 *
 * # Diagnostic & DAR Codes
 * - Returns `false` when `[E-CORE-0204 | Tryte5 243/0xF3 Halt]` trips.
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_dar_ticket_ready() -> bool {                                                                               // | || [C.1] FN_RDY    ||
    dar_ticket_self_audit().is_ok()                                                                                  // | || [C.1] RDY_B     ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for lightweight Rung-1B telemetry probes.
 *
 * # Arguments
 * - *None* (zero-argument telemetry label probe).
 *
 * # Returns
 * - `"READY"` when [`is_dar_ticket_ready`] holds, otherwise `"UNAVAILABLE"`.
 *
 * # Panics & Invariants
 * - Never panics; returns a `'static` ASCII slice with zero heap allocation.
 *
 * # Diagnostic & DAR Codes
 * - Returns `"UNAVAILABLE"` when `[E-CORE-0204 | Tryte5 243/0xF3 Halt]` trips.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn dar_ticket_status() -> &'static str {                                                                         // | || [C.1] FN_STS    ||
    if is_dar_ticket_ready() { "READY" } else { "UNAVAILABLE" }                                                      // | || [C.1] STS_B     ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Live Double-Rail DAR Projectors | Z=0 PROJECT ]--------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `DarTicketFlightCard` onto 4 safe-stop exits, Double-Rail posture, Tryte5 & DAR tags.      | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe stopping guarantees malformed coordinates or blank hints emit exact `E-CORE-0201..0204` tags.  | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Const projectors walk `Closing <-- Audit <-- Body` onto `CLEAR/THROW/TRIP`, `243..255` & tags.      | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Live DAR Projectors ([MIN/REQ]) ]------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits, Reverse-Walk Rails & Projection Functions ] - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Valid code + block 1..=5 + Z -1..=+1 + non-empty hint -> baton 0x02 & Card clear )  | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Unattached optional DAR ticket slot resting calmly at Tryte5 245 Await )            | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Bad block 0201 / Z 0202 / empty hint 0203 -> Closing <-- Audit localization )       | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Invalid Tryte5 0101 or self-audit 0204 locks ticket emission closed )               | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects a [`DarTicketFlightCard`] onto its Double-Rail `Macro CPI- : Micro -SI` posture string.
 *
 * # Arguments
 * - `card`: Reference to a [`DarTicketFlightCard`] synthesized by [`dar_ticket_flight_card`].
 *
 * # Returns
 * - `"TRIP:HALT"`, `"THROW:ROLLBACK"`, `"CLEAR:AWAIT"`, or `"CLEAR:PROCEED"`.
 *
 * # Panics & Invariants
 * - Never panics; pure `const fn`, `O(1)`, `ALLOC_ZERO_HEAP`.
 *
 * # Diagnostic & DAR Codes
 * - `"TRIP:HALT"` (`[E-CORE-0101]`/`[E-CORE-0204]`), `"THROW:ROLLBACK"` (`[E-CORE-0201..0203]`),
 *   `"CLEAR:AWAIT"` (`0:AWAIT`), `"CLEAR:PROCEED"` (`+1:PROCEED`).
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_dar_rail_label(card: &DarTicketFlightCard) -> &'static str {                                    // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= (DarTicketStatus::Halt as i8) {                                       // | || [C.2] PRL_H     ||
        "TRIP:HALT"                                                                                                  // | || [C.2] PRL_HR    ||
    } else if card.micro_si == (DarTicketStatus::Rollback as i8) {                                                   // | || [C.2] PRL_R     ||
        "THROW:ROLLBACK"                                                                                             // | || [C.2] PRL_RR    ||
    } else if card.micro_si == (DarTicketStatus::Await as i8) {                                                      // | || [C.2] PRL_A     ||
        "CLEAR:AWAIT"                                                                                                // | || [C.2] PRL_AR    ||
    } else {                                                                                                         // | || [C.2] PRL_P     ||
        "CLEAR:PROCEED"                                                                                            // ==| || [C.2] PRL_PR    ||
    }                                                                                                                // | || [C.2] PRL_END   ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Projects a [`DarTicketFlightCard`] onto its guaranteed in-band Tryte5 sentinel (`243..=255`).
 *
 * # Arguments
 * - `card`: Reference to a [`DarTicketFlightCard`] synthesized by [`dar_ticket_flight_card`].
 *
 * # Returns
 * - In-band Track 0 Tryte5 sentinel byte (`243..=255`): `243` on macro trip, `card.tryte5_trunk`
 *   when valid, or `255` (`NullSentinel`) fallback.
 *
 * # Panics & Invariants
 * - Never panics; pure `const fn`, `O(1)`, `ALLOC_ZERO_HEAP`, output always in `243..=255`.
 *
 * # Diagnostic & DAR Codes
 * - Macro trip -> `243` (`[E-CORE-0204]`); corrupt byte -> `255` (`[E-CORE-0101]`).
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_dar_tryte5(card: &DarTicketFlightCard) -> u8 {                                                  // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= 0 {                                                                                         // | || [C.2] PT5_MC    ||
        Tryte5Trunk::Halt.as_u8()                                                                                    // | || [C.2] PT5_MCR   ||
    } else if is_valid_tryte5_trunk(card.tryte5_trunk) {                                                             // | || [C.2] PT5_OK    ||
        card.tryte5_trunk                                                                                          // ==| || [C.2] PT5_OKR   ||
    } else {                                                                                                         // | || [C.2] PT5_FB    ||
        Tryte5Trunk::NullSentinel.as_u8()                                                                            // | || [C.2] PT5_FBR   ||
    }                                                                                                                // | || [C.2] PT5_END   ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
/**
 * Projects a [`DarTicketFlightCard`] onto its canonical module-level DAR diagnostic tag string.
 *
 * # Arguments
 * - `card`: Reference to a [`DarTicketFlightCard`] synthesized by [`dar_ticket_flight_card`].
 *
 * # Returns
 * - Static ASCII tag: `"E-CORE-0201"`..`"E-CORE-0204"`, `"E-CORE-0101"`, `"E-CORE-0102"`,
 *   `"I-CORE-0200"`, or `"T-CORE-0200"`.
 *
 * # Panics & Invariants
 * - Never panics; pure `const fn`, `O(1)`, `ALLOC_ZERO_HEAP`.
 *
 * # Diagnostic & DAR Codes
 * - Maps `201..=204` -> `[E-CORE-0201..0204]`, `101`/`102` -> upstream, clean -> `I/T-CORE-0200`.
 */                                                                                                                  // | || [C.2] DOC_PDT   ||
#[must_use]                                                                                                          // | || [C.2] MU_PDT    ||
pub const fn project_dar_diag_tag(card: &DarTicketFlightCard) -> &'static str {                                      // | || [C.2] FN_PDT    ||
    if card.macro_cpi <= 0 || card.dar_code == 204 {                                                                 // | || [C.2] PDT_204   ||
        "E-CORE-0204"                                                                                                // | || [C.2] PDT_R4    ||
    } else {                                                                                                         // | || [C.2] PDT_M0    ||
        match card.dar_code {                                                                                        // | || [C.2] PDT_M     ||
            201 => "E-CORE-0201",                                                                                    // | || [C.2] PDT_201   ||
            202 => "E-CORE-0202",                                                                                    // | || [C.2] PDT_202   ||
            203 => "E-CORE-0203",                                                                                    // | || [C.2] PDT_203   ||
            101 => "E-CORE-0101",                                                                                    // | || [C.2] PDT_101   ||
            102 => "E-CORE-0102",                                                                                    // | || [C.2] PDT_102   ||
            _ if card.micro_si == (DarTicketStatus::Await as i8) => "I-CORE-0200",                                   // | || [C.2] PDT_AW    ||
            _ => "T-CORE-0200",                                                                                    // ==| || [C.2] PDT_PR    ||
        }                                                                                                            // | || [C.2] PDT_ME    ||
    }                                                                                                                // | || [C.2] PDT_END   ||
}                                                                                                                    // | || [C.2] FN_PDTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Module Seal & Earned Rung-1B Baton | Z=0 RECORD ]-----------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `DAR_TICKET_MODULE_ID` matching Block 1 `@id` and `DAR_TICKET_SEALED` earned baton.       | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives `src/error/mod.rs` an O(1) compile-time baton (`DAR_TICKET_SEALED == 1`) without re-climbing. | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of `C.4` `[COMMIT]`.       | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Identity Constant & Earned Baton ([MIN/REQ]) ]---------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Module ID & Sealed Baton ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Canonical dot-separated module identity constant for `error::dar_ticket` matching Block 1 `@id`.
 *
 * # Value & Invariants
 * - Fixed ASCII path `"omnicode.track7.validator.omnicheck.error.dar_ticket"`, checked non-empty
 *   by [`can_commit_dar_card`] and mounted in `error::ERROR_SUBMODULES[1]`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0004 | Tryte5 251/0xFB TrapParityCrc | NULL:HALT]`: submodule roster ID drift.
 */                                                                                                                  // | || [C.3] DOC_ID    ||
pub const DAR_TICKET_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.error.dar_ticket";                       // | || [C.3] SEAL_ID   ||
/**
 * Earned compile-time joint baton certifying Block 1..5 closure for `error::dar_ticket` (`1`).
 *
 * # Value & Invariants
 * - Fixed at `1` (`u32`), checked statically in `log_msg.rs` and `error/mod.rs` Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0204 | Tryte5 243/0xF3 Halt | NULL:HALT]`: unsealed latch blocks commit gates.
 */                                                                                                                  // | || [C.3] DOC_SLD   ||
pub const DAR_TICKET_SEALED: u32 = 1;                                                                              // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Gate & @closing_contract | Z=0 COMMIT ]-----------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces the Commit Law in live code (`can_commit_dar_card` & `commit_dar_ticket`) + contract.      | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Blocks invalid coordinates or blank repair hints before tickets reach `log_msg` or `CheckIssue`.    | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_dar_card` checks POD pins in `const fn`; `commit_dar_ticket` formats the summary line.  | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic Ticket Formatter ([STD]) ]------------------------------------------  | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On / Rest Commit Predicate & Atomic DAR Summary Emitter ] - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may commit a DAR repair ticket.
 *
 * # Arguments
 * - `card`: Reference to a [`DarTicketFlightCard`] to verify prior to ticket emission.
 *
 * # Returns
 * - `true` strictly when `DAR_TICKET_SEALED == 1`, `card.rev == 5`, `card.baton_mask == 0x02`,
 *   `card.macro_cpi > 0`, `card.micro_si >= 0`, `card.dar_code == 0`, `card.reserved == 0`, and
 *   `card.tryte5_trunk` is in `243..=255`; `false` otherwise.
 *
 * # Panics & Invariants
 * - Never panics; pure `const fn`, `O(1)`, `ALLOC_ZERO_HEAP`.
 *
 * # Diagnostic & DAR Codes
 * - Returns `false` on `[E-CORE-0101]`/`[E-CORE-0102]` or `[E-CORE-0201..0204]` cards.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_dar_card(card: &DarTicketFlightCard) -> bool {                                               // | || [C.4] FN_CAN    ||
    DAR_TICKET_SEALED == 1                                                                                           // | || [C.4] CAN_SLD   ||
        && !DAR_TICKET_MODULE_ID.is_empty()                                                                          // | || [C.4] CAN_ID    ||
        && card.rev == DAR_TICKET_REV                                                                                // | || [C.4] CAN_REV   ||
        && card.baton_mask == DAR_TICKET_BATON_BIT                                                                   // | || [C.4] CAN_BTN   ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_MC    ||
        && card.micro_si >= (DarTicketStatus::Await as i8)                                                           // | || [C.4] CAN_MS    ||
        && card.dar_code == 0                                                                                        // | || [C.4] CAN_DAR   ||
        && card.reserved == 0                                                                                        // | || [C.4] CAN_PAD   ||
        && is_valid_tryte5_trunk(card.tryte5_trunk)                                                                // ==| || [C.4] CAN_T5    ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_dar_card`] + ticket soundness before emitting a DAR summary.
 *
 * # Arguments
 * - `card`: Preflight [`DarTicketFlightCard`] returned by [`dar_ticket_flight_card`].
 * - `ticket`: Candidate [`DarRepairTicket`] to format on approval.
 *
 * # Returns
 * - `Ok(String)` formatted as `"<code> <loc> <tier> -- <action_hint>"` when both `card` and
 *   `ticket` pass validation.
 *
 * # Errors
 * - Returns `Err(project_dar_diag_tag(card))` (`"E-CORE-0201"`..`"E-CORE-0204"` or
 *   `"E-CORE-0101"`) when the Flight Card or repair ticket fails commit verification.
 *
 * # Panics & Invariants
 * - Never panics; refuses malformed tickets atomically prior to string allocation.
 *
 * # Diagnostic & DAR Codes
 * - Refuses commit with `[E-CORE-0201..0204]` or `[E-CORE-0101]`/`[E-CORE-0102]`.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub fn commit_dar_ticket(                                                                                            // | || [C.4] FN_CMT1   ||
    card: &DarTicketFlightCard,                                                                                      // | || [C.4] FN_CMT2   ||
    ticket: &DarRepairTicket,                                                                                        // | || [C.4] FN_CMT3   ||
) -> Result<String, &'static str> {                                                                                  // | || [C.4] FN_CMT4   ||
    if !can_commit_dar_card(card)                                                                                    // | || [C.4] CMT_C1    ||
        || eval_dar_ticket_status(Some(ticket)) != DarTicketStatus::Proceed                                          // | || [C.4] CMT_C2    ||
    {                                                                                                                // | || [C.4] CMT_CB    ||
        return Err(project_dar_diag_tag(card));                                                                      // | || [C.4] CMT_ERR   ||
    }                                                                                                                // | || [C.4] CMT_CE    ||
    let loc = ticket.coord.format_block_room().unwrap_or_else(|| "[GLOBAL]".to_string());                            // | || [C.4] CMT_LOC   ||
    Ok(format!("{} {} {} -- {}", ticket.code, loc, ticket.tier, ticket.action_hint))                               // ==| || [C.4] CMT_OK    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL with E-CORE-0201..0204.     | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.lib | archetype=rust_closing_port | role=library_module                    | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=fn_exec | flight_card=true | readiness_probe=true | module_id=true                 | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                | || [C.4] CONTR_5   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Pinpoints the exact room and safe repair tier so fixes never damage sealed content.    : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Pairs `DiagCoord`, 3-tier `DarRepairTier`, 20B `DarTicketFlightCard`, live C.2   : || [C.5] INTERMED  ||
// ||   :   projectors, and C.4 commit gates cleanly under `class=rust_closing.lib`.                                    : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-1B (`0x02`) DAR payload leaf chaining `CODES_SEALED` in   : || [C.5] ENGINE    ||
// ||   :   O(1), publishing `DAR_TICKET_MODULE_ID`, `DAR_TICKET_SEALED` & ALGO-02 V2 3rd key with zero test leakage.   : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Valid code, block 1..=5, Z -1..=+1 & hint commit cleanly (`0x02`).         : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Unattached optional ticket rests calmly at Tryte5 245 without panic.       : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Bad block 0201 / Z 0202 / blank hint 0203 returns exact DAR code.          : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Invalid Tryte5 0101 or self-audit 0204 locks ticket emission closed.       : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Mark 16:19 (open:WEB) [C102.114[00-+-]]                                                  : || [C.5] 3RD_KEY   ||
// ||   :   "So then the Lord Jesus, after he had spoken to them, was received up into heaven, and sat                  : || [C.5] 3RD_TXT   ||
// ||   :    down at the right hand of God."                                                                            : || [C.5] 3RD_TXT+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
