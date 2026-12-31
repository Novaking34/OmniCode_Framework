// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Scaffold Rung 5B Monotonic Block Order  | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [REQ] M.0 INDEX ||
// || | - [M.1..M.3] [MIN/REQ] Identity & Lifecycle : Project, file, @id, @group, @layer, bounded @archetype & dates.   | || [M.0] ITEM_1    ||
// || | - [M.4..M.6] [MIN/REQ] Role, Chassis & Seams: System, role, maturity, monotonic append & block-join leaf.       | || [M.0] ITEM_2    ||
// || | - [M.7]      [MIN/REQ] Triadic V2 Seal      : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96.      | || [M.0] ITEM_3    ||
// || | - [M.8]      [STD]     Tri-Audience Purpose : Everyday Builders + Intermediate Devs + Senior/CPI-SI Agents.     | || [M.0] ITEM_4    ||
// || | - [M.9]      [STD]     @metadata_contract   : Block 1 handoff lock (`METADATA --> OPENING`) & schema tier.      | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | ---[ M.1.1: Project, File, Identity & Lifecycle Coordinates ([MIN/REQ]) ]-------------------------------------- | || [M.1.1] ID_LIFE ||
// || | - - [ Group M.1.1.a: Header Lineage & Bounded Rust Identity Ontology ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.1.1.a   ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          validator/omniscaffold/src/blocks/order.rs                                                       | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omniscaffold.blocks.order                                              | || [M.2] ID        ||
// || | @group         track7.validator.omniscaffold                                                                    | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung 5B - Monotonic Append Order Validator & `.tablet`-Aware Block Joiner                | || [M.2] LAYER     ||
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
// || | @role          Enforce Monotonic `1->2->3->4->5` Append Order & Baton `omnicheck::fmt` Block Joining            | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-5B Block Ordering & Join Leaf)               | || [M.4] MATURITY  ||
// || | @chassis       zero-external-deps | Rust 2024 std-only | zero_unsafe | repr_c | omnicheck::fmt baton            | || [M.5] PROFILE   ||
// || | @scale         O(L) single-pass block-presence bitmask (`0x00..=0x1F`) & `.tablet` monolithic T-joint join      | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=1 (Block 1) | IDEAL=5 (0x1F) | MAX=0x02 leaf baton                          | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         in: omnicheck::fmt, error, core, catalog, blocks::extract | parent: blocks/mod.rs | out: stamp   | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Rejects out-of-order (`E-SCAF-0502`) and duplicate (`E-SCAF-0503`) block appends cleanly.     | || [M.6] INVAR 2   ||
// || |                3. Batons `omnicheck::fmt::concat_template_blocks_for_family` so `.tablet` T-joints stay exact.  | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Jeremiah 36:12                                                                                 : || [Z:-1] KJV (0)  ||
// ||   :   "Then he went down into the king's house, into the scribe's chamber..." [C81.171[+-0--]]                    : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Jeremiah 36:27                                                                                 : || [Z:-1] WEB (+1) ||
// ||   :   "Then the word of Yahweh came to Jeremiah... and the words which Baruch wrote..." [C81.186[+-++-]]          : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C81.171[+-0--]] (Jeremiah 36:12) | [C81.186[+-++-]] (Jeremiah 36:27) dual-witness coords      : || [Z:-1] ANCHOR   ||
// ||   : @principle     Ordered scribe discipline appends Block K strictly after Block K-1 without skipped rooms       : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:5db4af0d37aad2fa58cd2fa7:c9016a6d3d8f634242d621b70819d8d111645256b3af0be7      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Keeps `--append-block` safe so you can never accidentally paste Block 4 onto a file  : || [M.8] HUMAN     ||
// ||   :     that only has Block 1, or paste Block 2 twice.                                                            : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Implements `detect_present_blocks`, `validate_append_order`, and               : || [M.8] INTERMED  ||
// ||   :     `join_five_blocks` delegating `.tablet` T-joint concatenation cleanly to `omnicheck::fmt`.                : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Rung-5B (`0x02`) monotonic state-machine leaf enforcing Block `1..5`  : || [M.8] ENGINE    ||
// ||   :     progression (`0x01 -> 0x03 -> 0x07 -> 0x0F -> 0x1F`) across all 21 families (`SplitFive` & `Wireframe`).  : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, bounded Rust ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.      : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Monotonic Append & Block Joiner   | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Doc | O.2 Imports | O.3 Pins | O.4 Mask & Proof | O.5 Model | O.6 Gate          || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Blocks-Order Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]--------------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Rung-5B monotonic `--append-block` validator & `.tablet`-aware 5-block joiner.    | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc       : Closed `/*! ... */` docs with `[E-SCAF-0502..0503]` order codes.    | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Downward Imports     : `omnicheck::fmt` joiners + Rung `1..5A` crate modules only.         | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Bitmask Pins         : Rev 5, leaf baton `0x02`, full 5-block presence mask `0x1F`.        | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Mask & Proof POD     : `BlockPresence` summary & 16B `OrderProofSheet`.                    | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Documentation | Z=0 THRESHOLD ]-----------------------------------------------------------------+ || [O.1] MOD_DOC   ||
// || | DOC: WHAT - Documents monotonic Block `1..5` append validation and `.tablet`-aware 5-block concatenation.       | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Batons `omnicheck::fmt::concat_template_blocks_for_family` so `.tablet` stone T-joints stay exact.  | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed Option A `/*! ... */` block keeping `cargo doc` clean.                                       | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Option A Blocks-Order Documentation ([MIN/REQ]) ]------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Inner Blocks-Order Documentation ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/*!
 * Rung 5B monotonic `--append-block` order enforcer (`0x01 -> 0x03 -> 0x07 -> 0x0F -> 0x1F`) and
 * `.tablet`-aware 5-block joiner batoning `omnicheck::fmt::concat_template_blocks_for_family`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SCAF-0502 | 249/0xF9 Bounds]`: Out-of-order append (predecessor Block `K-1` missing).
 * - `[E-SCAF-0503 | 249/0xF9 Bounds]`: Duplicate append (Block `K` already present in file).
 */                                                                                                                  // | || [O.1] MOD_DOC7  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Strict Downward Import Firewall | Z=0 FIREWALL ]-------------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Imports `omnicheck::fmt` block joiners and Rung `1..5A` crate modules only.                         | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates duplicated `.tablet` T-joint logic while keeping Rung 5B strictly downward-DAG.          | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports inside O.2.1.                                                                | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: `omnicheck::fmt` & Lower-Rung Imports ([MIN/REQ]) ]------------------------------------------------ | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Downward Order & Joiner Bindings ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
use omnicheck::fmt::{TemplateFamily, concat_template_blocks, concat_template_blocks_for_family};                     // | || [O.2] USE_FMT   ||
use crate::core::BlockSlot;                                                                                          // | || [O.2] USE_COR   ||
use crate::error::{                                                                                                  // | || [O.2] USE_ER0   ||
    DIAG_BLOCK_DUPLICATE, DIAG_BLOCK_ORDER_FAIL, ScaffoldError, ScaffoldResult,                                      // | || [O.2] USE_ER1   ||
};                                                                                                                   // | || [O.2] USE_ERE   ||
use super::extract::{BLOCKS_EXTRACT_SEALED, JSON_BLOCK_KEYS, OPEN_BLOCK_START_TAGS};                                 // | || [O.2] USE_EXT   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Order Revision, 5-Block Presence Mask & Baton Pins | Z=0 PINS ]------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Pins Rev 5, leaf baton `0x02`, sealed flag & complete 5-block presence mask (`0x1F`).               | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives `stamp` and `cli` O(1) bitmask inspection over existing files during `--append-block`.        | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Checked statically in Block 4 `A.1` const assertions.                                               | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Interface Revision & 5-Block Bitmask Pins ([MIN/REQ]) ]-------------------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Immutable Ordering Constants ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
/** Blocks-order interface ABI revision pin (`Rev 5`). */                                                            // | || [O.3] DOC_REV   ||
pub const BLOCKS_ORDER_INTERFACE_REV: u32 = 5;                                                                     // ==| || [PIN] REV=5     ||
/** Leaf baton bit assigned to `blocks::order` (`0x02`). */                                                          // | || [O.3] DOC_BTN   ||
pub const BLOCKS_ORDER_BATON: u32 = 0x02;                                                                            // | || [PIN] BTN=02    ||
/** Compile-time O(1) sealed flag for `blocks::order` (`1`). */                                                      // | || [O.3] DOC_SL    ||
pub const BLOCKS_ORDER_SEALED: u32 = if BLOCKS_EXTRACT_SEALED == 1 { 1 } else { 0 };                                 // | || [PIN] SEALED    ||
/** Full 5-Block presence bitmask (`0b1_1111 == 0x1F`). */                                                           // | || [O.3] DOC_FM    ||
pub const ALL_FIVE_BLOCKS_MASK: u8 = 0x1F;                                                                         // ==| || [PIN] ALL=0x1F  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: BlockPresence Summary & 16B ProofSheet POD | Z=0 ONTOLOGY ]--------------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `BlockPresence` 5-bit summary & 16-byte `OrderProofSheet` POD.                              | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Exposes exact present-block bits and next expected block slot cleanly to callers.                   | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Zero-heap `#[repr(C)]` PODs pinned statically in Block 4 `A.1`.                                     | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: `BlockPresence` & `OrderProofSheet` ([STD]) ]------------------------------------------------------ | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: BlockPresence & OrderProofSheet Layouts ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/** Compact 5-bit block presence summary detected inside an existing file buffer. */                                 // | || [O.4] DOC_BP    ||
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq)]                                                                // | || [O.4] BP_DRV    ||
pub struct BlockPresence {                                                                                           // | || [O.4] BP_DEF    ||
    /** Bitmask (`bit 0` = Block 1 .. `bit 4` = Block 5; `0x1F` = complete 5-Block file). */                         // | || [O.4] BP_F1     ||
    pub mask: u8,                                                                                                    // | || [O.4] BP_MSK    ||
    /** Number of detected blocks (`0..=5`). */                                                                      // | || [O.4] BP_F2     ||
    pub count: u8,                                                                                                   // | || [O.4] BP_CNT    ||
}                                                                                                                    // | || [O.4] BP_END    ||
/** Fixed 16-byte `#[repr(C)]` Proof Sheet certifying `blocks::order` Block 4 checks. */                             // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Copy, Clone, Debug, Eq, PartialEq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct OrderProofSheet {                                                                                         // | || [O.4] PS_DEF    ||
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
// ||   : For Everyday Builders: Prevents out-of-order or duplicate `--append-block` mistakes automatically.            : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Reuses `omnicheck::fmt` block joiners so `.tablet` stone seams never break.      : || [O.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-I/O Rung-5B (`0x02`) state machine over `0x00..=0x1F` block masks. : || [O.5] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Block Presence, Order & Baton Joiner      | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Presence | [B.2] Order & Join | [B.3] Status Gate | [B.4] WHY & Contract      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAV MAP ]------------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] Presence Scan    : `detect_present_blocks` across closed, open & JSON frames.      | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Order & Joiner   : `validate_append_order` & `join_five_blocks` via `omnicheck`.   | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Status Gate      : `eval_order_verdict` certifying Rung-5B readiness cleanly.      | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate : Zero-I/O Rung-5B leaf batoning `omnicheck::fmt::concat_*`.      | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Five-Block Presence Bitmask Scanner | Z=0 PRESENCE ]------------------------------------------+ || [B.1] PRESENCE  ||
// || | DOC: WHAT - Detects which of Blocks `1..=5` exist inside any closed-wall, open-border, or JSON/JSONC file.      | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Lets `omniscaffold inspect` and `--append-block` know exact file state before mutating disk.        | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Scans for `BLOCK K:`, `tag::block-k-*[]`, and `"block_k_*"` into a 5-bit `BlockPresence`.           | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: `BlockPresence` Methods & `detect_present_blocks` ([MIN/REQ]) ]------------------------------------ | || [B.1.1] SCAN    ||
// || | - - [ Group B.1.1.a: `impl BlockPresence` & `detect_present_blocks` ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
impl BlockPresence {                                                                                                 // | || [B.1] BP_IMP    ||
    /** Returns `true` when `slot` (`1..=5`) is present in `self.mask`. */                                           // | || [B.1] DOC_HAS   ||
    #[must_use]                                                                                                      // | || [B.1] MU_HAS    ||
    pub const fn has_block(self, slot: BlockSlot) -> bool {                                                          // | || [B.1] FN_HAS    ||
        (self.mask & (1u8 << slot.as_index())) != 0                                                                // ==| || [B.1] HAS_RET   ||
    }                                                                                                                // | || [B.1] FN_HASE   ||
    /** Returns the next monotonic [`BlockSlot`] to append, or `None` when 5/5 blocks exist. */                      // | || [B.1] DOC_NXT   ||
    #[must_use]                                                                                                      // | || [B.1] MU_NXT    ||
    pub const fn next_expected(self) -> Option<BlockSlot> {                                                          // | || [B.1] FN_NXT    ||
        if !self.has_block(BlockSlot::Metadata) { Some(BlockSlot::Metadata) }                                        // | || [B.1] NXT_1     ||
        else if !self.has_block(BlockSlot::Opening) { Some(BlockSlot::Opening) }                                     // | || [B.1] NXT_2     ||
        else if !self.has_block(BlockSlot::Body) { Some(BlockSlot::Body) }                                           // | || [B.1] NXT_3     ||
        else if !self.has_block(BlockSlot::Audit) { Some(BlockSlot::Audit) }                                         // | || [B.1] NXT_4     ||
        else if !self.has_block(BlockSlot::Closing) { Some(BlockSlot::Closing) }                                     // | || [B.1] NXT_5     ||
        else { None }                                                                                              // ==| || [B.1] NXT_NONE  ||
    }                                                                                                                // | || [B.1] FN_NXTE   ||
}                                                                                                                    // | || [B.1] BP_IMPE   ||
/**
 * Detects which of the 5 Universal Blocks (`1..=5`) are currently present inside `text`.
 *
 * # Arguments
 * - `text`: Existing UTF-8 file buffer to inspect read-only.
 *
 * # Returns
 * [`BlockPresence`] packing a 5-bit `mask` (`bit 0` = Block 1 .. `bit 4` = Block 5) and `count`.
 *
 * # Panics & Invariants
 * Never panics; pure zero-I/O scan across closed-wall, open-border, and JSON/JSONC markers.
 *
 * # Diagnostic & DAR Codes
 * Feeds `validate_append_order` (`[E-SCAF-0502]`, `[E-SCAF-0503]`) and `omniscaffold inspect`.
 */                                                                                                                  // | || [B.1] DOC_DPB   ||
