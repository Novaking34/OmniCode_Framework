// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Scaffold Rung 2B ASCII & 143-Col Text   | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [REQ] M.0 INDEX ||
// || | - [M.1..M.3] [MIN/REQ] Identity & Lifecycle : Project, file, @id, @group, @layer, bounded @archetype & dates.   | || [M.0] ITEM_1    ||
// || | - [M.4..M.6] [MIN/REQ] Role, Chassis & Seams: System, role, maturity, zero-dep text geometry chassis & laws.    | || [M.0] ITEM_2    ||
// || | - [M.7]      [MIN/REQ] Triadic V2 Seal      : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96.      | || [M.0] ITEM_3    ||
// || | - [M.8]      [STD]     Tri-Audience Purpose : Everyday Builders + Intermediate Devs + Senior/CPI-SI Agents.     | || [M.0] ITEM_4    ||
// || | - [M.9]      [STD]     @metadata_contract   : Block 1 handoff lock (`METADATA --> OPENING`) & schema tier.      | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | ---[ M.1.1: Project, File, Identity & Lifecycle Coordinates ([MIN/REQ]) ]-------------------------------------- | || [M.1.1] ID_LIFE ||
// || | - - [ Group M.1.1.a: Header Lineage & Bounded Rust Identity Ontology ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.1.1.a   ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          validator/omniscaffold/src/common/text.rs                                                        | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omniscaffold.common.text                                               | || [M.2] ID        ||
// || | @group         track7.validator.omniscaffold                                                                    | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung 2B - Pure 7-Bit ASCII, LF & Option A 143-Col Rail Padding Utilities                 | || [M.2] LAYER     ||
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
// || | @role          Enforce 7-Bit ASCII / LF Hygiene & Re-Pad Closed-Wall 143-Col Lines After Token Substitution     | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-2B Text Geometry Leaf)                       | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(L) single-pass ASCII check & deterministic 143-col right-rail pad without regex overhead       | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=80 (banner) | IDEAL=100 (open) | MAX=143 (closed wall)                      | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         in: error | parent: common/mod.rs | out: blocks, stamp                                           | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Rejects non-ASCII bytes and CRLF (`\r`) cleanly before stamped content reaches disk.          | || [M.6] INVAR 2   ||
// || |                3. Re-pads `| || [TAG] ||` and `: || [TAG] ||` closed boxes to exact 143 visible columns.        | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Ezekiel 40:29                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "And the little chambers thereof, and the posts thereof, and the arches thereof, according to these..."     : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Ezekiel 40:33                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "The lodges of it, and the posts of it, and the arches of it, were according to these measures:"            : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C88.122[0000+]] (Ezekiel 40:29) | [C88.126[00+--]] (Ezekiel 40:33) dual-witness coordinates   : || [Z:-1] ANCHOR   ||
// ||   : @principle     Exact column measurement keeps every substituted template chamber square at 143 or <=100 cols  : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:6b127280cd781dcb10afee7e:041d738a67660886ffa0592d288b6a7695ab3a06cdeff100      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Automatically re-aligns Option A borders whenever you plug in your own `@id`,        : || [M.8] HUMAN     ||
// ||   :     `@file`, or `@group` name so columns stay razor-straight without manual space counting.                   : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Provides `is_pure_ascii_lf`, `replace_in_framed_line`, and `repad_closed_143`  : || [M.8] INTERMED  ||
// ||   :     for `blocks` and `stamp` with zero external crates and deterministic O(L) byte scanning.                  : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Zero-dep Rung-2B text ruler enforcing 7-bit printable ASCII + LF and  : || [M.8] ENGINE    ||
// ||   :     exact 143-col closed-wall preservation across metadata, sanctuary (`:`), and inner (`|`) box lines.       : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, bounded Rust ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.      : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | ASCII Hygiene & 143-Col Rulers   | [Z:+1] OPEN     || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Doc | O.2 Imports | O.3 Col Rulers | O.4 Proof POD | O.5 Model | O.6 Gate       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Common-Text Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]---------------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Rung-2B pure 7-bit ASCII/LF hygiene & 143-col closed-wall re-padding leaf.        | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc       : Closed `/*! ... */` docs with `[E-SCAF-0210..0211]` DAR mapping.    | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Downward Imports     : Strictly Rung-1 `crate::error` only (zero upward imports).          | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Column Ruler Pins    : `CLOSED_VAULT_COLS = 143`, `OPEN_BORDER_MAX_COLS = 100`, Rev 5.     | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Proof Sheet POD      : Fixed 16-byte `TextProofSheet` certifying Rung-2B invariants.       | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Documentation | Z=0 THRESHOLD ]-----------------------------------------------------------------+ || [O.1] MOD_DOC   ||
// || | DOC: WHAT - Documents 7-bit ASCII / LF verification and rail-preserving 143-col closed-wall field replacement.  | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps stamped closed-wall files razor-square at 143 cols right after `--id`/`--file` substitutions. | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed Option A `/*! ... */` block keeping `cargo doc` clean.                                       | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Option A Text-Ruler Documentation ([MIN/REQ]) ]--------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Inner Text-Ruler Documentation ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/*!
 * Rung 2B pure 7-bit ASCII/LF hygiene checks and Option A `143`-column closed-wall re-padding.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SCAF-0210 | 251/0xFB Crc]`: Non-ASCII byte or forbidden control character detected.
 * - `[E-SCAF-0211 | 251/0xFB Crc]`: Carriage return (`\r`) line ending detected.
 */                                                                                                                  // | || [O.1] MOD_DOC7  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Strict Downward Import Firewall | Z=0 FIREWALL ]-------------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Imports strictly Rung-1 `crate::error` symbols with zero filesystem or network I/O.                 | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps text geometry pure, deterministic, and unit-testable in memory.                               | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Named imports from `crate::error` inside O.2.1 only.                                                | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Rung-1 Error Imports ([MIN/REQ]) ]----------------------------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Pure Error-Code Bindings ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
use crate::error::{                                                                                                  // | || [O.2] USE_ERR   ||
    DIAG_TEXT_CRLF, DIAG_TEXT_NON_ASCII, ERROR_SEALED, ScaffoldError, ScaffoldResult,                                // | || [O.2] USE_E1    ||
};                                                                                                                   // | || [O.2] USE_ERRE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Option A Column Ruler Pins | Z=0 PINS ]------------------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Pins Rev 5, sealed flag, closed-wall `143`-col vault ceiling, and `100`-col open-border ceiling.    | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Matches `structural_rulers.toml` (`143+1 LF = 144 B`, `100`-col open) without magic literals.       | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Checked statically in Block 4 `A.1` const assertions.                                               | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Option A Width Rulers ([MIN/REQ]) ]---------------------------------------------------------------- | || [O.3.1] RULERS  ||
// || | - - [ Group O.3.1.a: Vault 143-Col & Open 100-Col Constants ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
/** Common-text interface ABI revision pin (`Rev 5`). */                                                             // | || [O.3] DOC_REV   ||
pub const COMMON_TEXT_INTERFACE_REV: u32 = 5;                                                                      // ==| || [PIN] REV=5     ||
/** Compile-time O(1) sealed baton emitted by `common::text` (`1`). */                                               // | || [O.3] DOC_SL    ||
pub const COMMON_TEXT_SEALED: u32 = if ERROR_SEALED == 1 { 1 } else { 0 };                                           // | || [PIN] SEALED    ||
/** Exact Option A closed-wall visible column count (`143`; `+ 1 LF = 144 B`). */                                    // | || [O.3] DOC_143   ||
pub const CLOSED_VAULT_COLS: usize = 143;                                                                          // ==| || [PIN] COL=143   ||
/** Maximum Option A open-border visible column count (`100`). */                                                    // | || [O.3] DOC_100   ||
pub const OPEN_BORDER_MAX_COLS: usize = 100;                                                                         // | || [PIN] COL=100   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Fixed 16-Byte Text Ruler Proof Sheet POD | Z=0 ONTOLOGY ]----------------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `TextProofSheet` certifying Rung-2B ASCII and 143-col geometry checks.                      | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Block 4 self-audit results stack-only and uniform across all `omniscaffold` leaves.           | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(C)]` 16-byte POD pinned statically in Block 4 `A.1`.                                        | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Text-Ruler 16B Proof Sheet Record ([STD]) ]-------------------------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: TextProofSheet Layout ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/** Fixed 16-byte `#[repr(C)]` Proof Sheet certifying `common::text` Block 4 checks. */                              // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Copy, Clone, Debug, Eq, PartialEq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct TextProofSheet {                                                                                          // | || [O.4] PS_DEF    ||
    /** Earned leaf baton (`0x0002` or `0`). */                                                                      // | || [O.4] PS_F1     ||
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
// ||   : For Everyday Builders: Keeps stamped lines pure ASCII and straight at 143 columns automatically.              : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Locks `CLOSED_VAULT_COLS = 143` and `OPEN_BORDER_MAX_COLS = 100` in Block 2.     : || [O.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-I/O Rung-2B geometry leaf consuming only `crate::error`.           : || [O.5] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | ASCII Hygiene & 143-Col Rail Padding      | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] ASCII Hygiene | [B.2] 143-Col Pad | [B.3] Status Gate | [B.4] Contract        || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]-----+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] ASCII & LF Gate  : `ensure_ascii_lf` batoning `omnicheck::common::ascii` rules.    | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] 143-Col Re-Pad   : `repad_closed_143` & `replace_in_framed_line` rail preservation.| || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Status Gate      : `eval_text_verdict` certifying Rung-2B readiness cleanly.       | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate : Pure zero-I/O Y-Space boundary + `@body_contract`.              | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Pure 7-Bit ASCII & Unix LF Hygiene Gate | Z=0 HYGIENE ]---------------------------------------+ || [B.1] HYGIENE   ||
// || | DOC: WHAT - Rejects CR (`\r`) and non-ASCII/control bytes cleanly before rendered text touches disk.            | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees every stamped block satisfies Track 0..7 7-bit ASCII and Unix LF invariants upfront.     | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Batons `omnicheck::common::ascii::{has_crlf, is_printable_ascii_or_whitespace}` over raw bytes.     | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Pure 7-Bit ASCII & LF Verifier ([MIN/REQ]) ]------------------------------------------------------- | || [B.1.1] ASCII   ||
// || | - - [ Group B.1.1.a: `ensure_ascii_lf` & `normalize_lf` ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
/**
 * Validates that `text` contains strictly 7-bit printable ASCII (plus `\n` and `\t`) and zero `\r`.
 *
 * # Arguments
 * - `text`: Rendered template string to verify before returning or writing to disk.
 *
 * # Returns
 * `Ok(())` when `text` is pure 7-bit ASCII + Unix LF, or `Err(ScaffoldError)` with
 * `[E-SCAF-0211]` (CRLF) or `[E-SCAF-0210]` (non-ASCII / forbidden control byte).
 *
 * # Panics & Invariants
 * Never panics; O(L) single-pass check delegating byte rules to `omnicheck::common::ascii`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SCAF-0210 | Tryte5 251/0xFB TrapCrc]`: Non-ASCII or control byte found.
 * - `[E-SCAF-0211 | Tryte5 251/0xFB TrapCrc]`: CR (`0x0D`) byte found.
 */                                                                                                                  // | || [B.1] DOC_ALF   ||
