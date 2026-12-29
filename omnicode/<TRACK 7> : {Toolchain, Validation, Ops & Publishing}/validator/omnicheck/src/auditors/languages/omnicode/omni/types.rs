// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Wing 7C .omni Auditor Types Leaf        | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/auditors/languages/omnicode/omni/types.rs                                | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.auditors.languages.omnicode.omni.types                       | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck.auditors.languages.omnicode.omni                                      | || [M.2] GROUP     ||
// || | @layer         Track 7 Wing 7C (`0x0001`) - Native `.omni` Assembly Auditor Types & DAR Constants (`0x01`)      | || [M.2] LAYER     ||
// || | @archetype     rust_lib | rust_auditor | std_only | zero_deps | zero_unsafe | tier_1_working                    | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ rust_vault_module ] | Option A 143+1 LF = 144 B | Rust 2024                           | || [M.2] ONTOLOGY  ||
// || | - - [ Group M.1.1.b: Version, Coordinate & Provenance ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.b   ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-27                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-27                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Rust Seams ([MIN/REQ]) ]------------------------------------ | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Clean-Room Track 7 Validator (`omnicheck` Wing 7C Native `.omni` Capsule)               | || [M.4] SYSTEM    ||
// || | @role          Define `.omni` Auditor Identity, Live-Metadata / Lane / Modal-Bang Models & `DIAG_OMNI_ASM_*`    | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Wing-7C `.omni` Types Leaf)                       | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(1) stack POD contracts & `16B` Proof Sheet across `.omni` assembly objects & `root.omni`       | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0x01 (types) | IDEAL=Rung-1 .omni Living Grammar | MAX=All Track .omni      | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: omni/mod.rs | below: Rungs 1..6 (`0x007F`) | out: omni/scan.rs, omni/verify, omni_tape   | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Models `.omni` live-code Block 1 transitions (`-->`, `==>`), lanes, modal bangs & W^X rules.  | || [M.6] INVAR 2   ||
// || |                3. Pins `OMNI_AUDITOR_ID`, `OmniScanOutcome`, and `DIAG_OMNI_ASM_0101..0104` cleanly.            | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv 2 Kings 1:18                                                                                   : || [Z:-1] KJV (0)  ||
// ||   :   "Now the rest of the acts of Ahaziah which he did, are they not written in the book of the chronicles of    : || [Z:-1] KJV_TXT  ||
// ||   :    the kings of Israel?"                                                                                      : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web 2 Kings 16:19                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "Now the rest of the acts of Ahaz which he did, aren't they written in the book of the chronicles of the    : || [Z:-1] WEB_TXT  ||
// ||   :    kings of Judah?"                                                                                           : || [Z:-1] WEB_TXT+ ||
// ||   :   Coordinates: [C39.74[-++-+]] (2 Kings 1:18) | [C41.19[--+-0]] (2 Kings 16:19) dual-witness coordinates      : || [Z:-1] ANCHOR   ||
// ||   : @principle     Native `.omni` types treat Block 1 declarations as live structural code, never mere decoration : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:75a6464918cc83f1b157a451:b69d512d0dff0715294d961aeaf9ab56acc7874262e22e89      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Names the native building blocks of `.omni` assembly files -- live Block 1 metadata, : || [M.8] HUMAN     ||
// ||   :     arrow transitions, lanes (`x`/`y`/`z`/`v`), and W^X safety without freezing experimental syntax.          : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Centralizes `OMNI_AUDITOR_ID`, `OmniClassTier`, `OmniScanOutcome`, and modal   : || [M.8] INTERMED  ||
// ||   :     delimiter counters shared cleanly between `omni::scan` and `omni::verify`.                                : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Wing-7C `.omni` types leaf (`0x01`) binding `DIAG_OMNI_ASM_*`         : || [M.8] ENGINE    ||
// ||   :     (`0101..0104`), 12B FlightCard & 16B ProofSheet PODs strictly downward over Rungs `1..6` (`0x007F`).      : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, native `.omni` taxonomy, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.    : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Native `.omni` Assembly Taxonomy   | [Z:+1] OPEN   || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | [O.1] Module Doc | [O.2] Imports | [O.3] Pins | [O.4] Ontology & PODs | [O.5..6]    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index (class=rust_opening.lib | O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]--------------+ || [MIN/REQ] O.0   ||
// || | - [O.1] Module Doc  : Inner `/*! ... */` documentation for Wing-7C `omnicode::omni::types`.                     | || [O.0] ITEM_1    ||
// || | - [O.2] Imports     : Downward Rung-1 `error` imports (`DIAG_OMNI_ASM_*`, `Tryte5Trunk`, `ERROR_SEALED`).       | || [O.0] ITEM_2    ||
// || | - [O.3] Pins        : Rev 5, leaf baton `0x01`, `OMNI_SPATIAL_OPENERS`, `OMNI_LANE_OPS` & module IDs.           | || [O.0] ITEM_3    ||
// || | - [O.4] Ontology    : `OmniLeafStatus`, `OmniScanOutcome`, 12B Flight Card & 16B Proof Sheet PODs.              | || [O.0] ITEM_4    ||
// || | - [O.5..6] Posture  : Tri-Audience mental model and `@intake_posture` gate into Block 3.                        | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module-Level Rustdoc Header | Z=0 DOCS ]---------------------------------------------------------------+ || [O.1] MOD_DOC   ||
// || | DOC: WHAT - Documents Wing-7C `omnicode::omni::types` symbolic assembly taxonomy and proof PODs.                | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Anchors `.omni` Level-1 IR constants, modal bang tiers, and coded DAR `0101..0104` in one leaf.     | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Inner `/*! ... */` module rustdoc inspected cleanly under `cargo doc -D warnings`.                  | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Inner Module Documentation ([MIN/REQ]) ]----------------------------------------------------------- | || [O.1.1] DOC     ||
// || | - - [ Group O.1.1.a: `omnicode::omni::types` Module Rustdoc ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/*!
 * Taxonomy, operator tables, scan outcomes, and C-ABI proof PODs for native `.omni` symbolic
 * assembly verification inside Wing 7C (`auditors::languages::omnicode::omni::types`).
 *
 * # Purpose
 * Declares immutable Rev-5 pins, spatial container delimiter constants, Tier-0/1 directional and
 * border-cast lane operator tables, quad-state `OmniLeafStatus`, read-only `OmniScanOutcome`, and
 * zero-padding 12B/16B `#[repr(C)]` PODs consumed strictly downward by `scan`, `verify`, and hub.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0101 | Tryte5 244/0xF4 Rollback]`: Missing/malformed directional transition or lane.
 * - `[E-OMNI-0102 | Tryte5 244/0xF4 Rollback]`: Malformed modal bang guard or container pairing.
 * - `[E-OMNI-0103 | Tryte5 243/0xF3 Halt]`: `W^X` `#!` shebang or class/schema mismatch.
 * - `[E-OMNI-0104 | Tryte5 243/0xF3 Halt]`: `.omni` auditor self-audit or Proof Sheet fault.
 */                                                                                                                  // | || [O.1] MOD_DOCE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Approved Downward Crate Imports | Z=0 IMPORTS ]--------------------------------------------------------+ || [O.2] IMPORTS   ||