#[must_use]                                                                                                          // | || [B.1] MU_DPB    ||
pub fn detect_present_blocks(text: &str) -> BlockPresence {                                                          // | || [B.1] FN_DPB    ||
    let mut mask = 0u8;                                                                                              // | || [B.1] DPB_M     ||
    for slot in BlockSlot::all() {                                                                                   // | || [B.1] DPB_LP    ||
        let idx = slot.as_index();                                                                                   // | || [B.1] DPB_I     ||
        let hit = text.lines().any(|line| {                                                                          // | || [B.1] DPB_H0    ||
            let t = line.trim();                                                                                     // | || [B.1] DPB_T     ||
            let banner_hit = t.contains(slot.banner_marker())                                                        // | || [B.1] DPB_BH0   ||
                && (t.starts_with("// ||") || t.starts_with("# ||") || t.starts_with("; ||")                         // | || [B.1] DPB_BH1   ||
                    || t.starts_with("/* ||") || t.starts_with("||") || t.starts_with("// ===")                      // | || [B.1] DPB_BH2   ||
                    || t.starts_with("<!-- ===") || t.starts_with("# ==="));                                         // | || [B.1] DPB_BH3   ||
            banner_hit || t.contains(OPEN_BLOCK_START_TAGS[idx]) || t.contains(JSON_BLOCK_KEYS[idx])                 // | || [B.1] DPB_BH4   ||
        });                                                                                                          // | || [B.1] DPB_HE    ||
        if hit { mask |= 1u8 << idx; }                                                                               // | || [B.1] DPB_SET   ||
    }                                                                                                                // | || [B.1] DPB_LPE   ||
    BlockPresence { mask, count: u8::try_from(mask.count_ones()).unwrap_or(0) }                                    // ==| || [B.1] DPB_RET   ||
}                                                                                                                    // | || [B.1] FN_DPBE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Monotonic Append Validator & Five-Block Baton Joiner | Z=0 ORDER ]--------------------------+ || [B.2] ORDER     ||
// || | DOC: WHAT - Enforces monotonic Block 1->2->3->4->5 appends & joins 5 blocks via `omnicheck::fmt` joiners.       | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Prevents out-of-order or duplicate block appends AND guarantees `.tablet` zero-blank-line fusion.   | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - `validate_append_order` checks `BlockPresence`; `join_five_blocks` batons `omnicheck::fmt`.         | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: `validate_append_order` & `join_five_blocks` ([MIN/REQ]) ]----------------------------------------- | || [B.2.1] ORDER   ||
// || | - - [ Group B.2.1.a: Monotonic Guard & Family-Aware 5-Block Joiner ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
/**
 * Validates that appending `target` block onto `existing_text` obeys strict monotonic ordering.
 *
 * Refuses duplicate blocks (`[E-SCAF-0503]`), refuses appending Block 1 onto an existing file
 * (`[E-SCAF-0502]`), and requires all predecessors `1..target` to be present before `target`.
 *
 * # Arguments
 * - `existing_text`: Current contents of the target file on disk.
 * - `target`: Next [`BlockSlot`] requested via `--append-block <2..5>`.
 *
 * # Returns
 * `Ok(BlockPresence)` when `target` is the exact next monotonic block, or `Err(ScaffoldError)`.
 *
 * # Panics & Invariants
 * Never panics; pure read-only check.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SCAF-0502 | Tryte5 249/0xF9 TrapBounds]`: Out-of-order append (missing predecessor).
 * - `[E-SCAF-0503 | Tryte5 249/0xF9 TrapBounds]`: Duplicate block already present.
 */                                                                                                                  // | || [B.2] DOC_VAO   ||