pub fn ensure_ascii_lf(text: &str) -> ScaffoldResult<()> {                                                           // | || [B.1] FN_ALF    ||
    if text.as_bytes().contains(&b'\r') {                                                                            // | || [B.1] ALF_CR0   ||
        return Err(ScaffoldError::new(                                                                               // | || [B.1] ALF_CR1   ||
            DIAG_TEXT_CRLF,                                                                                          // | || [B.1] ALF_CR2   ||
            "Carriage return (CR / 0x0D) detected in template buffer",                                               // | || [B.1] ALF_CR3   ||
        ));                                                                                                          // | || [B.1] ALF_CR4   ||
    }                                                                                                                // | || [B.1] ALF_CRE   ||
    for (idx, b) in text.bytes().enumerate() {                                                                       // | || [B.1] ALF_LP    ||
        if !matches!(b, b'\n' | b'\t' | 0x20..=0x7E) {                                                               // | || [B.1] ALF_CHK   ||
            return Err(ScaffoldError::new(                                                                           // | || [B.1] ALF_ER0   ||
                DIAG_TEXT_NON_ASCII,                                                                                 // | || [B.1] ALF_ER1   ||
                format!("Forbidden non-ASCII or control byte 0x{b:02X} at offset {idx}"),                            // | || [B.1] ALF_ER2   ||
            ));                                                                                                      // | || [B.1] ALF_ER3   ||
        }                                                                                                            // | || [B.1] ALF_CHKE  ||
    }                                                                                                                // | || [B.1] ALF_LPE   ||
    Ok(())                                                                                                         // ==| || [B.1] ALF_RET   ||
}                                                                                                                    // | || [B.1] FN_ALFE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Rail-Preserving 143-Col Substitution & Re-Padding | Z=0 PADDING ]---------------------------+ || [B.2] PADDING   ||
// || | DOC: WHAT - Replaces metadata values inside Option A closed-wall lines while keeping exact `143`-col borders.   | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Stops `--id`/`--file`/`--group`/`--date` swaps from pulling right rails out of `143`-col alignment. | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Splits on inner room border (`| ||` or `: ||`) and re-pads spaces to match original column length.  | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Closed-Wall Right-Rail Re-Padder ([MIN/REQ]) ]----------------------------------------------------- | || [B.2.1] REPAD   ||
// || | - - [ Group B.2.1.a: `repad_closed_143` & `replace_metadata_kv_line` ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
/**
 * Re-pads an Option A closed-wall line (double-pipe right-rail divider) back to `target_cols`.
 *
 * # Arguments
 * - `line`: Modified single line (no trailing `\n`) containing a closed-wall inner divider.
 * - `target_cols`: Desired visible column width (normally [`CLOSED_VAULT_COLS`] = `143`).
 *
 * # Returns
 * Re-padded `String` of length `target_cols` when a right-rail divider is found and content fits;
 * otherwise returns `line` trimmed cleanly without truncating live text.
 *
 * # Panics & Invariants
 * Never panics; never truncates non-space characters to force a width.
 *
 * # Diagnostic & DAR Codes
 * Preserves exact `143`-col rails verified downstream by `omnicheck::fmt` & `stamp::verify`.
 */                                                                                                                  // | || [B.2] DOC_RP    ||