// || | DOC: WHAT - Imports Rung-1 `ERROR_SEALED`, `Tryte5Trunk`, and `DIAG_OMNI_ASM_*` (`0101..0104`).                 | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `omni::types` strictly downward over Rung 1 with zero external or upward coupling.            | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named re-exports only (`zero_deps`, zero glob imports).                                    | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Rung-1 Error & DAR Code Imports ([MIN/REQ]) ]------------------------------------------------------ | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Downward `crate::error` Re-Exports ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
pub use crate::error::{                                                                                              // | || [O.2] USE_ER0   ||
    DIAG_OMNI_ASM_MODAL_OR_CONTAINER, DIAG_OMNI_ASM_SELF_AUDIT_HALT,                                                 // | || [O.2] USE_ER1   ||
    DIAG_OMNI_ASM_TRANSITION_OR_LANE, DIAG_OMNI_ASM_WX_OR_CLASS, ERROR_SEALED, Tryte5Trunk,                          // | || [O.2] USE_ER2   ||
};                                                                                                                   // | || [O.2] USE_ERE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Revision, Leaf Baton, Operator Tables & IDs | Z=0 CONSTANTS ]--------------------------------+ || [O.3] PINS      ||
// || | DOC: WHAT - Locks Rev 5, leaf baton `0x01`, capsule bit `0x0001`, lane ops, and canonical IDs.                  | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives scanner, verifier, and hub one zero-drift SSOT for native `.omni` assembly rules.             | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Static `pub const` pins verified compile-time by Block 4 `A.1` calipers.                            | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Revision, Baton, Operator Tables & Identity Pins ([MIN/REQ]) ]------------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Immutable `.omni` Assembly Constants ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
/**
 * Interface revision pin locked by Wing-7C `omni::types` (`Rev 5`).
 *
 * # Value & Invariants
 * Fixed to `5u32`; verified at compile time in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0104 | Tryte5 243/0xF3 Halt]`: Revision drift halts leaf commit.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const OMNI_TYPES_INTERFACE_REV: u32 = 5;                                                                       // ==| || [PIN] REV=5     ||
/**
 * Intra-capsule leaf baton bit owned by `omni::types` (`0x01`).
 *
 * # Value & Invariants
 * Disjoint bit `0x01` OR-ed with `scan` (`0x02`) and `verify` (`0x04`) into `0x07`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0104 | Tryte5 243/0xF3 Halt]`: Unset bit blocks `omni/mod.rs` rollup.
 */                                                                                                                  // | || [O.3] DOC_BTN   ||
pub const OMNI_TYPES_BATON_BIT: u32 = 0x01;                                                                        // ==| || [PIN] BIT=0x01  ||
/**
 * Wing-7C capsule baton bit assigned to `omnicode::omni` (`0x0001`).
 *
 * # Value & Invariants
 * Lowest bit of the 6-bit `OMNICODE_FULL_CHILD_MASK` (`0x003F`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0701 | Tryte5 243/0xF3 Halt]`: Missing bit blocks `omnicode/mod.rs` Wing `0x0200`.
 */                                                                                                                  // | || [O.3] DOC_CAP   ||
pub const OMNI_CAPSULE_BATON_BIT: u32 = 0x0001;                                                                    // ==| || [PIN] CAP=0x01  ||
/**
 * Canonical native `.omni` auditor identifier registered in `OMNICODE_AUDITORS`.
 *
 * # Value & Invariants
 * Fixed dot-separated identifier `"omnicode.track7.validator.omnicheck.auditors.omni"`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0104 | Tryte5 243/0xF3 Halt]`: Non-empty invariant pinned statically in Block 4.
 */                                                                                                                  // | || [O.3] DOC_AID   ||
pub const OMNI_AUDITOR_ID: &str = "omnicode.track7.validator.omnicheck.auditors.omni";                             // ==| || [PIN] AUD_ID    ||
/**
 * Canonical dot-separated module identifier for `omni::types` matching Block 1 `@id`.
 *
 * # Value & Invariants
 * Fixed string `"omnicode.track7.validator.omnicheck.auditors.languages.omnicode.omni.types"`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0104 | Tryte5 243/0xF3 Halt]`: Checked for uniqueness in `omni/mod.rs`.
 */                                                                                                                  // | || [O.3] DOC_MID   ||
pub const OMNI_TYPES_MODULE_ID: &str =                                                                               // | || [O.3] MID_0     ||
    "omnicode.track7.validator.omnicheck.auditors.languages.omnicode.omni.types";                                  // ==| || [PIN] MOD_ID    ||
/**
 * Canonical Tier-1 border-cast lane operators recognized in `.omni` symbolic assembly (`12`).
 *
 * # Value & Invariants
 * Covers `[&]`, `[&!]`, `[|]`, `[|!]`, `[-->]`, `[<--]`, `[<=>]`, `[--^]`, `[--v]`, `[::]`,
 * `[:=]`, and `[=:]`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0101 | Tryte5 244/0xF4 Rollback]`: Tracks structured lane operator presence.
 */                                                                                                                  // | || [O.3] DOC_LNS   ||
pub const OMNI_LANE_OPERATORS: [&str; 12] = [                                                                        // | || [O.3] LNS_0     ||
    "[&]", "[&!]", "[|]", "[|!]", "[-->]", "[<--]",                                                                  // | || [O.3] LNS_1     ||
    "[<=>]", "[--^]", "[--v]", "[::]", "[:=]", "[=:]",                                                               // | || [O.3] LNS_2     ||
];                                                                                                                 // ==| || [PIN] LANE_OPS  ||
/**
 * Canonical Tier-0/1 directional and causal transition operators in `.omni` assembly (`10`).
 *
 * # Value & Invariants
 * Covers `-->`, `<--`, `<=>`, `--^`, `--v`, `<--!`, `!-->`, `:=`, `=:`, and `::`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0101 | Tryte5 244/0xF4 Rollback]`: Verified alongside `rules.flow_operators`.
 */                                                                                                                  // | || [O.3] DOC_FLW   ||