pub fn validate_append_order(                                                                                        // | || [B.2] FN_VAO0   ||
    existing_text: &str, target: BlockSlot,                                                                          // | || [B.2] FN_VAO1   ||
) -> ScaffoldResult<BlockPresence> {                                                                                 // | || [B.2] FN_VAO    ||
    let pres = detect_present_blocks(existing_text);                                                                 // | || [B.2] VAO_P     ||
    if pres.has_block(target) {                                                                                      // | || [B.2] VAO_DUP   ||
        return Err(ScaffoldError::new(                                                                               // | || [B.2] VAO_D0    ||
            DIAG_BLOCK_DUPLICATE,                                                                                    // | || [B.2] VAO_D1    ||
            format!(                                                                                                 // | || [B.2] VAO_D2A   ||
                "Block {} ({}) is already present in target file",                                                   // | || [B.2] VAO_D2B   ||
                target.as_num(), target.canonical_name(),                                                            // | || [B.2] VAO_D2C   ||
            ),                                                                                                       // | || [B.2] VAO_D2    ||
        ));                                                                                                          // | || [B.2] VAO_D3    ||
    }                                                                                                                // | || [B.2] VAO_DUPE  ||
    if target == BlockSlot::Metadata {                                                                               // | || [B.2] VAO_B1    ||
        return Err(ScaffoldError::new(                                                                               // | || [B.2] VAO_B10   ||
            DIAG_BLOCK_ORDER_FAIL,                                                                                   // | || [B.2] VAO_B11   ||
            "Cannot --append-block 1 onto an existing file (use --block 1 on a fresh file)",                         // | || [B.2] VAO_B12   ||
        ));                                                                                                          // | || [B.2] VAO_B1E   ||
    }                                                                                                                // | || [B.2] VAO_B1X   ||
    for prior in BlockSlot::all() {                                                                                  // | || [B.2] VAO_LP    ||
        if prior.as_num() < target.as_num() && !pres.has_block(prior) {                                              // | || [B.2] VAO_MIS   ||
            return Err(ScaffoldError::new(                                                                           // | || [B.2] VAO_M0    ||
                DIAG_BLOCK_ORDER_FAIL,                                                                               // | || [B.2] VAO_M1    ||
                format!(                                                                                             // | || [B.2] VAO_M2A   ||
                    "Cannot append Block {} before Block {} is present",                                             // | || [B.2] VAO_M2B   ||
                    target.as_num(), prior.as_num(),                                                                 // | || [B.2] VAO_M2C   ||
                ),                                                                                                   // | || [B.2] VAO_M2    ||
            ));                                                                                                      // | || [B.2] VAO_M3    ||
        }                                                                                                            // | || [B.2] VAO_MISE  ||
    }                                                                                                                // | || [B.2] VAO_LPE   ||
    Ok(pres)                                                                                                       // ==| || [B.2] VAO_RET   ||
}                                                                                                                    // | || [B.2] FN_VAOE   ||
/**
 * Concatenates 5 template blocks using `omnicheck::fmt`'s family-aware joiner cleanly.
 *
 * When `fmt_family` is `Some(fam)`, delegates directly to
 * `omnicheck::fmt::concat_template_blocks_for_family(fam, &refs)` so `.tablet` monolithic stone
 * fusion (zero blank lines between blocks) matches `omnicheck` 1:1; otherwise delegates to
 * `omnicheck::fmt::concat_template_blocks(&refs)`.
 *
 * # Arguments
 * - `fmt_family`: Optional [`TemplateFamily`] from the active `TemplateProfile`.
 * - `blocks`: Five ordered block strings `[B1, B2, B3, B4, B5]`.
 *
 * # Returns
 * Unified 5-Block UTF-8 string terminated with Unix LF (`\n`).
 *
 * # Panics & Invariants
 * Never panics; zero duplicated concatenation logic.
 *
 * # Diagnostic & DAR Codes
 * Preserves exact Option A and `.tablet` inter-block spacing expected by `omnicheck`.
 */                                                                                                                  // | || [B.2] DOC_JFB   ||