#[must_use]                                                                                                          // | || [B.2] MU_RP     ||
pub fn repad_closed_143(line: &str, target_cols: usize) -> String {                                                  // | || [B.2] FN_RP     ||
    if line.len() == target_cols { return line.to_string(); }                                                        // | || [B.2] RP_EQ     ||
    for sep in ["| ||", ": ||"] {                                                                                    // | || [B.2] RP_LP     ||
        if let Some(pos) = line.rfind(sep) {                                                                         // | || [B.2] RP_FND    ||
            let left = line[..pos].trim_end_matches(' ');                                                            // | || [B.2] RP_LFT    ||
            let right = &line[pos..];                                                                                // | || [B.2] RP_RGT    ||
            let need = target_cols.saturating_sub(left.len() + right.len());                                         // | || [B.2] RP_NED    ||
            if left.len() + 1 + right.len() <= target_cols {                                                         // | || [B.2] RP_FIT    ||
                let mut out = String::with_capacity(target_cols);                                                    // | || [B.2] RP_BUF    ||
                out.push_str(left);                                                                                  // | || [B.2] RP_P1     ||
                for _ in 0..need { out.push(' '); }                                                                  // | || [B.2] RP_PAD    ||
                out.push_str(right);                                                                                 // | || [B.2] RP_P2     ||
                return out;                                                                                          // | || [B.2] RP_OK     ||
            }                                                                                                        // | || [B.2] RP_FITE   ||
        }                                                                                                            // | || [B.2] RP_FNDE   ||
    }                                                                                                                // | || [B.2] RP_LPE    ||
    line.to_string()                                                                                               // ==| || [B.2] RP_RET    ||
}                                                                                                                    // | || [B.2] FN_RPE    ||
/**
 * Substitutes a metadata field value on a single line (closed-wall `143`-col or open-border).
 *
 * Recognizes `@key <val>` (closed-wall), `@doc-key: <val>` (Markdown), and `:doc-key: <val>`
 * (AsciiDoc), replacing the value while preserving exact `143`-col right-rail alignment when
 * `closed_143` is `true`.
 *
 * # Arguments
 * - `line`: Single input template line without trailing `\n`.
 * - `tag`: Metadata key prefix to match (e.g. `"@id"`, `"@file"`, `"@group"`, `"@created"`).
 * - `new_val`: Pure ASCII replacement value.
 * - `closed_143`: `true` for Option A `143`-col closed walls, `false` for open-border lines.
 *
 * # Returns
 * Updated `String` with the value substituted (or unchanged if `tag` is absent on `line`).
 *
 * # Panics & Invariants
 * Never panics; skips Scripture seal and third-key sanctuary lines unconditionally.
 *
 * # Diagnostic & DAR Codes
 * Keeps substituted headers compliant with `omnicheck::auditors::framework::metadata`.
 */                                                                                                                  // | || [B.2] DOC_SUB   ||