pub const OMNI_FLOW_OPERATORS: [&str; 10] = [                                                                        // | || [O.3] FLW_0     ||
    "-->", "<--", "<=>", "--^", "--v", "<--!", "!-->", ":=", "=:", "::",                                             // | || [O.3] FLW_1     ||
];                                                                                                                 // ==| || [PIN] FLOW_OPS  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Quad-State Status, Scan Outcome & Proof PODs | Z=0 ONTOLOGY ]------------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Declares `OmniLeafStatus`, `OmniScanOutcome`, 12B Flight Card & 16B Proof Sheet PODs.               | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Provides uniform stack-only C-ABI telemetry for every `.omni` leaf (`types`, `scan`, `verify`).     | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(i8)]` enum + `#[repr(C)]` zero-padding structs pinned statically in Block 4 `A.1`.          | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: `OmniLeafStatus`, `OmniScanOutcome` & Proof PODs ([STD]) ]----------------------------------------- | || [O.4.1] TYPES   ||
// || | - - [ Group O.4.1.a: Quad-State Enum, Scanner Telemetry & C-ABI PODs ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/**
 * Quad-state T4 status shared across all Wing-7C `omnicode::omni` leaves (`+1/0/-1/-2`).
 *
 * # Variants
 * - `Proceed (+1)`: Clean `.omni` invariant and self-audit pass (`+1:PROCEED`).
 * - `Await (0)`: Healthy standby awaiting additional work (`0:AWAIT`).
 * - `Rollback (-1)`: Recoverable syntax/flow/lane drift (`-1:ROLLBACK`).
 * - `Halt (-2)`: Hard W^X shebang, ABI, or self-audit tripwire (`NULL:HALT`).
 *
 * # ABI & Memory Layout
 * `#[repr(i8)]`, exact size `1` byte; monotone meet order `Halt < Rollback < Await < Proceed`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0101..0104]`: Maps directly onto `Rollback` (`244`) and `Halt` (`243`).
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]                                                        // | || [O.4] ST_DRV    ||
pub enum OmniLeafStatus {                                                                                            // | || [O.4] ST_DEF    ||
    /**
     * Clean `+1:PROCEED` leaf verdict (`+1`).
     */                                                                                                              // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                     // | || [+1] PROCEED    ||
    /**
     * Calm `0:AWAIT` standby leaf verdict (`0`).
     */                                                                                                              // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /**
     * Recoverable `-1:ROLLBACK` leaf verdict (`-1`).
     */                                                                                                              // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /**
     * Fail-closed `NULL:HALT` tripwire verdict (`-2`).
     */                                                                                                              // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/**
 * Read-only structural telemetry produced by `omni::scan::scan_omni_source`.
 *
 * # Fields
 * - `has_shebang`: `true` when Line 1 starts with `#!` (`W^X` violation).
 * - `border_count`: Total spatial border opening tokens (`[`, `{`, `<`, `(`) on active code.
 * - `has_flow_op`: `true` when any configured or canonical flow/transition operator appears.
 * - `lane_op_count`: Count of Tier-1 border-cast lane operators (`[&]`, `[-->]`, etc.) observed.
 * - `modal_bang_count`: Count of graduated modal bang tokens (`[!`, `!]`, `![`, `]!`) observed.
 * - `has_origin_anchor`: `true` when Created-Order `=<God>=` origin anchor appears.
 * - `unbalanced_lines`: 1-based line numbers with unclosed `[` / `{` / `(` container imbalance.
 * - `active_lines`: Total non-empty non-comment `.omni` source lines scanned.
 *
 * # Panics & Invariants
 * Pure owned data transfer struct produced without disk writes or panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0101]`: `border_count == 0` or `!has_flow_op` advisory/fault trigger.
 * - `[E-OMNI-0102]`: `unbalanced_lines` container imbalance coordinates.
 * - `[E-OMNI-0103]`: `has_shebang` W^X passivity breach.
 */                                                                                                                  // | || [O.4] DOC_SO    ||
#[derive(Clone, Debug, Default, PartialEq, Eq)]                                                                      // | || [O.4] SO_DRV    ||
pub struct OmniScanOutcome {                                                                                         // | || [O.4] SO_DEF    ||
    /**
     * `true` when Line 1 begins with executable `#!` shebang bytes (`W^X` fault).
     */                                                                                                              // | || [O.4] SO_F1     ||
    pub has_shebang: bool,                                                                                           // | || [O.4] SO_SHB    ||
    /**
     * Total spatial container opening tokens (`[`, `{`, `<`, `(`) outside `#` comments.
     */                                                                                                              // | || [O.4] SO_F2     ||
    pub border_count: usize,                                                                                         // | || [O.4] SO_BRD    ||
    /**
     * `true` when at least one directional or binding flow operator appears on active lines.
     */                                                                                                              // | || [O.4] SO_F3     ||
    pub has_flow_op: bool,                                                                                           // | || [O.4] SO_FLW    ||
    /**
     * Count of Tier-1 border-cast lane operator tokens observed on active lines.
     */                                                                                                              // | || [O.4] SO_F4     ||
    pub lane_op_count: usize,                                                                                        // | || [O.4] SO_LAN    ||
    /**
     * Count of 4-level modal bang guard tokens observed on active lines.
     */                                                                                                              // | || [O.4] SO_F5     ||
    pub modal_bang_count: usize,                                                                                     // | || [O.4] SO_MOD    ||
    /**
     * `true` when Created-Order origin anchor `=<God>=` appears in active `.omni` code.
     */                                                                                                              // | || [O.4] SO_F6     ||
    pub has_origin_anchor: bool,                                                                                     // | || [O.4] SO_ORG    ||
    /**
     * 1-based line numbers exhibiting negative or unclosed `[`/`{`/`(` container balance.
     */                                                                                                              // | || [O.4] SO_F7     ||
    pub unbalanced_lines: Vec<usize>,                                                                                // | || [O.4] SO_UNB    ||
    /**
     * Count of non-empty active code lines inspected after stripping `#` comments.
     */                                                                                                              // | || [O.4] SO_F8     ||
    pub active_lines: usize,                                                                                         // | || [O.4] SO_ACT    ||
}                                                                                                                    // | || [O.4] SO_END    ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Flight Card POD for `omni::types`.
 *
 * # Fields
 * - `baton_bit`: Disjoint leaf baton (`OMNI_TYPES_BATON_BIT == 0x01`).
 * - `interface_rev`: Locked Rev-5 ABI pin (`5`).
 * - `macro_cpi` / `micro_si`: Double-Rail CPI-SI posture (`+1/0/-1/-2`).
 * - `lane_op_count` / `reserved`: Lane operator table length (`12`) and zero tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `12` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0104 | Tryte5 243/0xF3 Halt]`: Returned when Commit Law refuses release.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct OmniTypesFlightCard {                                                                                     // | || [O.4] FC_DEF    ||
    /**
     * Disjoint leaf baton (`0x01`).
     */                                                                                                              // | || [O.4] FC_F1     ||
    pub baton_bit: u32,                                                                                              // | || [POD] BATON     ||
    /**
     * Locked Rev-5 ABI revision (`5`).
     */                                                                                                              // | || [O.4] FC_F2     ||
    pub interface_rev: u32,                                                                                          // | || [POD] REV       ||
    /**
     * Macro CPI- rail clarity (`+1` clear, `-2` trip).
     */                                                                                                              // | || [O.4] FC_F3     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /**
     * Micro -SI execution verdict (`+1`, `0`, `-1`, `-2`).
     */                                                                                                              // | || [O.4] FC_F4     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /**
     * Count of canonical border-cast lane operators (`12`).
     */                                                                                                              // | || [O.4] FC_F5     ||
    pub lane_op_count: u8,                                                                                           // | || [POD] LANES     ||
    /**
     * Zero alignment tail (`0`).
     */                                                                                                              // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Proof Sheet POD for `omni::types`.
 *
 * # Fields
 * - `earned_baton`: Packed baton word (`0x01` in high 16 bits when valid and sound, else `0`).
 * - `criteria_mask` / `escalation_code`: 4-bit pass mask (`0x000F`) and DAR subcode (`0`/`104`).
 * - `sec1_verify..sec4_emerge`, `validity`, `soundness`, `t4_verdict`, `reserved`: T4 verdicts.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `16` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0104 | Tryte5 243/0xF3 Halt]`: Encodes `escalation_code = 104` on fault.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct OmniTypesProofSheet {                                                                                     // | || [O.4] PS_DEF    ||
    /**
     * Packed baton word (`0x01` in high 16 bits when valid and sound, else `0`).
     */                                                                                                              // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /**
     * Four-bit pass mask across Sec 1..Sec 4 (`0x000F` on full pass).
     */                                                                                                              // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /**
     * DAR escalation subcode (`0` none, `104` halt).
     */                                                                                                              // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /**
     * Section 1 static calipers verdict (`+1` or `-2`).
     */                                                                                                              // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /**
     * Section 2 self-audit verdict (`+1` or `-2`).
     */                                                                                                              // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /**
     * Section 3 triad gate verdict (`+1/0/-1/-2`).
     */                                                                                                              // | || [O.4] PS_F6     ||
    pub sec3_triad: i8,                                                                                              // | || [POD] PS_S3     ||
    /**
     * Section 4 emergence verdict (`+1/0/-1/-2`).
     */                                                                                                              // | || [O.4] PS_F7     ||
    pub sec4_emerge: i8,                                                                                             // | || [POD] PS_S4     ||
    /**
     * Formal validity (`+1` VALID, `-2` CONFUSED).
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
     * Zero alignment tail (`0`).
     */                                                                                                              // | || [O.4] PS_F11    ||
    pub reserved: u8,                                                                                                // | || [POD] PS_PAD    ||
}                                                                                                                  // ==| || [POD] END_PS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Names the building blocks of `.omni` assembly files so checks stay clear and steady.   : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Centralizes Tier-0/1 operators, modal bang markers, `OmniScanOutcome` & PODs.    : || [O.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-heap Wing-7C leaf (`0x01`) anchoring `.omni` DAR `0101..0104`.     : || [O.5] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | `.omni` Border, Modal & Status Evaluators | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Map | [B.1] Spatial & Modal Helpers | [B.2] Outcome Predicate | [B.3] Status | [B.4] WHY    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Helper Map (class=rust_body.lib | B.1..B.3 -> B.4 | BODY --> AUDIT) | Z=0 MAP ]-------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   Spatial/Modal   : `count_spatial_borders`, `has_modal_bang_marker` & `count_lane_ops`.       | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Outcome Methods : `OmniScanOutcome::is_clean` zero-fault aggregate predicate.                | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Status Gate     : `eval_omni_types_status` pure `const fn` quad-state evaluator.             | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Aud WHY     : Zero-`#[test]` Body boundary + `@body_contract` handoff to Block 4.        | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Spatial Border, Modal Bang & Lane Counters | Z=0 HELPERS ]------------------------------------+ || [B.1] HELPERS   ||
// || | DOC: WHAT - Counts spatial container openers, detects 4-tier modal bangs & counts Tier-1 lane operators.        | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `.omni` assembly token predicates pure, zero-allocation & shared with `tape::scan`.           | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Byte/slice scans over comment-stripped active code lines with zero heap allocation.                 | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: `count_spatial_borders`, `has_modal_bang_marker` & `count_lane_ops` ([MIN/REQ]) ]------------------ | || [B.1.1] HELP    ||
// || | - - [ Group B.1.1.a: Pure `.omni` Lexical Predicates ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
/**
 * Counts spatial container opening delimiters (`[`, `{`, `<`, `(`) on comment-stripped active
 * `.omni` or `.tape` source code.
 *
 * # Arguments
 * - `code`: Comment-stripped active source line slice.
 *
 * # Returns
 * Total count of `[`, `{`, `<`, and `(` bytes present in `code`.
 *
 * # Panics & Invariants
 * Pure byte iteration with zero heap allocation; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0101 | Tryte5 244/0xF4 Rollback]`: Zero borders across a file triggers advisory.
 */                                                                                                                  // | || [B.1] DOC_CSB   ||