#[must_use]                                                                                                          // | || [B.2] MU_JFB    ||
pub fn join_five_blocks(fmt_family: Option<TemplateFamily>, blocks: &[String; 5]) -> String {                        // | || [B.2] FN_JFB    ||
    let refs: [&str; 5] = [                                                                                          // | || [B.2] JFB_R0    ||
        blocks[0].as_str(), blocks[1].as_str(), blocks[2].as_str(),                                                  // | || [B.2] JFB_R1A   ||
        blocks[3].as_str(), blocks[4].as_str(),                                                                      // | || [B.2] JFB_R1    ||
    ];                                                                                                               // | || [B.2] JFB_RE    ||
    match fmt_family {                                                                                               // | || [B.2] JFB_M     ||
        Some(TemplateFamily::Tablet | TemplateFamily::Frame) => {                                                    // | || [B.2] JFB_TF0   ||
            concat_template_blocks_for_family(TemplateFamily::Tablet, refs)                                          // | || [B.2] JFB_TF1   ||
        }                                                                                                            // | || [B.2] JFB_TFE   ||
        Some(fam) => concat_template_blocks_for_family(fam, refs),                                                   // | || [B.2] JFB_FAM   ||
        None => concat_template_blocks(refs),                                                                        // | || [B.2] JFB_GEN   ||
    }                                                                                                              // ==| || [B.2] JFB_ME    ||
}                                                                                                                    // | || [B.2] FN_JFBE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Order-Leaf Readiness Gate | Z=0 GATE ]---------------------------------------------------+ || [B.3] GATE      ||
// || | DOC: WHAT - Evaluates Rung-5B readiness from revision pin, lower seal & self-audit flag.                        | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Grounds Block 4 `order_proof_sheet` and Block 5 closing port on one `const fn`.                     | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Zero-heap `const fn eval_order_verdict` returning `+1`, `-1`, or `-2`.                              | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: `eval_order_verdict` ([MIN/REQ]) ]----------------------------------------------------------------- | || [B.3.1] EVAL    ||
// || | - - [ Group B.3.1.a: `eval_order_verdict` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
/**
 * Evaluates Rung-5B block-order readiness as a quad-state T4 weight (`+1`, `-1`, `-2`).
 *
 * # Arguments
 * - `rev`: Observed `blocks::order` revision (`5`).
 * - `ready`: `true` when Rung-5B self-audit passed.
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
pub const fn eval_order_verdict(rev: u32, ready: bool) -> i8 {                                                       // | || [B.3] FN_EV     ||
    if BLOCKS_ORDER_SEALED != 1 || rev != BLOCKS_ORDER_INTERFACE_REV { -2 }                                          // | || [B.3] EV_HL     ||
    else if !ready { -1 } else { 1 }                                                                               // ==| || [B.3] EV_OK     ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] CONTRACT  ||
// ||   : For Everyday Builders: Ensures blocks always append in order (1 -> 2 -> 3 -> 4 -> 5) without duplicates.      : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Reuses `omnicheck::fmt::concat_template_blocks_for_family` for `.tablet` fusion. : || [B.4] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-I/O Rung-5B leaf gating `--append-block` & `inspect` cleanly.      : || [B.4] ENGINE    ||
// ||   : @body_contract class=rust_body.lib | subsystems=3 | zero_deps=true | zero_unsafe=true | no_leak=true          : || [B.4] CONTR_1   ||
// ||   : @body_contract+ audience=tri | schema_tier=standard | subsections=3 | groups=3                                : || [B.4] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Rung-5B Order QA         | [Z:+1] AUDIT  || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Calipers | [A.2] Self-Audit | [A.3] Triad | [A.4] Tests | [A.5] Proof | [A.6]    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX (class=rust_audit.lib | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 ATRIUM ]-------------------+ || [MIN/REQ] A.0   ||
// || | - [A.1..A.3] [VERIFY]/[VALIDATE]/[ASSERT] : Calipers (`0x1F`, 16B ProofSheet), `order_self_audit` & triad gate. | || [A.0] STEP_1    ||
// || | - [A.4..A.6] [EMERGE]/[PROOF]/[WHY]       : Inline tests, 1x `order_proof_sheet` (`0x02`) & `@audit_contract`.  | || [A.0] STEP_2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers) | Z=0 VERIFY ]--------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks Rev 5, `ALL_FIVE_BLOCKS_MASK == 0x1F`, `BLOCKS_ORDER_BATON == 0x02` & 16B `OrderProofSheet`.  | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents 5-block bitmask or POD layout drift before runtime.                                        | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Static `const _: () = assert!(...)` assertions verified before runtime.                             | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Pins & POD Size Assertions ([MIN/REQ]) ]---------------------------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Const Calipers & `order_static_proof` ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(BLOCKS_ORDER_INTERFACE_REV == 5 && BLOCKS_ORDER_SEALED == 1);                                  // | || [A.1] CAL_REV   ||
const _: () = assert!(ALL_FIVE_BLOCKS_MASK == 0x1F && BLOCKS_ORDER_BATON == 0x02);                                   // | || [A.1] CAL_MSK   ||
const _: () = assert!(std::mem::size_of::<OrderProofSheet>() == 16);                                                 // | || [A.1] CAL_PS    ||
/** Certifies Rung-5B compile-time block-order invariants cleanly. */                                                // | || [A.1] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.1] MU_SP     ||
pub const fn order_static_proof() -> bool {                                                                          // | || [A.1] FN_SP     ||
    BLOCKS_ORDER_INTERFACE_REV == 5 && BLOCKS_ORDER_SEALED == 1 && ALL_FIVE_BLOCKS_MASK == 0x1F                    // ==| || [A.1] SP_RET    ||
}                                                                                                                    // | || [A.1] FN_SPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Runtime Self-Audit) | Z=0 VALIDATE ]--------------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies monotonic append accept (`1->2`), out-of-order reject (`1->3`), dup reject & `.tablet` join| || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Confirms single-block ordering and `omnicheck::fmt` joiner parity before stamping runs.             | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - `order_self_audit` runs synthetic positive and negative block buffers in memory.                    | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Runtime Order Self-Audit ([MIN/REQ]) ]------------------------------------------------------------- | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: `order_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/** Runs zero-I/O self-audit over monotonic ordering, duplicate rejection & `.tablet` fusion. */                     // | || [A.2] DOC_SA    ||
#[must_use]                                                                                                          // | || [A.2] MU_SA     ||
pub fn order_self_audit() -> bool {                                                                                  // | || [A.2] FN_SA     ||
    let b1 = "// || BLOCK 1: METADATA ||\n";                                                                         // | || [A.2] SA_B1     ||
    let tablet_blocks = ["B1\n".into(), "B2\n".into(), "B3\n".into(), "B4\n".into(), "B5\n".into()];                 // | || [A.2] SA_TB     ||
    let fused = join_five_blocks(Some(TemplateFamily::Tablet), &tablet_blocks);                                      // | || [A.2] SA_FS     ||
    order_static_proof()                                                                                             // | || [A.2] SA_1      ||
        && validate_append_order(b1, BlockSlot::Opening).is_ok()                                                     // | || [A.2] SA_2      ||
        && validate_append_order(b1, BlockSlot::Body).is_err()                                                       // | || [A.2] SA_3      ||
        && validate_append_order(b1, BlockSlot::Metadata).is_err()                                                   // | || [A.2] SA_4      ||
        && !fused.contains("\n\n")                                                                                 // ==| || [A.2] SA_5      ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Triad Gate | Z=0 TRIAD ]------------------------------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Grades Rung-5B readiness via `eval_order_verdict`.                                                  | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Supplies Block 4 `A.5` `order_proof_sheet` cleanly.                                                 | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - `const fn order_triad_gate`.                                                                        | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: `order_triad_gate` ([MIN/REQ]) ]------------------------------------------------------------------- | || [A.3.1] GATE    ||
// || | - - [ Group A.3.1.a: `order_triad_gate` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
/** Grades Rung-5B order readiness as `+1`, `-1`, or `-2`. */                                                        // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub const fn order_triad_gate(audit_ok: bool) -> i8 {                                                                // | || [A.3] FN_TG     ||
    eval_order_verdict(BLOCKS_ORDER_INTERFACE_REV, audit_ok)                                                       // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Rung-5B Block Order Signal Semantics                | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_0x1F@R20 | A.2=order_self_audit@R10 | A.3=order_triad_gate@R15 | A.4=order_tests@R5          | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Always Pass/Never Fail/Assertions/Emergence Suite | Z=0 UNIT ]--------------------+ || [A.4] UNIT      ||
// || | DOC: WHAT - Exercises presence detection, append guards & Proof Sheet under `#[cfg(test)]`.                     | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Catches any Rung-5B regression locally during `cargo test --lib`.                                   | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Targeted unit check inside `mod tests`.                                                             | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Inline Verification Suite ([STD]) ]---------------------------------------------------------------- | || [A.4.1] TESTS   ||
// || | - - [ Group A.4.1.a: `blocks::order::tests` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_T     ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] ALLOW_IT  ||
mod tests {                                                                                                          // | || [A.4] MOD_T     ||
    use super::*;                                                                                                    // | || [A.4] USE_S     ||
    #[test]                                                                                                          // | || [A.4] T1_AT     ||
    fn sec1_to_sec4_order_monotonic_and_proof_sheet() {                                                              // | || [A.4] T1_FN     ||
        let sheet = order_proof_sheet();                                                                             // | || [A.4] T1_SH     ||
        assert_eq!(sheet.earned_baton, BLOCKS_ORDER_BATON);                                                          // | || [A.4] T1_A1     ||
        let p = detect_present_blocks("// || BLOCK 1: M ||\n// || BLOCK 2: O ||\n");                                 // | || [A.4] T1_P      ||
        assert_eq!(p.next_expected(), Some(BlockSlot::Body));                                                        // | || [A.4] T1_A2     ||
    }                                                                                                                // | || [A.4] T1_END    ||
}                                                                                                                    // | || [A.4] MOD_TE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 16B Proof Sheet Synthesizer | Z=0 PROOF ]-------------------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16-byte `OrderProofSheet` certifying Rung-5B (`0x02`) in 1x pass.                       | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Consumed directly by `blocks/mod.rs` to earn bit `0x02` in `0x03`.                                  | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates static proof, self-audit & triad gate once into C-ABI `16B` POD.                          | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: `order_proof_sheet` ([MIN/REQ]) ]------------------------------------------------------------------ | || [A.5.1] SYNTH   ||
// || | - - [ Group A.5.1.a: `order_proof_sheet` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
/** Synthesizes [`OrderProofSheet`] certifying Rung-5B (`earned_baton == 0x02` when clean). */                       // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn order_proof_sheet() -> OrderProofSheet {                                                                      // | || [A.5] FN_PS     ||
    let s1 = if order_static_proof() { 1 } else { -2 };                                                              // | || [A.5] PS_S1     ||
    let sa = order_self_audit();                                                                                     // | || [A.5] PS_SA     ||
    let s2 = if sa { 1 } else { -2 };                                                                                // | || [A.5] PS_S2     ||
    let s3 = order_triad_gate(sa);                                                                                   // | || [A.5] PS_S3     ||
    let s4 = s3;                                                                                                     // | || [A.5] PS_S4     ||
    let t4 = s1.min(s2).min(s3).min(s4);                                                                             // | || [A.5] PS_T4     ||
    let ok = s1 > 0 && t4 > 0;                                                                                       // | || [A.5] PS_OK     ||
    OrderProofSheet {                                                                                                // | || [A.5] PS_R0     ||
        earned_baton: if ok { BLOCKS_ORDER_BATON } else { 0 },                                                       // | || [A.5] PS_BTN    ||
        criteria_mask: if ok { 0x000F } else { 0 },                                                                  // | || [A.5] PS_MSK    ||
        escalation_code: if ok { 0 } else { 502 },                                                                   // | || [A.5] PS_ESC    ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_SECS   ||
        validity: if s1 > 0 && s2 > 0 { 1 } else { -2 }, soundness: s3, t4_verdict: t4, reserved: 0,                 // | || [A.5] PS_TAIL   ||
    }                                                                                                              // ==| || [A.5] PS_END    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Confirms block appends never skip ahead or duplicate existing blocks.                  : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Synthesizes 16B `OrderProofSheet` releasing bit `0x02` into `blocks/mod.rs`.     : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-I/O `rust_audit.lib` batoning `omnicheck::fmt::concat_*`.          : || [A.6] ENGINE    ||
// ||   : @audit_contract class=rust_audit.lib | four_sections=true | proof_sheet=true | zero_deps=true | no_leak=true  : || [A.6] CONTR_1   ||
// ||   : @audit_contract+ audience=tri | schema_tier=standard | subsections=5 | groups=5                               : || [A.6] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=rust_closing.lib | role=library_module | AUDIT --> CLOSING) | Z=0 T4 PORT ]-------+ || [C.0] INDEX     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & Readiness : `order_ready_sheet`, `is_order_ready` & `order_status`.          | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors   : `project_order_rail_label`, `project_order_tryte5` & 4 exits.    | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Module Seal      : `ORDER_MODULE_ID`, `ORDER_CLOSING_SEALED` & Block 4 A.5 ref.     | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate      : `can_commit_order`, `commit_order_baton` & `@closing_contract`.  | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rdKey: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.      | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Readiness & Baton Probe | Z=0 EXEC ]-------------------------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `order_proof_sheet` once and exposes `is_order_ready` and `order_status`.              | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees monotonic 1->5 rules & `.tablet` joiner hold before `blocks/mod.rs` collects `0x02`.     | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Stack-only probes delegating strictly to Block 4 `A.5` `order_proof_sheet`.                         | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Readiness Handshake ([MIN/REQ]) ]------------------------------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: `order_ready_sheet`, `is_order_ready` & `order_status` ] - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/** Returns the synthesized 16-byte [`OrderProofSheet`] certifying Rung-5B ordering (`1x`). */                       // | || [C.1] DOC_SH    ||
#[must_use]                                                                                                          // | || [C.1] MU_SH     ||
pub fn order_ready_sheet() -> OrderProofSheet { order_proof_sheet() }                                                // | || [C.1] FN_SH     ||
/** Returns 16B [`OrderProofSheet`] Flight Card alias for Rung 5B (`1x`). */                                         // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn order_flight_card() -> OrderProofSheet { order_proof_sheet() }                                              // ==| || [C.1] FN_FC     ||
/** Returns `true` when Rung-5B `blocks::order` earns its `0x02` baton cleanly. */                                   // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_order_ready() -> bool { order_proof_sheet().earned_baton == BLOCKS_ORDER_BATON }                           // | || [C.1] FN_RDY    ||
/** Returns `"READY"` or `"UNAVAILABLE"` for lightweight Rung-5B diagnostics. */                                     // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn order_status() -> &'static str { if is_order_ready() { "READY" } else { "UNAVAILABLE" } }                     // | || [C.1] FN_STS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `OrderProofSheet` onto Double-Rail posture strings and Tryte5 sentinel octets.             | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps out-of-order or duplicate append faults from masking as PROCEED.                              | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - `const fn` projectors `project_order_rail_label` & `project_order_tryte5`.                          | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Quad-State Exits & Tryte5 Projectors ([MIN/REQ]) ]------------------------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: `project_order_rail_label` & `project_order_tryte5` ] - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Monotonic ordering & `.tablet` fusion verified; bit `0x02` released )               | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Read-only presence scan resting cleanly )                                           | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Closing <-- Audit <-- Body: out-of-order or duplicate append `[E-SCAF-0502]` )      | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Broken mask constant or lower seal mismatch locks Rung-5B closed )                  | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/** Projects [`OrderProofSheet`] onto its Double-Rail posture label. */                                              // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_order_rail_label(sheet: &OrderProofSheet) -> &'static str {                                     // | || [C.2] FN_PRL    ||
    if sheet.validity <= 0 || sheet.t4_verdict <= -2 { "TRIP:HALT" }                                                 // | || [C.2] PRL_H     ||
    else if sheet.t4_verdict == -1 { "THROW:ROLLBACK" }                                                              // | || [C.2] PRL_R     ||
    else if sheet.t4_verdict == 0 { "CLEAR:AWAIT" } else { "CLEAR:PROCEED" }                                       // ==| || [C.2] PRL_P     ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/** Projects [`OrderProofSheet`] onto its Track 0 Tryte5 sentinel byte (`243..=249`). */                             // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_order_tryte5(sheet: &OrderProofSheet) -> u8 {                                                   // | || [C.2] FN_PT5    ||
    if sheet.validity <= 0 || sheet.t4_verdict <= -2 { 243 } else if sheet.t4_verdict == -1 { 249 }                  // | || [C.2] PT5_HR    ||
    else if sheet.t4_verdict == 0 { 245 } else { 246 }                                                             // ==| || [C.2] PT5_AP    ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Module Seal & Proof Card Reference | Z=0 RECORD ]-----------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `ORDER_MODULE_ID` matching Block 1 `@id` & `ORDER_CLOSING_SEALED`.                        | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Anchors Rung-5B O(1) seal verification cleanly for `blocks/mod.rs`.                                 | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Static constants reconciling Block 4 `A.5` with Block 1 metadata.                                   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Identity & Closing Seal ([MIN/REQ]) ]------------------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: `ORDER_MODULE_ID` & `ORDER_CLOSING_SEALED` ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/** Canonical dot-separated module identity constant matching Block 1 `@id`. */                                      // | || [C.3] DOC_ID    ||
pub const ORDER_MODULE_ID: &str = "omnicode.track7.validator.omniscaffold.blocks.order";                             // | || [C.3] SEAL_ID   ||
/** Earned compile-time closing baton mirroring `BLOCKS_ORDER_SEALED` (`1`). */                                      // | || [C.3] DOC_SLD   ||
pub const ORDER_CLOSING_SEALED: u32 = BLOCKS_ORDER_SEALED;                                                         // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Gate & @closing_contract | Z=0 COMMIT ]-----------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law via `can_commit_order` & `commit_order_baton` + `@closing_contract`.            | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Releases bit `0x02` ONLY when `OrderProofSheet` clears `+1:PROCEED`.                                | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Zero-heap `const fn` predicates verified cleanly by `blocks/mod.rs`.                                | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Baton Emitter ([STD]) ]----------------------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: `can_commit_order` & `commit_order_baton` ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/** Pure `const` Commit Law predicate verifying whether `sheet` may release `BLOCKS_ORDER_BATON`. */                 // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_order(sheet: &OrderProofSheet) -> bool {                                                     // | || [C.4] FN_CAN    ||
    ORDER_CLOSING_SEALED == 1 && !ORDER_MODULE_ID.is_empty()                                                         // | || [C.4] CAN_1     ||
        && sheet.earned_baton == BLOCKS_ORDER_BATON && sheet.escalation_code == 0                                    // | || [C.4] CAN_2     ||
        && sheet.validity > 0 && sheet.t4_verdict > 0 && sheet.reserved == 0                                       // ==| || [C.4] CAN_3     ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/** Atomically releases Rung-5B baton `0x02` when [`can_commit_order`] holds. */                                     // | || [C.4] DOC_CMT   ||
pub const fn commit_order_baton(sheet: &OrderProofSheet) -> Result<u32, i8> {                                        // | || [C.4] FN_CMT    ||
    if can_commit_order(sheet) { Ok(sheet.earned_baton) } else { Err(sheet.t4_verdict) }                           // ==| || [C.4] CMT_RET   ||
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
// ||   : For Everyday Builders: Confirms block appends stay strictly monotonic and `.tablet` fusion stays seamless.    : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes `order_ready_sheet`, Tryte5 projectors & atomic bit `0x02` commit.     : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-I/O Rung-5B closing port batoning `omnicheck::fmt::concat_*`.      : || [C.5] ENGINE    ||
// ||   : - witness_proceed  (+1:PROCEED)  : Monotonic order & `.tablet` join clear; bit `0x02` commits cleanly.        : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Read-only presence inspection rests calmly with zero disk mutation.        : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Out-of-order or duplicate block rejected cleanly via `[E-SCAF-0502/0503]`. : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken mask constant or lower seal mismatch locks Rung-5B closed.          : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Genesis 45:3 (open:WEB) [C5.146[0+0-+]]                                                  : || [C.5] 3RD_KEY   ||
// ||   :   "Joseph said to his brothers, 'I am Joseph! Does my father still live?' His brothers couldn't               : || [C.5] 3RD_TXT   ||
// ||   :   answer him; for they were terrified at his presence."                                                       : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