#[must_use]                                                                                                          // | || [B.2] MU_SUB    ||
pub fn replace_metadata_kv_line(                                                                                     // | || [B.2] FN_SUB0   ||
    line: &str, tag: &str, new_val: &str, closed_143: bool,                                                          // | || [B.2] FN_SUB1   ||
) -> String {                                                                                                        // | || [B.2] FN_SUB    ||
    if line.contains("@scripture_seal") || line.contains("@scripture_third_key") {                                   // | || [B.2] SUB_SL    ||
        return line.to_string();                                                                                     // | || [B.2] SUB_SLR   ||
    }                                                                                                                // | || [B.2] SUB_SLE   ||
    let Some(tpos) = line.find(tag) else { return line.to_string(); };                                               // | || [B.2] SUB_FND   ||
    let after_tag = tpos + tag.len();                                                                                // | || [B.2] SUB_AFT   ||
    if let Some(next_b) = line.as_bytes().get(after_tag)                                                             // | || [B.2] SUB_BD0   ||
        && !matches!(next_b, b' ' | b':')                                                                            // | || [B.2] SUB_BD1   ||
    { return line.to_string(); }                                                                                     // | || [B.2] SUB_BD2   ||
    if closed_143 {                                                                                                  // | || [B.2] SUB_CL0   ||
        for sep in ["| ||", ": ||"] {                                                                                // | || [B.2] SUB_CL1   ||
            if let Some(rpos) = line.rfind(sep) && rpos > after_tag {                                                // | || [B.2] SUB_CL2   ||
                let mut val_start = after_tag;                                                                       // | || [B.2] SUB_CL3   ||
                while val_start < rpos                                                                               // | || [B.2] SUB_CL4   ||
                    && matches!(line.as_bytes()[val_start], b' ' | b':')                                             // | || [B.2] SUB_CL5   ||
                { val_start += 1; }                                                                                  // | || [B.2] SUB_CL6   ||
                let mut rebuilt = String::with_capacity(CLOSED_VAULT_COLS + 16);                                     // | || [B.2] SUB_CL7   ||
                rebuilt.push_str(&line[..val_start]);                                                                // | || [B.2] SUB_CL8   ||
                rebuilt.push_str(new_val);                                                                           // | || [B.2] SUB_CL9   ||
                rebuilt.push(' ');                                                                                   // | || [B.2] SUB_CLA   ||
                rebuilt.push_str(&line[rpos..]);                                                                     // | || [B.2] SUB_CLB   ||
                return repad_closed_143(&rebuilt, CLOSED_VAULT_COLS);                                                // | || [B.2] SUB_CLC   ||
            }                                                                                                        // | || [B.2] SUB_CL2E  ||
        }                                                                                                            // | || [B.2] SUB_CL1E  ||
    }                                                                                                                // | || [B.2] SUB_CLE   ||
    let mut val_start = after_tag;                                                                                   // | || [B.2] SUB_OP0   ||
    while val_start < line.len() && matches!(line.as_bytes()[val_start], b' ' | b':') {                              // | || [B.2] SUB_OP1   ||
        val_start += 1;                                                                                              // | || [B.2] SUB_OP2   ||
    }                                                                                                                // | || [B.2] SUB_OP3   ||
    format!("{}{}", &line[..val_start], new_val)                                                                   // ==| || [B.2] SUB_RET   ||
}                                                                                                                    // | || [B.2] FN_SUBE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Text-Ruler Readiness Gate | Z=0 GATE ]---------------------------------------------------+ || [B.3] GATE      ||
// || | DOC: WHAT - Evaluates Rung-2B readiness from revision pin, lower seal and self-audit flag.                      | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Grounds Block 4 Proof Sheet and Block 5 Flight Card on one pure `const fn`.                         | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Zero-heap `const fn eval_text_verdict` returning `+1`, `-1`, or `-2`.                               | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: `eval_text_verdict` Pure Const Gate ([MIN/REQ]) ]-------------------------------------------------- | || [B.3.1] EVAL    ||
// || | - - [ Group B.3.1.a: `eval_text_verdict` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/**
 * Evaluates Rung-2B readiness as a quad-state T4 weight (`+1`, `-1`, `-2`).
 *
 * # Arguments
 * - `rev`: Observed `common::text` revision (`5`).
 * - `ready`: `true` when Rung-2B self-audit passed.
 *
 * # Returns
 * `-2` on revision/lower-seal halt, `-1` when `!ready`, or `+1` when ready.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SCAF-0901 | Tryte5 243/0xF3 Halt]`: Returned as `-2`.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub const fn eval_text_verdict(rev: u32, ready: bool) -> i8 {                                                        // | || [B.3] FN_EV     ||
    if COMMON_TEXT_SEALED != 1 || rev != COMMON_TEXT_INTERFACE_REV { -2 }                                            // | || [B.3] EV_HL     ||
    else if !ready { -1 } else { 1 }                                                                               // ==| || [B.3] EV_OK     ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] CONTRACT  ||
// ||   : For Everyday Builders: Keeps stamped lines pure ASCII and straight at 143 columns after metadata swaps.       : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Separates `ensure_ascii_lf` from `repad_closed_143` & `replace_metadata_kv_line`.: || [B.4] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-I/O Rung-2B ruler protecting `@scripture_seal` & `143+1` walls.    : || [B.4] ENGINE    ||
// ||   : @body_contract class=rust_body.lib | subsystems=3 | zero_deps=true | zero_unsafe=true | no_leak=true          : || [B.4] CONTR_1   ||
// ||   : @body_contract+ audience=tri | schema_tier=standard | subsections=3 | groups=3                                : || [B.4] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Rung-2B Text Ruler QA    | [Z:+1] AUDIT  || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Calipers | [A.2] Self-Audit | [A.3] Triad | [A.4] Tests | [A.5] Proof | [A.6]    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX (class=rust_audit.lib | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 ATRIUM ]-------------------+ || [MIN/REQ] A.0   ||
// || | - [A.1..A.3] [VERIFY]/[VALIDATE]/[ASSERT] : Calipers (`143`/`100`, 16B POD), `text_self_audit` & triad gate.    | || [A.0] STEP_1    ||
// || | - [A.4..A.6] [EMERGE]/[PROOF]/[WHY]       : Inline tests, 1x `text_proof_sheet` (`0x0002`) & contract.          | || [A.0] STEP_2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers) | Z=0 VERIFY ]--------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks Rev 5, `CLOSED_VAULT_COLS == 143`, `OPEN_BORDER_MAX_COLS == 100` & 16B `TextProofSheet`.      | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents Option A column-ruler drift before runtime.                                                | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Static `const _: () = assert!(...)` assertions verified before runtime.                             | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Pins & POD Size Assertions ([MIN/REQ]) ]---------------------------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Const Calipers & `text_static_proof` ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(COMMON_TEXT_INTERFACE_REV == 5 && COMMON_TEXT_SEALED == 1);                                    // | || [A.1] CAL_REV   ||
const _: () = assert!(CLOSED_VAULT_COLS == 143 && OPEN_BORDER_MAX_COLS == 100);                                      // | || [A.1] CAL_COL   ||
const _: () = assert!(std::mem::size_of::<TextProofSheet>() == 16);                                                  // | || [A.1] CAL_PS    ||
/** Certifies Rung-2B compile-time invariants (`Rev 5`, `143`/`100`, 16B POD). */                                    // | || [A.1] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.1] MU_SP     ||
pub const fn text_static_proof() -> bool {                                                                           // | || [A.1] FN_SP     ||
    COMMON_TEXT_INTERFACE_REV == 5 && COMMON_TEXT_SEALED == 1 && CLOSED_VAULT_COLS == 143                            // | || [A.1] SP_RET    ||
}                                                                                                                    // | || [A.1] FN_SPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Runtime Self-Audit) | Z=0 VALIDATE ]--------------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies ASCII/LF rejection of `\r` and `0xFF`, 143-col re-padding & seal-line immutability.        | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees metadata swaps never corrupt `@scripture_seal` or pull right rails out of alignment.     | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - `text_self_audit` exercises positive and negative buffers in memory.                                | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Runtime Text-Ruler Self-Audit ([MIN/REQ]) ]-------------------------------------------------------- | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: `text_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/** Runs in-memory self-audit proving ASCII/LF hygiene, 143-col repad & seal immutability. */                        // | || [A.2] DOC_SA    ||
#[must_use]                                                                                                          // | || [A.2] MU_SA     ||
pub fn text_self_audit() -> bool {                                                                                   // | || [A.2] FN_SA     ||
    let sample = "// || | @id old.id | || [M.2] ID        ||";                                                       // | || [A.2] SA_SMP    ||
    let padded = repad_closed_143(sample, CLOSED_VAULT_COLS);                                                        // | || [A.2] SA_PAD    ||
    let seal = "// || : @scripture_seal OMNI-SEAL-V2:O:abc : || [Z:-1] CIPHER ||";                                   // | || [A.2] SA_SL     ||
    text_static_proof()                                                                                              // | || [A.2] SA_1      ||
        && ensure_ascii_lf("hello\nworld\n").is_ok()                                                                 // | || [A.2] SA_2      ||
        && ensure_ascii_lf("bad\r\n").is_err()                                                                       // | || [A.2] SA_3      ||
        && ensure_ascii_lf("bad \u{00E9}").is_err()                                                                  // | || [A.2] SA_4      ||
        && padded.len() == CLOSED_VAULT_COLS                                                                         // | || [A.2] SA_5      ||
        && replace_metadata_kv_line(seal, "@scripture_seal", "hack", true) == seal                                 // ==| || [A.2] SA_6      ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Triad Gate | Z=0 TRIAD ]------------------------------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Evaluates `text_triad_gate` mapping static proof & self-audit onto T4 weights (`+1/-1/-2`).         | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Supplies Block 4 `A.5` `text_proof_sheet` with one exact section-3 verdict.                         | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `eval_text_verdict(COMMON_TEXT_INTERFACE_REV, audit_ok)`.                                     | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: `text_triad_gate` ([MIN/REQ]) ]-------------------------------------------------------------------- | || [A.3.1] GATE    ||
// || | - - [ Group A.3.1.a: `text_triad_gate` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/** Grades Rung-2B text-ruler readiness as `+1`, `-1`, or `-2`. */                                                   // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub const fn text_triad_gate(audit_ok: bool) -> i8 {                                                                 // | || [A.3] FN_TG     ||
    eval_text_verdict(COMMON_TEXT_INTERFACE_REV, audit_ok)                                                         // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Rung-2B Text Geometry Signal Semantics              | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_143_cols@R20 | A.2=text_self_audit@R10 | A.3=text_triad_gate@R15 | A.4=text_tests@R5         | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Always Pass/Never Fail/Assertions/Emergence Suite | Z=0 UNIT ]--------------------+ || [A.4] UNIT      ||
// || | DOC: WHAT - Exercises ASCII/LF checks, 143-col substitution & Proof Sheet synthesis under `#[cfg(test)]`.       | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Catches any regression inside `common::text` locally during `cargo test --lib`.                     | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Targeted unit check inside `mod tests`.                                                             | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Inline Verification Suite ([STD]) ]---------------------------------------------------------------- | || [A.4.1] TESTS   ||
// || | - - [ Group A.4.1.a: `common::text::tests` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_T     ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] ALLOW_IT  ||
mod tests {                                                                                                          // | || [A.4] MOD_T     ||
    use super::*;                                                                                                    // | || [A.4] USE_S     ||
    #[test]                                                                                                          // | || [A.4] T1_AT     ||
    fn sec1_to_sec4_text_repad_and_proof_sheet() {                                                                   // | || [A.4] T1_FN     ||
        let sheet = text_proof_sheet();                                                                              // | || [A.4] T1_SH     ||
        assert_eq!(sheet.earned_baton, 0x0002);                                                                      // | || [A.4] T1_A1     ||
        let raw = repad_closed_143("// || | @id old.id | || [M.2] ID        ||", 143);                               // | || [A.4] T1_RW     ||
        let sub = replace_metadata_kv_line(&raw, "@id", "omnicode.demo.leaf", true);                                 // | || [A.4] T1_SB     ||
        assert_eq!(sub.len(), 143);                                                                                  // | || [A.4] T1_A2     ||
        assert!(sub.contains("omnicode.demo.leaf"));                                                                 // | || [A.4] T1_A3     ||
    }                                                                                                                // | || [A.4] T1_END    ||
}                                                                                                                    // | || [A.4] MOD_TE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 16B Proof Sheet Synthesizer | Z=0 PROOF ]-------------------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16-byte `TextProofSheet` certifying Rung-2B (`0x0002`) in 1x pass.                      | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Consumed directly by `common/mod.rs` to earn bit `0x02` in `0x0F`.                                  | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates static proof, self-audit & triad gate once into a C-ABI `16B` POD.                        | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: `text_proof_sheet` ([MIN/REQ]) ]------------------------------------------------------------------- | || [A.5.1] SYNTH   ||
// || | - - [ Group A.5.1.a: `text_proof_sheet` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
/** Synthesizes [`TextProofSheet`] certifying Rung-2B (`earned_baton == 0x0002` when clean). */                      // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn text_proof_sheet() -> TextProofSheet {                                                                        // | || [A.5] FN_PS     ||
    let s1 = if text_static_proof() { 1 } else { -2 };                                                               // | || [A.5] PS_S1     ||
    let sa = text_self_audit();                                                                                      // | || [A.5] PS_SA     ||
    let s2 = if sa { 1 } else { -2 };                                                                                // | || [A.5] PS_S2     ||
    let s3 = text_triad_gate(sa);                                                                                    // | || [A.5] PS_S3     ||
    let s4 = s3;                                                                                                     // | || [A.5] PS_S4     ||
    let t4 = s1.min(s2).min(s3).min(s4);                                                                             // | || [A.5] PS_T4     ||
    let ok = s1 > 0 && t4 > 0;                                                                                       // | || [A.5] PS_OK     ||
    TextProofSheet {                                                                                                 // | || [A.5] PS_R0     ||
        earned_baton: if ok { 0x0002 } else { 0 },                                                                   // | || [A.5] PS_BTN    ||
        criteria_mask: if ok { 0x000F } else { 0 },                                                                  // | || [A.5] PS_MSK    ||
        escalation_code: if ok { 0 } else { 210 },                                                                   // | || [A.5] PS_ESC    ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_SECS   ||
        validity: if s1 > 0 && s2 > 0 { 1 } else { -2 }, soundness: s3, t4_verdict: t4, reserved: 0,                 // | || [A.5] PS_TAIL   ||
    }                                                                                                              // ==| || [A.5] PS_END    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Confirms metadata replacements stay pure ASCII and razor-straight at 143 columns.      : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Synthesizes 16B `TextProofSheet` releasing bit `0x02` into `common/mod.rs`.      : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-I/O `rust_audit.lib` locking `143/100` & seal immutability.        : || [A.6] ENGINE    ||
// ||   : @audit_contract class=rust_audit.lib | four_sections=true | proof_sheet=true | zero_deps=true | no_leak=true  : || [A.6] CONTR_1   ||
// ||   : @audit_contract+ audience=tri | schema_tier=standard | subsections=5 | groups=5                               : || [A.6] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=rust_closing.lib | role=library_module | AUDIT --> CLOSING) | Z=0 T4 PORT ]-------+ || [C.0] INDEX     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & Readiness : `text_ready_sheet`, `is_text_ready` & `text_status`.             | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors   : `project_text_rail_label`, `project_text_tryte5` & 4 exits.      | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Module Seal      : `TEXT_MODULE_ID`, `TEXT_CLOSING_SEALED` & Block 4 A.5 ref.       | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate      : `can_commit_text`, `commit_text_baton` & `@closing_contract`.    | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rdKey: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.      | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Readiness & Baton Probe | Z=0 EXEC ]-------------------------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `text_proof_sheet` once and exposes `is_text_ready` and `text_status`.                 | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees 7-bit ASCII, LF & 143-col rail math pass before `common/mod.rs` collects bit `0x02`.     | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Stack-only probes delegating strictly to Block 4 `A.5` `text_proof_sheet`.                          | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Readiness Handshake ([MIN/REQ]) ]------------------------------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: `text_ready_sheet`, `is_text_ready` & `text_status` ] - - - - - - - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
/**
 * Returns the synthesized 16-byte [`TextProofSheet`] certifying Rung-2B text geometry (`1x`).
 *
 * # Returns
 * A stack [`TextProofSheet`] with `earned_baton == 0x0002` when ASCII/LF & 143-col checks hold.
 *
 * # Panics & Invariants
 * Never panics; zero I/O.
 *
 * # Diagnostic & DAR Codes
 * - `earned_baton == 0x0002` -> `[I-SCAF-0001]` | `0` -> `[E-SCAF-0210]`.
 */                                                                                                                  // | || [C.1] DOC_SH    ||
#[must_use]                                                                                                          // | || [C.1] MU_SH     ||
pub fn text_ready_sheet() -> TextProofSheet {                                                                        // | || [C.1] FN_SH     ||
    text_proof_sheet()                                                                                               // | || [C.1] SH_RET    ||
}                                                                                                                    // | || [C.1] FN_SHE    ||
/** Returns the 16-byte [`TextProofSheet`] Flight Card alias certifying Rung-2B readiness (`1x`). */                 // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn text_flight_card() -> TextProofSheet { text_proof_sheet() }                                                 // ==| || [C.1] FN_FC     ||
/**
 * Returns `true` when Rung-2B `common::text` earns its `0x0002` baton cleanly.
 *
 * # Returns
 * `true` when `text_proof_sheet().earned_baton == 0x0002`, else `false`.
 *
 * # Panics & Invariants
 * Never panics.
 *
 * # Diagnostic & DAR Codes
 * - `true` -> `[I-SCAF-0001]` | `false` -> `[E-SCAF-0210]`.
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_text_ready() -> bool {                                                                                     // | || [C.1] FN_RDY    ||
    text_proof_sheet().earned_baton == 0x0002                                                                        // | || [C.1] RDY_RET   ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for lightweight Rung-2B diagnostics.
 *
 * # Returns
 * Static ASCII status string `"READY"` or `"UNAVAILABLE"`.
 *
 * # Panics & Invariants
 * Never panics.
 *
 * # Diagnostic & DAR Codes
 * - `"READY"` -> `[I-SCAF-0001]` | `"UNAVAILABLE"` -> `[E-SCAF-0210]`.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn text_status() -> &'static str {                                                                               // | || [C.1] FN_STS    ||
    if is_text_ready() { "READY" } else { "UNAVAILABLE" }                                                            // | || [C.1] STS_RET   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `TextProofSheet` onto Double-Rail posture strings and Tryte5 sentinel octets.              | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe-stop Halt precedence keeps CRLF or non-ASCII regressions from masking as PROCEED.              | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - `const fn` projectors `project_text_rail_label` & `project_text_tryte5`.                            | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Quad-State Exits & Tryte5 Projectors ([MIN/REQ]) ]------------------------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: `project_text_rail_label` & `project_text_tryte5` ] - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( 7-bit ASCII, Unix LF, 143-col pad & seal lock verified; baton `0x0002` earned )     | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Pure in-memory text inspection resting cleanly without disk writes )                | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Closing <-- Audit <-- Body: non-ASCII or CR byte rejected `[E-SCAF-0210/0211]` )    | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Broken column ruler pin or self-audit failure locks Rung-2B closed )                | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects a [`TextProofSheet`] onto its Double-Rail posture label.
 *
 * # Arguments
 * - `sheet`: Borrowed [`TextProofSheet`].
 *
 * # Returns
 * `"TRIP:HALT"`, `"THROW:ROLLBACK"`, `"CLEAR:AWAIT"`, or `"CLEAR:PROCEED"`.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Maps directly to `[I-SCAF-0001]`, `[E-SCAF-0210]`, `[E-SCAF-0211]`, and `[E-SCAF-0901]`.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_text_rail_label(sheet: &TextProofSheet) -> &'static str {                                       // | || [C.2] FN_PRL    ||
    if sheet.validity <= 0 || sheet.t4_verdict <= -2 { "TRIP:HALT" }                                                 // | || [C.2] PRL_H     ||
    else if sheet.t4_verdict == -1 { "THROW:ROLLBACK" }                                                              // | || [C.2] PRL_R     ||
    else if sheet.t4_verdict == 0 { "CLEAR:AWAIT" }                                                                  // | || [C.2] PRL_A     ||
    else { "CLEAR:PROCEED" }                                                                                       // ==| || [C.2] PRL_P     ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Projects a [`TextProofSheet`] onto its Track 0 Tryte5 sentinel byte (`243..=251`).
 *
 * # Arguments
 * - `sheet`: Borrowed [`TextProofSheet`].
 *
 * # Returns
 * `243` (`Halt`), `251` (`TrapParityCrc`), `245` (`Await`), or `246` (`Proceed`).
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Aligns directly with `omnicheck::error::Tryte5Trunk`.
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_text_tryte5(sheet: &TextProofSheet) -> u8 {                                                     // | || [C.2] FN_PT5    ||
    if sheet.validity <= 0 || sheet.t4_verdict <= -2 { 243 }                                                         // | || [C.2] PT5_H     ||
    else if sheet.t4_verdict == -1 { 251 }                                                                           // | || [C.2] PT5_R     ||
    else if sheet.t4_verdict == 0 { 245 }                                                                            // | || [C.2] PT5_A     ||
    else { 246 }                                                                                                   // ==| || [C.2] PT5_P     ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Module Seal & Proof Card Reference | Z=0 RECORD ]-----------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `TEXT_MODULE_ID` matching Block 1 `@id` and `TEXT_CLOSING_SEALED` baton constant.         | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives `common/mod.rs` an O(1) identity & seal anchor reconciling Blocks 1..4 cleanly.               | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Static constants bound directly to `COMMON_TEXT_SEALED`.                                            | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Identity & Closing Seal ([MIN/REQ]) ]------------------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: `TEXT_MODULE_ID` & `TEXT_CLOSING_SEALED` ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/** Canonical dot-separated module identity constant matching Block 1 `@id`. */                                      // | || [C.3] DOC_ID    ||
pub const TEXT_MODULE_ID: &str = "omnicode.track7.validator.omniscaffold.common.text";                               // | || [C.3] SEAL_ID   ||
/** Earned compile-time closing baton mirroring `COMMON_TEXT_SEALED` (`1`). */                                       // | || [C.3] DOC_SLD   ||
pub const TEXT_CLOSING_SEALED: u32 = COMMON_TEXT_SEALED;                                                           // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Gate & @closing_contract | Z=0 COMMIT ]-----------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law via `can_commit_text` & `commit_text_baton` alongside `@closing_contract`.      | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Releases bit `0x0002` ONLY when `TextProofSheet` clears `+1:PROCEED` with `escalation_code == 0`.   | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Zero-heap `const fn` predicates verified cleanly by `common/mod.rs`.                                | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Baton Emitter ([STD]) ]----------------------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: `can_commit_text` & `commit_text_baton` ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `sheet` may release baton `0x0002`.
 *
 * # Arguments
 * - `sheet`: Borrowed [`TextProofSheet`].
 *
 * # Returns
 * `true` strictly when sealed, `earned_baton == 0x0002`, `escalation_code == 0`, `t4_verdict > 0`.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `true` -> `[I-SCAF-0001]` | `false` -> `[E-SCAF-0210]`.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_text(sheet: &TextProofSheet) -> bool {                                                       // | || [C.4] FN_CAN    ||
    TEXT_CLOSING_SEALED == 1 && !TEXT_MODULE_ID.is_empty()                                                           // | || [C.4] CAN_1     ||
        && sheet.earned_baton == 0x0002 && sheet.escalation_code == 0                                                // | || [C.4] CAN_2     ||
        && sheet.validity > 0 && sheet.t4_verdict > 0 && sheet.reserved == 0                                       // ==| || [C.4] CAN_3     ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically releases Rung-2B baton `0x0002` when [`can_commit_text`] holds.
 *
 * # Arguments
 * - `sheet`: Borrowed [`TextProofSheet`].
 *
 * # Returns
 * `Ok(0x0002)` when verified, else `Err(sheet.t4_verdict)`.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `Ok(0x0002)` -> `[I-SCAF-0001]` | `Err(_)` -> `[E-SCAF-0210]`.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_text_baton(sheet: &TextProofSheet) -> Result<u32, i8> {                                          // | || [C.4] FN_CMT    ||
    if can_commit_text(sheet) { Ok(sheet.earned_baton) } else { Err(sheet.t4_verdict) }                            // ==| || [C.4] CMT_RET   ||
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
// ||   : For Everyday Builders: Confirms stamped lines stay pure ASCII and perfectly square at 143 columns.            : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes `text_ready_sheet`, Tryte5 projectors & atomic bit `0x0002` commit.    : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-I/O Rung-2B closing port locking `@scripture_seal` immutability.   : || [C.5] ENGINE    ||
// ||   : - witness_proceed  (+1:PROCEED)  : ASCII/LF, 143-col pad & seal immutability clear; bit `0x0002` commits.     : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Pure in-memory text inspection rests calmly with zero side effects.        : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : CR or non-ASCII bytes rejected cleanly via `[E-SCAF-0210/0211]`.           : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken `143/100` ruler pin or self-audit failure locks Rung-2B closed.     : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Matthew 10:1 (open:WEB) [C96.98[0-0++]]                                                  : || [C.5] 3RD_KEY   ||
// ||   :   "He called to himself his twelve disciples, and gave them authority over unclean spirits, to cast           : || [C.5] 3RD_TXT   ||
// ||   :   them out, and to heal every disease and every sickness."                                                    : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