#[must_use]                                                                                                          // | || [B.1] MU_CSB    ||
pub fn count_spatial_borders(code: &str) -> usize {                                                                  // | || [B.1] FN_CSB    ||
    code.bytes().filter(|b| matches!(*b, b'[' | b'{' | b'<' | b'(')).count()                                       // ==| || [B.1] CSB_RET   ||
}                                                                                                                    // | || [B.1] FN_CSBE   ||
/**
 * Returns `true` when `code` contains any of the four graduated `.omni` modal bang guard markers
 * (`[!`, `!]`, `![`, or `]!`).
 *
 * # Arguments
 * - `code`: Comment-stripped active `.omni` source line slice.
 *
 * # Returns
 * `true` if a Level `1..4` modal bang guard marker appears in `code`, else `false`.
 *
 * # Panics & Invariants
 * Pure substring check with zero heap allocation; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0102 | Tryte5 244/0xF4 Rollback]`: Tracks graduated modal bang safety coverage.
 */                                                                                                                  // | || [B.1] DOC_HMB   ||
#[must_use]                                                                                                          // | || [B.1] MU_HMB    ||
pub fn has_modal_bang_marker(code: &str) -> bool {                                                                   // | || [B.1] FN_HMB    ||
    code.contains("[!") || code.contains("!]") || code.contains("![") || code.contains("]!")                       // ==| || [B.1] HMB_RET   ||
}                                                                                                                    // | || [B.1] FN_HMBE   ||
/**
 * Counts occurrences of canonical Tier-1 border-cast lane operators (`OMNI_LANE_OPERATORS`) on
 * `code`.
 *
 * # Arguments
 * - `code`: Comment-stripped active `.omni` source line slice.
 *
 * # Returns
 * Total count of distinct Tier-1 lane operator occurrences present on `code`.
 *
 * # Panics & Invariants
 * Pure slice scan with zero heap allocation; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0101 | Tryte5 244/0xF4 Rollback]`: Feeds lane operator telemetry into scanner.
 */                                                                                                                  // | || [B.1] DOC_CLO   ||
#[must_use]                                                                                                          // | || [B.1] MU_CLO    ||
pub fn count_lane_ops(code: &str) -> usize {                                                                         // | || [B.1] FN_CLO    ||
    let mut total = 0usize;                                                                                          // | || [B.1] CLO_0     ||
    for op in OMNI_LANE_OPERATORS {                                                                                  // | || [B.1] CLO_LP    ||
        total += code.matches(op).count();                                                                           // | || [B.1] CLO_AD    ||
    }                                                                                                                // | || [B.1] CLO_END   ||
    total                                                                                                          // ==| || [B.1] CLO_RET   ||
}                                                                                                                    // | || [B.1] FN_CLOE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> `OmniScanOutcome` Cleanliness Predicate | Z=0 PREDICATE ]-----------------------------------+ || [B.2] PREDICATE ||
// || | DOC: WHAT - Implements `OmniScanOutcome::is_clean` certifying zero W^X/balance faults & live borders+flow.      | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Gives scanner self-audits and unit suites one canonical cleanliness contract.                       | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Pure read-only boolean conjunction over `OmniScanOutcome` fields.                                   | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: `OmniScanOutcome::is_clean` ([STD]) ]-------------------------------------------------------------- | || [B.2.1] CLEAN   ||
// || | - - [ Group B.2.1.a: `OmniScanOutcome` Cleanliness Check ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
impl OmniScanOutcome {                                                                                               // | || [B.2] IMPL_SO   ||
    /**
     * Returns `true` when the `.omni` scan passed W^X, container balance, borders, and flow.
     *
     * # Arguments
     * - `&self`: Read-only reference to the scanned [`OmniScanOutcome`].
     *
     * # Returns
     * `true` iff `!has_shebang`, `border_count > 0`, `has_flow_op`, and `unbalanced_lines` is
     * empty.
     *
     * # Panics & Invariants
     * Pure read-only predicate; never mutates state or panics.
     *
     * # Diagnostic & DAR Codes
     * - `[E-OMNI-0101..0103]`: Any active fault causes `is_clean()` to return `false`.
     */                                                                                                              // | || [B.2] DOC_CLN   ||
    #[must_use]                                                                                                      // | || [B.2] MU_CLN    ||
    pub fn is_clean(&self) -> bool {                                                                                 // | || [B.2] FN_CLN    ||
        !self.has_shebang                                                                                            // | || [B.2] CLN_1     ||
            && self.border_count > 0                                                                                 // | || [B.2] CLN_2     ||
            && self.has_flow_op                                                                                      // | || [B.2] CLN_3     ||
            && self.unbalanced_lines.is_empty()                                                                    // ==| || [B.2] CLN_4     ||
    }                                                                                                                // | || [B.2] FN_CLNE   ||
}                                                                                                                    // | || [B.2] IMPL_END  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Quad-State Leaf Status Evaluator | Z=0 GATE ]--------------------------------------------+ || [B.3] GATE      ||
// || | DOC: WHAT - Evaluates Rev 5 and readiness into `OmniLeafStatus` (`Proceed/Rollback/Halt`).                      | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Grounds Block 4 triad gate and 16B Proof Sheet synthesis on one pure `const fn`.                    | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Checks `ERROR_SEALED == 1`, `rev == OMNI_TYPES_INTERFACE_REV`, and `ready`.                         | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: `eval_omni_types_status` Pure Evaluator ([MIN/REQ]) ]---------------------------------------------- | || [B.3.1] EVAL    ||
// || | - - [ Group B.3.1.a: `eval_omni_types_status` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
/**
 * Evaluates [`OmniLeafStatus`] for `omni::types` from ABI revision and readiness flag.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 * - `ready`: `true` when lexical helpers and outcome predicates passed self-check.
 *
 * # Returns
 * - [`OmniLeafStatus::Halt`] (`-2`) if `ERROR_SEALED != 1` or `rev != 5`.
 * - [`OmniLeafStatus::Rollback`] (`-1`) if `ready` is `false`.
 * - [`OmniLeafStatus::Proceed`] (`+1`) otherwise.
 *
 * # Panics & Invariants
 * Pure `const fn` with zero allocation; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0104 | Tryte5 243/0xF3 Halt]`: Returned on ABI revision or lower-rung drift.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub const fn eval_omni_types_status(rev: u32, ready: bool) -> OmniLeafStatus {                                       // | || [B.3] FN_EV     ||
    if ERROR_SEALED != 1 || rev != OMNI_TYPES_INTERFACE_REV {                                                        // | || [B.3] EV_C1     ||
        OmniLeafStatus::Halt                                                                                         // | || [B.3] EV_H      ||
    } else if !ready {                                                                                               // | || [B.3] EV_C2     ||
        OmniLeafStatus::Rollback                                                                                     // | || [B.3] EV_R      ||
    } else {                                                                                                         // | || [B.3] EV_C3     ||
        OmniLeafStatus::Proceed                                                                                    // ==| || [B.3] EV_P      ||
    }                                                                                                                // | || [B.3] EV_END    ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - + || [B.4] CONTRACT  ||
// ||   : For Everyday Builders: Counts brackets, arrows, and safety tags cleanly inside native `.omni` source lines.   : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Exposes zero-allocation `count_spatial_borders`, `has_modal_bang_marker` & PODs. : || [B.4] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Pure `rust_body.lib` Wing-7C leaf (`subsystems=3`, zero `#[test]`).     : || [B.4] ENGINE    ||
// ||   : @body_contract class=rust_body.lib | subsystems=3 | zero_deps=true | zero_unsafe=true | no_leak=true          : || [B.4] CONTR_1   ||
// ||   : @body_contract+ audience=tri | schema_tier=standard | subsections=3 | groups=3                                : || [B.4] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | `omni::types` QA        | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Calipers | [A.2] Self-Audit | [A.3] Triad | [A.4] Tests | [A.5] Proof | [A.6]    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX (class=rust_audit.lib | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 ATRIUM ]-------------------+ || [MIN/REQ] A.0   ||
// || | - [A.1] [VERIFY]   Calipers    : Compile-time pins for `ERROR_SEALED`, Rev 5, `0x01`, `0101..0104` & POD ABI.   | || [A.0] STEP_1    ||
// || | - [A.2] [VALIDATE] Self-Audit  : `omni_types_self_audit` verifying borders, modals, lane ops & `is_clean`.      | || [A.0] STEP_2    ||
// || | - [A.3] [TRIAD]    Triad Gate  : `omni_types_triad_gate` & O(1) `DAR_MAP` for `DIAG_OMNI_ASM_*`.                | || [A.0] STEP_3    ||
// || | - [A.4] [UNIT]     Unit Suite  : Four-Section inline `#[cfg(test)]` tests for `omni::types`.                    | || [A.0] STEP_4    ||
// || | - [A.5] [PROOF]    Proof Sheet : 1x executable `omni_types_proof_sheet` synthesizing 16B Proof Sheet.           | || [A.0] STEP_5    ||
// || | - [A.6] [WHY]      Contract    : Tri-Audience WHY + `@audit_contract` sealing Block 4.                          | || [A.0] STEP_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers) | Z=0 VERIFY ]--------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks `ERROR_SEALED`, Rev 5, baton `0x01`, DAR `0101..0104` & 1B/12B/16B POD sizes.                 | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Fails compilation immediately on any ABI, baton, operator-table, or DAR code regression.            | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Seven zero-cost `const _: () = assert!(...)` assertions verified before runtime.                    | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Pins, DAR Codes & C-ABI Layout Assertions ([MIN/REQ]) ]------------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Seven Compile-Time `omni::types` Calipers ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(ERROR_SEALED == 1 && OMNI_TYPES_INTERFACE_REV == 5);                                         // ==| || [A.1] REV_PIN   ||
const _: () = assert!(OMNI_TYPES_BATON_BIT == 0x01 && OMNI_CAPSULE_BATON_BIT == 0x0001);                           // ==| || [A.1] BIT_PIN   ||
const _: () = assert!(!OMNI_AUDITOR_ID.is_empty() && !OMNI_TYPES_MODULE_ID.is_empty());                            // ==| || [A.1] ID_PIN    ||
const _: () = assert!(                                                                                               // | || [A.1] DAR_0     ||
    DIAG_OMNI_ASM_TRANSITION_OR_LANE.subcode == 101                                                                  // | || [A.1] DAR_1     ||
        && DIAG_OMNI_ASM_MODAL_OR_CONTAINER.subcode == 102                                                           // | || [A.1] DAR_2     ||
        && DIAG_OMNI_ASM_WX_OR_CLASS.subcode == 103                                                                  // | || [A.1] DAR_3     ||
        && DIAG_OMNI_ASM_SELF_AUDIT_HALT.subcode == 104,                                                             // | || [A.1] DAR_4     ||
);                                                                                                                 // ==| || [A.1] DAR_E     ||
const _: () = assert!(core::mem::size_of::<OmniLeafStatus>() == 1);                                                // ==| || [A.1] ENM_PIN   ||
const _: () = assert!(core::mem::size_of::<OmniTypesFlightCard>() == 12);                                          // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<OmniTypesProofSheet>() == 16);                                          // ==| || [A.1] PS_SIZE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (In-Memory Self-Audit) | Z=0 VALIDATE ]------------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies border counter, modal bang detector, lane counter & `OmniScanOutcome::is_clean`.           | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Confirms native `.omni` helper invariants hold before `scan` or `verify` depend on them.            | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Pure in-memory `omni_types_self_audit()` executing with zero filesystem I/O.                        | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive `omni_types_self_audit` ([MIN/REQ]) ]---------------------------------------------- | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: `omni_types_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * Runs a pure in-memory self-audit verifying `omni::types` lexical helpers and cleanliness gate.
 *
 * # Arguments
 * None (evaluates fixed static inputs in memory).
 *
 * # Returns
 * `Ok(())` when border counting, modal bang detection, lane counting, and `is_clean` hold.
 *
 * # Errors
 * Returns a static `[E-OMNI-0104]` diagnostic string if any leaf invariant drifts.
 *
 * # Panics & Invariants
 * Pure read-only validation; never panics or touches disk.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0104 | Tryte5 243/0xF3 Halt]`: Emitted on any leaf invariant drift.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn omni_types_self_audit() -> Result<(), &'static str> {                                                         // | || [A.2] FN_SA     ||
    if count_spatial_borders("[ A ] --> { B }") != 2 || count_spatial_borders("plain") != 0 {                        // | || [A.2] SA_C1     ||
        return Err("[E-OMNI-0104] omni::types self-audit failed: border counter drifted");                           // | || [A.2] SA_E1     ||
    }                                                                                                                // | || [A.2] SA_C1E    ||
    if !has_modal_bang_marker("[!warn]") || has_modal_bang_marker("[ ok ]") {                                        // | || [A.2] SA_C2     ||
        return Err("[E-OMNI-0104] omni::types self-audit failed: modal marker drifted");                             // | || [A.2] SA_E2     ||
    }                                                                                                                // | || [A.2] SA_C2E    ||
    if count_lane_ops("{ [ a ] [&] [ b ] } [-->] [ c ]") != 2 {                                                      // | || [A.2] SA_C3     ||
        return Err("[E-OMNI-0104] omni::types self-audit failed: lane counter drifted");                             // | || [A.2] SA_E3     ||
    }                                                                                                                // | || [A.2] SA_C3E    ||
    let ok = OmniScanOutcome { border_count: 2, has_flow_op: true, ..Default::default() };                           // | || [A.2] SA_OK0    ||
    let bad = OmniScanOutcome {                                                                                      // | || [A.2] SA_BAD0   ||
        has_shebang: true, border_count: 2, has_flow_op: true, ..Default::default()                                  // | || [A.2] SA_BAD1   ||
    };                                                                                                               // | || [A.2] SA_BAD    ||
    if !ok.is_clean() || bad.is_clean() {                                                                            // | || [A.2] SA_C4     ||
        return Err("[E-OMNI-0104] omni::types self-audit failed: is_clean drifted");                                 // | || [A.2] SA_E4     ||
    }                                                                                                                // | || [A.2] SA_C4E    ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Triad Gate & Tryte5 DAR Ledger | Z=0 TRIAD ]----------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `omni_types_triad_gate(rev)` and pins `DAR_MAP` for `DIAG_OMNI_ASM_*`.                         | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) on revision drift or self-audit fault before releasing `0x01`.                | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `omni_types_self_audit()` then `eval_omni_types_status(rev, true)`.                           | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: `omni_types_triad_gate` & O(1) DAR Fault Map ([STD]) ]--------------------------------------------- | || [A.3.1] TRIAD   ||
// || | - - [ Group A.3.1.a: `omni_types_triad_gate` & O(1) `DAR_MAP` ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
// || | DAR_MAP  : A.1=O.3_pins_12B@R20 | A.2=types_self_audit@R10 | A.3=triad_gate@R15 | A.4=unit_suite@R5             | || [A.3] DAR_MAP   ||
/**
 * Runs the Wing-7C `omni::types` Signal Triad gate for revision `rev`.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 *
 * # Returns
 * [`OmniLeafStatus::Proceed`] when self-audit passes at Rev 5, else [`OmniLeafStatus::Halt`].
 *
 * # Panics & Invariants
 * Fails closed on any self-audit failure or revision mismatch; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0104 | Tryte5 243/0xF3 Halt]`: Returned whenever self-audit or revision fails.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn omni_types_triad_gate(rev: u32) -> OmniLeafStatus {                                                           // | || [A.3] FN_TG     ||
    if omni_types_self_audit().is_err() { return OmniLeafStatus::Halt; }                                             // | || [A.3] TG_SA     ||
    eval_omni_types_status(rev, true)                                                                              // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [UNIT] Section 4 - Four-Section Inline Unit Tests | Z=0 UNIT_TESTS ]-----------------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Verifies border/modal/lane helpers, negative status paths, DAR `0101..0104` & `0x01` commit.        | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Wing-7C `omni::types` invariants stay locked under `cargo test --lib`.                     | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]` with zero test leakage outside Block 4.                      | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section `omni::types` Unit Suite ([STD]) ]---------------------------------------------------- | || [A.4.1] SUITE   ||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_T     ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] CLIPPY    ||
mod tests {                                                                                                          // | || [A.4] MOD_T     ||
    use super::*;                                                                                                    // | || [A.4] USE_S     ||
    /**
     * Section 1 (`Always Pass`) inline test verifying borders, modal bangs, lanes & clean outcome.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when all nominal helper checks and `is_clean` pass.
     *
     * # Panics & Invariants
     * Panics via `assert!` / `assert_eq!` on taxonomy regression.
     *
     * # Diagnostic & DAR Codes
     * Confirms clean `+1:PROCEED` baseline across `.omni` assembly helpers.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_AT     ||
    fn test_omni_types_sec1_always_pass_helpers_and_clean_outcome() {                                                // | || [A.4] T1_FN     ||
        assert_eq!(count_spatial_borders("[ A ] { B } < C > ( D )"), 4);                                             // | || [A.4] T1_A1     ||
        assert!(has_modal_bang_marker("[!g]") && has_modal_bang_marker("[a!]"));                                     // | || [A.4] T1_A2     ||
        assert!(has_modal_bang_marker("![s]") && has_modal_bang_marker("[b]!"));                                     // | || [A.4] T1_A3     ||
        assert_eq!(count_lane_ops("{ [a] [&!] [b] } [|!] [c]"), 2);                                                  // | || [A.4] T1_A4     ||
        let ok = OmniScanOutcome { border_count: 1, has_flow_op: true, ..Default::default() };                       // | || [A.4] T1_OK     ||
        assert!(ok.is_clean());                                                                                      // | || [A.4] T1_A5     ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Section 2 (`Never Fail`) inline test verifying dirty outcomes & status evaluator guards.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when bad rev halts, `ready=false` rolls back, and unbalanced outcome fails `is_clean`.
     *
     * # Panics & Invariants
     * Panics via `assert!` / `assert_eq!` if any negative guard leaks.
     *
     * # Diagnostic & DAR Codes
     * Verifies `Rollback` (`0101..0102`) and `Halt` (`0103..0104`) boundaries.
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_AT     ||
    fn test_omni_types_sec2_never_fail_status_and_dirty_outcomes() {                                                 // | || [A.4] T2_FN     ||
        assert_eq!(eval_omni_types_status(0, true), OmniLeafStatus::Halt);                                           // | || [A.4] T2_A1     ||
        assert_eq!(eval_omni_types_status(5, false), OmniLeafStatus::Rollback);                                      // | || [A.4] T2_A2     ||
        let unb = OmniScanOutcome {                                                                                  // | || [A.4] T2_U0     ||
            border_count: 2, has_flow_op: true, unbalanced_lines: vec![3], ..Default::default()                      // | || [A.4] T2_U1     ||
        };                                                                                                           // | || [A.4] T2_UE     ||
        assert!(!unb.is_clean());                                                                                    // | || [A.4] T2_A3     ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Section 3 (`Invariants`) inline test verifying DAR tags `0101..0104` and self-audit.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when all 4 `DIAG_OMNI_ASM_*` tags format accurately and `omni_types_self_audit` passes.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` on code tag drift.
     *
     * # Diagnostic & DAR Codes
     * Locks `E-OMNI-0101`, `E-OMNI-0102`, `E-OMNI-0103`, and `E-OMNI-0104`.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_AT     ||
    fn test_omni_types_sec3_invariants_dar_codes_and_self_audit() {                                                  // | || [A.4] T3_FN     ||
        assert_eq!(DIAG_OMNI_ASM_TRANSITION_OR_LANE.format_tag(), "E-OMNI-0101");                                    // | || [A.4] T3_A1     ||
        assert_eq!(DIAG_OMNI_ASM_MODAL_OR_CONTAINER.format_tag(), "E-OMNI-0102");                                    // | || [A.4] T3_A2     ||
        assert_eq!(DIAG_OMNI_ASM_WX_OR_CLASS.format_tag(), "E-OMNI-0103");                                           // | || [A.4] T3_A3     ||
        assert_eq!(DIAG_OMNI_ASM_SELF_AUDIT_HALT.format_tag(), "E-OMNI-0104");                                       // | || [A.4] T3_A4     ||
        assert!(omni_types_self_audit().is_ok());                                                                    // | || [A.4] T3_A5     ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Section 4 (`Emergence`) inline test verifying 16B Proof Sheet, Flight Card & `0x01` commit.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `omni_types_proof_sheet` packs `0x01` and `commit_omni_types_baton` succeeds.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` on proof or commit law drift.
     *
     * # Diagnostic & DAR Codes
     * Verifies `+1:PROCEED` `0x01` release without `[E-OMNI-0104 | Tryte5 243/0xF3 Halt]`.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_AT     ||
    fn test_omni_types_sec4_emergence_proof_sheet_and_commit() {                                                     // | || [A.4] T4_FN     ||
        let ps = omni_types_proof_sheet();                                                                           // | || [A.4] T4_PS     ||
        let card = omni_types_flight_card();                                                                         // | || [A.4] T4_FC     ||
        assert_ne!(ps.earned_baton, 0);                                                                              // | || [A.4] T4_BT     ||
        assert_eq!(ps.criteria_mask, 0x000F);                                                                        // | || [A.4] T4_MK     ||
        assert!(is_omni_types_ready());                                                                              // | || [A.4] T4_RD     ||
        assert_eq!(commit_omni_types_baton(&card), Ok(OMNI_TYPES_BATON_BIT));                                        // | || [A.4] T4_CM     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]---------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `OmniTypesProofSheet` evaluating Sec 1..Sec 4 once (`1x`) & releasing `0x01`.       | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Lets `omni/mod.rs` verify `omni::types` in O(1) without cascading re-evaluations.                   | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `omni_types_flight_card` and `is_omni_types_ready`.                          | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `omni_types_proof_sheet` & Baton Interlock ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates `omni::types` criteria once (`1x`) and synthesizes a 16-byte [`OmniTypesProofSheet`].
 *
 * # Arguments
 * None (evaluates compiled static pins and [`omni_types_self_audit`] in a single pass).
 *
 * # Returns
 * Exact 16-byte `#[repr(C)]` [`OmniTypesProofSheet`] packing `earned_baton`, criteria mask,
 * section verdicts, validity, soundness, and escalation subcode.
 *
 * # Panics & Invariants
 * Single-pass zero-heap evaluation consumed once by Block 5 Flight Card builders; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Releases `earned_baton` (`0x01` in high 16 bits) strictly when `validity > 0` and `t4 >= 0`.
 * - Encodes `escalation_code = 104` (`[E-OMNI-0104 | Tryte5 243/0xF3 Halt]`) on failure.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn omni_types_proof_sheet() -> OmniTypesProofSheet {                                                             // | || [A.5] FN_PS     ||
    let s1: i8 = if ERROR_SEALED == 1 && OMNI_TYPES_INTERFACE_REV == 5 { 1 } else { -2 };                            // | || [A.5] PS_S1     ||
    let s2: i8 = if omni_types_self_audit().is_ok() { 1 } else { -2 };                                               // | || [A.5] PS_S2     ||
    let s3: i8 = if s2 == 1 {                                                                                        // | || [A.5] PS_S3A    ||
        eval_omni_types_status(OMNI_TYPES_INTERFACE_REV, true) as i8                                                 // | || [A.5] PS_S3B    ||
    } else { -2 };                                                                                                   // | || [A.5] PS_S3E    ||
    let s4: i8 = if s1 == 1 && s2 == 1 && OMNI_TYPES_SEALED == 1 { s3 } else { -2 };                                 // | || [A.5] PS_S4     ||
    let t4 = s1.min(s2).min(s3).min(s4);                                                                             // | || [A.5] PS_T4     ||
    let validity: i8 = if s1 == 1 && s2 == 1 { 1 } else { -2 };                                                      // | || [A.5] PS_VAL    ||
    let soundness: i8 = if t4 >= 1 { 1 } else if t4 == 0 { 0 } else { -1 };                                          // | || [A.5] PS_SND    ||
    let mut mask: u16 = 0;                                                                                           // | || [A.5] PS_M0     ||
    if s1 >= 0 { mask |= 0x0001; }                                                                                   // | || [A.5] PS_M1     ||
    if s2 >= 0 { mask |= 0x0002; }                                                                                   // | || [A.5] PS_M2     ||
    if s3 >= 0 { mask |= 0x0004; }                                                                                   // | || [A.5] PS_M3     ||
    if s4 >= 0 { mask |= 0x0008; }                                                                                   // | || [A.5] PS_M4     ||
    let esc: u16 = if t4 < 0 { 104 } else { 0 };                                                                     // | || [A.5] PS_ESC    ||
    let earned: u32 = if validity > 0 && t4 >= 0 {                                                                   // | || [A.5] PS_E0     ||
        (OMNI_TYPES_BATON_BIT << 16) | (u32::from(soundness > 0) << 8) | u32::from(mask)                             // | || [A.5] PS_E1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_EE     ||
    OmniTypesProofSheet {                                                                                            // | || [A.5] PS_RET0   ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_RET1   ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_RET2   ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_RET3   ||
    }                                                                                                              // ==| || [A.5] PS_RETE   ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Confirms `.omni` symbol tables and helpers stay accurate before scanning starts.       : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs compile-time DAR/ABI calipers with in-memory checks & 16B Proof Sheet.     : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-heap Wing-7C `rust_audit.lib` certifying leaf `0x01` cleanly.      : || [A.6] ENGINE    ||
// ||   : @audit_contract class=rust_audit.lib | domain=toolchain | verify=true | validate=true                         : || [A.6] CONTR_1   ||
// ||   : @audit_contract+ four_sections=true | proof_sheet=true | dar_table=true | no_leak=true | audience=tri         : || [A.6] CONTR_2   ||
// ||   : @audit_contract+ schema_tier=standard | subsections=5 | groups=5                                              : || [A.6] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] Play | [C.2] Project | [C.3] Record | [C.4] Commit | [C.5] Witness & 3rd Key     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=rust_closing.lib | AUDIT --> CLOSING) | Z=0 T4 OUTPUT PORT ]----------------------+ || [MIN/REQ] C.0   ||
// || | - [C.1] [PLAY]    : `OMNI_TYPES_SEALED = 1` & 1x `is_omni_types_ready()` readiness probe.                       | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] : Double-Rail CPI-SI projector (`project_omni_types_rail`) & Tryte5 trunk mapper.             | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  : 1x `omni_types_flight_card()` packing Block 4 A.5 Proof Sheet into 12B stack POD.           | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  : Pure `const fn` `can_commit_omni_types` & `commit_omni_types_baton` (`0x01`).               | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] : Tri-Audience WHY, 4 witness states, `@closing_contract` & `@scripture_third_key`.           | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] Leaf Readiness Seal & Health Handshake | Z=0 PLAY ]---------------------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Publishes `OMNI_TYPES_SEALED = 1` and 1x Proof-bound `is_omni_types_ready()`.                       | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Lets `omni::scan`, `omni::verify`, and `omni/mod.rs` confirm leaf `0x01` readiness in O(1).         | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluates `omni_types_proof_sheet().earned_baton != 0`.                                             | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: `OMNI_TYPES_SEALED` & `is_omni_types_ready` ([MIN/REQ]) ]------------------------------------------ | || [C.1.1] PLAY    ||
// || | - - [ Group C.1.1.a: Leaf `0x01` Seal & Readiness Probe ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Compile-time seal pin attesting Wing-7C `omni::types` Option A `5/5 +1:STANDARD` alignment.
 *
 * # Value & Invariants
 * Fixed to `1u8`; checked statically by `omni::scan`, `omni::verify`, and `omni/mod.rs`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0104 | Tryte5 243/0xF3 Halt]`: Unset seal halts downstream compilation.
 */                                                                                                                  // | || [C.1] DOC_SL    ||
pub const OMNI_TYPES_SEALED: u8 = 1;                                                                               // ==| || [SEAL] TYPES=1  ||
/**
 * Returns `true` when `omni::types` synthesizes a non-zero earned baton in its 16B Proof Sheet.
 *
 * # Arguments
 * None (evaluates [`omni_types_proof_sheet`] once).
 *
 * # Returns
 * `true` on clean `+1:PROCEED` baton release, else `false`.
 *
 * # Panics & Invariants
 * Pure read-only readiness probe; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0104 | Tryte5 243/0xF3 Halt]`: Returns `false` if any self-audit check fails.
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_omni_types_ready() -> bool {                                                                               // | || [C.1] FN_RDY    ||
    omni_types_proof_sheet().earned_baton != 0                                                                     // ==| || [C.1] RDY_RET   ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Double-Rail CPI-SI & Tryte5 Trunk Projectors | Z=0 PROJECT ]---------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `OmniTypesFlightCard` into Double-Rail CPI-SI string & `Tryte5Trunk` sentinel.             | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps safe-stop quad-state diagnostics uniform across Wing-7C leaves.                               | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` match over `(macro_cpi, micro_si)`.                                                 | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: `project_omni_types_rail` & `project_omni_types_trunk` ([STD]) ]----------------------------------- | || [C.2.1] PROJ    ||
// || | - - [ Group C.2.1.a: Double-Rail String & Tryte5 Trunk Mapping ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
/**
 * Projects an [`OmniTypesFlightCard`] onto its Double-Rail CPI-SI status string.
 *
 * # Arguments
 * - `card`: Reference to the 12-byte [`OmniTypesFlightCard`] to project.
 *
 * # Returns
 * Static posture string (`"CLEAR:PROCEED"`, `"CLEAR:AWAIT"`, `"CLEAR:ROLLBACK"`, or `"HALT:HALT"`).
 *
 * # Panics & Invariants
 * Pure `const fn` with zero allocation; never panics.
 *
 * # Diagnostic & DAR Codes
 * Maps `[E-OMNI-0104]` halts strictly onto `"HALT:HALT"`.
 */                                                                                                                  // | || [C.2] DOC_PR    ||
#[must_use]                                                                                                          // | || [C.2] MU_PR     ||
pub const fn project_omni_types_rail(card: &OmniTypesFlightCard) -> &'static str {                                   // | || [C.2] FN_PR     ||
    match (card.macro_cpi, card.micro_si) {                                                                          // | || [C.2] PR_M0     ||
        (1, 1) => "CLEAR:PROCEED",                                                                                   // | || [C.2] PR_P1     ||
        (1, 0) => "CLEAR:AWAIT",                                                                                     // | || [C.2] PR_0      ||
        (1, -1) => "CLEAR:ROLLBACK",                                                                                 // | || [C.2] PR_N1     ||
        _ => "HALT:HALT",                                                                                            // | || [C.2] PR_HL     ||
    }                                                                                                              // ==| || [C.2] PR_END    ||
}                                                                                                                    // | || [C.2] FN_PRE    ||
/**
 * Maps an [`OmniTypesFlightCard`] onto its Tryte5 sentinel trunk (`Proceed/Await/Rollback/Halt`).
 *
 * # Arguments
 * - `card`: Reference to the 12-byte [`OmniTypesFlightCard`] to classify.
 *
 * # Returns
 * Corresponding [`Tryte5Trunk`] sentinel (`246`, `245`, `244`, or `243`).
 *
 * # Panics & Invariants
 * Pure `const fn` with zero allocation; never panics.
 *
 * # Diagnostic & DAR Codes
 * Routes non-proceed states to `Tryte5Trunk::Rollback` (`244`) or `Tryte5Trunk::Halt` (`243`).
 */                                                                                                                  // | || [C.2] DOC_PT    ||
#[must_use]                                                                                                          // | || [C.2] MU_PT     ||
pub const fn project_omni_types_trunk(card: &OmniTypesFlightCard) -> Tryte5Trunk {                                   // | || [C.2] FN_PT     ||
    if card.macro_cpi <= -2 || card.micro_si <= -2 {                                                                 // | || [C.2] PT_C1     ||
        Tryte5Trunk::Halt                                                                                            // | || [C.2] PT_H      ||
    } else if card.micro_si == -1 {                                                                                  // | || [C.2] PT_C2     ||
        Tryte5Trunk::Rollback                                                                                        // | || [C.2] PT_R      ||
    } else if card.micro_si == 0 {                                                                                   // | || [C.2] PT_C3     ||
        Tryte5Trunk::Await                                                                                           // | || [C.2] PT_A      ||
    } else {                                                                                                         // | || [C.2] PT_C4     ||
        Tryte5Trunk::Proceed                                                                                       // ==| || [C.2] PT_P      ||
    }                                                                                                                // | || [C.2] PT_END    ||
}                                                                                                                    // | || [C.2] FN_PTE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Stack-Only 12-Byte Flight Card Synthesizer | Z=0 RECORD ]-------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Synthesizes 12B `OmniTypesFlightCard` consuming Block 4 A.5 `omni_types_proof_sheet` once (`1x`).   | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Prevents redundant self-audit cascades by binding Block 5 directly to A.5 Proof Sheet truth.        | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reads `ps.validity` and `ps.t4_verdict` into stack-only C-ABI fields.                               | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: `omni_types_flight_card` Proof-Bound Constructor ([MIN/REQ]) ]------------------------------------- | || [C.3.1] CARD    ||
// || | - - [ Group C.3.1.a: `omni_types_flight_card` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Synthesizes a 12-byte [`OmniTypesFlightCard`] bound directly to Block 4 A.5 Proof Sheet truth.
 *
 * # Arguments
 * None (consumes [`omni_types_proof_sheet`] in a single pass).
 *
 * # Returns
 * Exact 12-byte `#[repr(C)]` [`OmniTypesFlightCard`] reflecting live leaf readiness.
 *
 * # Panics & Invariants
 * Stack-only zero-heap constructor; never panics.
 *
 * # Diagnostic & DAR Codes
 * Sets `macro_cpi = -2` whenever Proof Sheet validity fails (`E-OMNI-0104`).
 */                                                                                                                  // | || [C.3] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.3] MU_FC     ||
pub fn omni_types_flight_card() -> OmniTypesFlightCard {                                                             // | || [C.3] FN_FC     ||
    let ps = omni_types_proof_sheet();                                                                               // | || [C.3] FC_PS     ||
    let macro_cpi: i8 = if ps.validity > 0 { 1 } else { -2 };                                                        // | || [C.3] FC_MC     ||
    OmniTypesFlightCard {                                                                                            // | || [C.3] FC_R0     ||
        baton_bit: OMNI_TYPES_BATON_BIT, interface_rev: OMNI_TYPES_INTERFACE_REV,                                    // | || [C.3] FC_R1     ||
        macro_cpi, micro_si: ps.t4_verdict, lane_op_count: OMNI_LANE_OPERATORS.len() as u8,                          // | || [C.3] FC_R2     ||
        reserved: 0,                                                                                                 // | || [C.3] FC_R3     ||
    }                                                                                                              // ==| || [C.3] FC_RE     ||
}                                                                                                                    // | || [C.3] FN_FCE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Law Gate (`0x01`) | Z=0 COMMIT ]------------------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Verifies Commit Law via `can_commit_omni_types` & releases baton `0x01` cleanly.                    | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Refuses forged or degraded Flight Cards fail-closed before `omni/mod.rs` accepts `0x01`.            | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` guard checking `baton_bit`, `interface_rev`, `macro_cpi`, and `micro_si`.           | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: `can_commit_omni_types` & `commit_omni_types_baton` ([MIN/REQ]) ]---------------------------------- | || [C.4.1] COMMIT  ||
// || | - - [ Group C.4.1.a: Atomic `0x01` Leaf Commit Gate ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
/**
 * Returns `true` iff `card` satisfies Commit Law for Wing-7C `omni::types` (`0x01`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`OmniTypesFlightCard`].
 *
 * # Returns
 * `true` when `baton_bit == 0x01`, `interface_rev == 5`, `macro_cpi == 1`, and `micro_si >= 0`.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Prevents `[E-OMNI-0104]` degraded cards from committing `0x01`.
 */                                                                                                                  // | || [C.4] DOC_CC    ||
#[must_use]                                                                                                          // | || [C.4] MU_CC     ||
pub const fn can_commit_omni_types(card: &OmniTypesFlightCard) -> bool {                                             // | || [C.4] FN_CC     ||
    card.baton_bit == OMNI_TYPES_BATON_BIT                                                                           // | || [C.4] CC_1      ||
        && card.interface_rev == OMNI_TYPES_INTERFACE_REV                                                            // | || [C.4] CC_2      ||
        && card.macro_cpi == 1                                                                                       // | || [C.4] CC_3      ||
        && card.micro_si >= 0                                                                                      // ==| || [C.4] CC_4      ||
}                                                                                                                    // | || [C.4] FN_CCE    ||
/**
 * Atomically verifies [`can_commit_omni_types`] before releasing leaf baton `0x01`.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`OmniTypesFlightCard`] seeking baton commit.
 *
 * # Returns
 * `Ok(OMNI_TYPES_BATON_BIT)` (`0x01`) on clean Commit Law pass.
 *
 * # Errors
 * Returns `Err("E-OMNI-0104")` whenever Commit Law refuses release.
 *
 * # Panics & Invariants
 * Pure `const fn` atomic gate; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0104 | Tryte5 243/0xF3 Halt]`: Returned on Commit Law refusal.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_omni_types_baton(card: &OmniTypesFlightCard) -> Result<u32, &'static str> {                      // | || [C.4] FN_CMT    ||
    if can_commit_omni_types(card) { Ok(OMNI_TYPES_BATON_BIT) } else { Err("E-OMNI-0104") }                        // ==| || [C.4] CMT_RET   ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness States, Contract & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Closes the `.omni` symbol taxonomy leaf cleanly and certifies it ready for scanning.   : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes `OMNI_TYPES_SEALED`, 12B Flight Card & atomic `0x01` commit gate.      : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-heap Wing-7C leaf port sealing `omni::types` with V2 3rd witness.  : || [C.5] ENGINE    ||
// ||   : @closing_contract class=rust_closing.lib | archetype=rust_closing_port | t4_state=+1:PROCEED                  : || [C.5] CONTRACT  ||
// ||   : @closing_contract+ t4_positions=4 | double_rail=true | proof_bound=true | commit_mode=pass_on | no_leak=true  : || [C.5] CONTRACT+ ||
// ||   : @closing_contract+ witness_states=4 | audience=tri | schema_tier=standard | third_key=true                    : || [C.5] CONTR_3   ||
// ||   : @closing_contract+ subsections=4 | groups=4                                                                   : || [C.5] CONTR_4   ||
// ||   : - witness_proceed  (+1:PROCEED)  : `omni::types` verified Sound; committing baton `0x01` cleanly.             : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Leaf rests calmly at equilibrium awaiting next grammar wave.               : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Reverse walk `Closing <-- Audit` localizes taxonomy drift via DAR.         : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : ABI drift or `[E-OMNI-0104]` fault locks `0x01` promotion closed.          : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Isaiah 6:7 (open:WEB) [C73.41[-000+]]                                                    : || [C.5] 3RD_KEY   ||
// ||   :   "He touched my mouth with it, and said, "Behold, this has touched your lips; and your iniquity is taken     : || [C.5] 3RD_TXT   ||
// ||   :    away, and your sin forgiven.""                                                                             : || [C.5] 3RD_TXT+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
