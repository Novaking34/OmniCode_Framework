// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Wing 7A Formatter Leaf: assess (`0x0010`) | [Z:+1] META  || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Seams | M.7 Seal | M.8 Tri-Aud | M.9 Contract           || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX, 3-TIER LEGEND & SUBCLASS MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]----+ || [MIN/REQ] M.0   ||
// || | - [tiers]  [MIN/REQ]=Core bedrock | [STD]=Recommended standard | [OPT/EXT]=Optional domain drawer.              | || [M.0] TIER_KEY  ||
// || | - [ladder] 4-Level Schema: Block (Z=+1) -> Section (M.x) -> Subsection (M.x.y) -> Group (- - [ Group M.x.y.a ]).| || [M.0] HIERARCHY ||
// || | - [class]  rust_opening.leaf : Wing 7A hybrid block-mask & Bedrock/Ext alignment scorer leaf (`0x0010`).        | || [M.0] LEAF_CLS  ||
// || | - [M.1..6] Identity/Seams: @project..@wx_safe [MIN/REQ] + @format/@envelope/@tags [OPT/EXT].                    | || [M.0] ITEM_1    ||
// || | - [M.7..9] Seal/Tri-Aud  : Track 3 KJV+WEB V2 seal, Everyday+Intermediate+Senior/CPI-SI brief & contract.       | || [M.0] ITEM_2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [MIN/REQ] M1..3 ||
// || | ---[ M.1.1: Project & File Lineage ([MIN/REQ]) ]--------------------------------------------------------------- | || [M.1.1] LINEAGE ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          validator/omnicheck/src/fmt/assess.rs                                                            | || [M.1] FILE      ||
// || | ---[ M.2.1: Identity, Strata & Formatter Assess Ontology ([STD]) ]--------------------------------------------- | || [M.2.1] IDENT   ||
// || | - - [ Group M.2.1.a: Canonical Identifiers & Layer Strata ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.2.1.a   ||
// || | @id            omnicode.track7.validator.omnicheck.fmt.assess                                                   | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7: Automated Toolchain - Wing 7A Option A Alignment & Block-Mask Scorer Leaf (`0x0010`)    | || [M.2] LAYER     ||
// || | - - [ Group M.2.1.b: Archetype & Executable Scorer Ontology ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.2.1.b   ||
// || | @archetype     operational | zero_deps | zero_unsafe | tier_1_working                                           | || [M.2] KIND      ||
// || | @ontology      ACTIVE <leaf> [ rust_vault ] | Wing 7A `fmt::assess` (`0x0010`) | Option A 143+1 LF = 144 B      | || [M.2] ONTOLOGY  ||
// || | ---[ M.3.1: Version, Coordinate & Provenance Lifecycle ([STD]) ]----------------------------------------------- | || [M.3.1] LIFE    ||
// || | - - [ Group M.3.1.a: Version & Interface Revision Locks ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.3.1.a   ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV       ||
// || | - - [ Group M.3.1.b: Provenance, Authorship & Repository ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.3.1.b   ||
// || | @created       2026-12-29                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-29                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHOR    ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] REPO      ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.3] END       ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: PLACEMENT | M.5: HARDWARE & SCALE | M.6: SEAMS, INVARIANTS & DRAWER | Z=0 PLACEMENT ]------------------+ || [MIN/REQ] M4..6 ||
// || | ---[ M.4.1: System Placement, Role & Maturity ([STD]) ]-------------------------------------------------------- | || [M.4.1] PLACE   ||
// || | @system        OmniCode Track 7 Structural Validator (`omnicheck::fmt::assess`)                                 | || [M.4] SYSTEM    ||
// || | @role          Compute Option A Hybrid Block Masks & Score Template Alignment, Posture & Bedrock/Ext Landmarks  | || [M.4] ROLE      ||
// || | @maturity      Rev 5 5-Block Hardened | Option A 143+1 `+1:STANDARD` Wing-7A Leaf (`0x0010`)                    | || [M.4] MATURITY  ||
// || | ---[ M.5.1: Hardware Chassis & Complexity Bounds ([STD]) ]----------------------------------------------------- | || [M.5.1] CHASSIS ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | 12B FlightCard | 16B ProofSheet (`0x0010`)        | || [M.5] CHASSIS   ||
// || | @scale         O(N) non-mutating pass over lines computing 60% geometry + 40% structure conformance scores      | || [M.5] SCALE     ||
// || | ---[ M.6.1: Architectural Seams, Invariants & Domain Drawer ([MIN/REQ] + [OPT/EXT]) ]-------------------------- | || [M.6.1] SEAMS   ||
// || | @seams         in: fmt::{types,zones} + crate::core + crate::rules | out: fmt/{engine,mod}.rs                   | || [M.6] SEAMS     ||
// || | @invariants    5-Block Rev 5; exempts Line-1 `#!` on Shell/ShellRunner; separates Bedrock from Ext cleanly      | || [M.6] INVAR     ||
// || | @wx_safe       executable_rust_lib (pure non-mutating alignment assessment; zero filesystem I/O)                | || [M.6] WX_SAFE   ||
// || | - - [ Group M.6.1.a: Optional Domain Metadata Drawer ([OPT/EXT]) ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.6.1.a   ||
// || | @format        rust-2024-option-a-143-col-leaf                                                                  | || [OPT/EXT] FMT   ||
// || | @envelope      closed-143+1-lf-144b-fmt-assess                                                                  | || [OPT/EXT] ENV   ||
// || | @tags          wing7a, fmt, assess, alignment, posture, hybrid-mask, bedrock-vs-ext, shell-shebang, 0x0010      | || [OPT/EXT] TAGS  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.6] END       ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: SCRIPTURE GROUNDING & ALGO-02 V2 SEAL | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - -+ || [MIN/REQ] M.7   ||
// ||   : @scripture_kjv Ezekiel 47:16                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "Hamath, Berothah, Sibraim, which is between the border of Damascus and the border of Hamath; Hazarhatticon,: || [Z:-1] KJV_TXT  ||
// ||   :   which is by the coast of Hauran."                                                                           : || [Z:-1] KJV_TXT2 ||
// ||   : @scripture_web Numbers 34:9                                                                                   : || [Z:-1] WEB (+1) ||
// ||   :   "and the border shall go forth to Ziphron, and the goings out of it shall be at Hazar Enan: this shall be   : || [Z:-1] WEB_TXT  ||
// ||   :   your north border."                                                                                         : || [Z:-1] WEB_TXT2 ||
// ||   : @principle     Exact landmark measurement distinguishes on-template blocks from classic files without guessing: || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:8a695cbd3512ee5f1de0463d:851ef1a955e3b38693ef96e0b7ba00a77c27464db98f994e      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [M.7] FLOOR     ||
// ||                                                                                                                     || [M.8] OPEN      ||
// || +---[ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE BRIEF) | Z=0 ORIENTATION ]----------------------------------+ || [MIN/REQ] M.8   ||
// || | PURPOSE & ARCHITECTURAL ROLE:                                                                                   | || [M.8] HEADER    ||
// || |   Extracts hybrid Option A vs classic block-mask computation, legacy line counting (with bare Line-1 `#!`       | || [M.8] SUMMARY   ||
// || |   shebang exemption for Shell profiles), and full `TemplateAlignment` conformance scoring cleanly from `engine`.| || [M.8] SUMMARY+  ||
// || |   For Everyday Builders: Reports clearly how close any file sits to its official OmniCode template blueprint.   | || [M.8] HUMAN     ||
// || |   For Intermediate Developers: Decouples read-only scoring & ledger-card detection from mutating repair loops.  | || [M.8] INTERMED  ||
// || |   For Senior Engineers & CPI-SI Agents: Zero-dep Wing-7A scoring leaf (`0x0010`, `DIAG_FMT_ASSESS_0501..0504`)  | || [M.8] ENGINE    ||
// || |     producing deterministic `60% geometry + 40% structure` metrics and Bedrock vs Extension landmark deltas.    | || [M.8] ENGINE+   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.8] END       ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [MIN/REQ] M.9   ||
// ||   : @metadata_contract archetype=rust_metadata | modules=10 | tags=24 | seal=V2 | zero_deps=true | no_leak=true   : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=6 | groups=5                            : || [M.9] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [M.9] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Wing 7A Formatter Assess (`0x0010`) | [Z:+1] OPEN  || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Imports | O.2 Pins | O.3 Weights | O.4 PODs | O.5 Model | O.6 Gate              || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Formatter Assess Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]----------+ || [O.0] INDEX     ||
// || | - [class]  rust_opening.leaf : Wing 7A hybrid block-mask & Bedrock/Ext alignment scorer (`0x0010`).             | || [O.0] HOST_CLS  ||
// || | - [O.1]    Module Doc & Uses : Closed `/*! ... */` doc, `types`, `zones`, `core`, `rules` & `DIAG_FMT_ASSESS`.  | || [O.0] ITEM_1    ||
// || | - [O.2]    Revision & Bit    : Locks `FMT_ASSESS_REV == 5` & `FMT_ASSESS_BIT == 0x0010`.                        | || [O.0] ITEM_2    ||
// || | - [O.3]    Scoring Weights   : Pins `GEOMETRY_WEIGHT_PCT == 60` & `STRUCTURE_WEIGHT_PCT == 40` (`== 100`).      | || [O.0] ITEM_3    ||
// || | - [O.4]    POD Telemetry     : `FmtAssessStatus`, 12B `FmtAssessFlightCard` & 16B `FmtAssessProofSheet`.        | || [O.0] ITEM_4    ||
// || | - [O.5..6] Tri-Aud & Gate    : Everyday + Intermediate + Senior/CPI-SI model & `@intake_posture`.               | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Rustdoc & Core Seam Imports | Z=0 IMPORTS ]-----------------------------------------------------+ || [O.1] IMPORTS   ||
// || | DOC: WHAT - Declares inner rustdoc and imports `types`, `zones`, `core`, `rules`, and `DIAG_FMT_ASSESS_*`.      | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps read-only alignment scoring decoupled from mutating repair and disk write loops.              | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed `/*! ... */` documentation followed by explicit named imports inside `O.1.1`.                | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Rustdoc & Named Imports ([MIN/REQ]) ]------------------------------------------------------- | || [O.1.1] IMPORTS ||
// || | - - [ Group O.1.1.a: Inner Docstring & Crate Seam Imports ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/*!
 * Wing 7A hybrid block-mask and Bedrock-vs-Extension alignment scorer leaf (`0x0010`).
 *
 * # Diagnostic & DAR Codes
 * - `[W-FMT-0501 | Tryte5 245/0xF5 Await      | 0:AWAIT    ]`: `DIAG_FMT_ASSESS_LANDMARK_MISSING`.
 * - `[E-FMT-0502 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: `DIAG_FMT_ASSESS_DRIFTED_POSTURE`.
 * - `[I-FMT-0503 | Tryte5 245/0xF5 Await      | 0:AWAIT    ]`: `DIAG_FMT_ASSESS_FRAGMENT_NOTICE`.
 * - `[E-FMT-0504 | Tryte5 243/0xF3 Halt       | NULL:HALT  ]`: `DIAG_FMT_ASSESS_SELF_AUDIT_HALT`.
 */                                                                                                                  // | || [O.1] DOC_END   ||
use std::collections::BTreeSet;                                                                                      // | || [O.1] USE_SET   ||
use super::types::{                                                                                                  // | || [O.1] USE_TY0   ||
    FmtDiagnostic, FmtTemplateProfile, TemplateAlignment, TemplateFamily, TemplatePosture,                           // | || [O.1] USE_TY1   ||
};                                                                                                                   // | || [O.1] USE_TYE   ||
use super::zones::{                                                                                                  // | || [O.1] USE_ZN0   ||
    extract_block1_at_tag_key, extract_chamber_tokens, has_block_marker_line,                                        // | || [O.1] USE_ZN1   ||
    has_bounded_chamber_token, has_contract_marker_line, has_z_relief_line, is_bare_shebang_line,                    // | || [O.1] USE_ZN2   ||
    is_bare_systemd_ini_line, is_bedrock_chamber, is_hull_cap_candidate, split_comment_prefix,                       // | || [O.1] USE_ZN3   ||
};                                                                                                                   // | || [O.1] USE_ZNE   ||
use crate::core::{                                                                                                   // | || [O.1] USE_CR0   ||
    ColumnZoneMetrics, LEGACY_VAULT_COLS, detect_framed_code_rail, is_block_banner_line,                             // | || [O.1] USE_CR1   ||
};                                                                                                                   // | || [O.1] USE_CRE   ||
use crate::error::{                                                                                                  // | || [O.1] USE_ERR0  ||
    DIAG_FMT_ASSESS_DRIFTED_POSTURE, DIAG_FMT_ASSESS_FRAGMENT_NOTICE,                                                // | || [O.1] USE_ERR1  ||
    DIAG_FMT_ASSESS_LANDMARK_MISSING, DIAG_FMT_ASSESS_SELF_AUDIT_HALT, Tryte5Trunk,                                  // | || [O.1] USE_ERR2  ||
};                                                                                                                   // | || [O.1] USE_ERRE  ||
use crate::rules::RuleSet;                                                                                           // | || [O.1] USE_RUL   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Leaf Revision & Bitmask Pins | Z=0 PINS ]--------------------------------------------------------------+ || [O.2] PINS      ||
// || | DOC: WHAT - Locks `FMT_ASSESS_REV == 5` and `FMT_ASSESS_BIT == 0x0010`.                                         | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Anchors bit 4 of Wing 7A's `0x003F` 6-leaf convergence mask statically.                             | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Compile-time `pub const` pins verified statically in Block 4 `A.1`.                                 | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Revision & Leaf Bit Constants ([MIN/REQ]) ]-------------------------------------------------------- | || [O.2.1] CONSTS  ||
// || | - - [ Group O.2.1.a: Rev 5 & Bit 0x0010 ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
/**
 * Interface revision pin for Wing 7A `omnicheck::fmt::assess` (`5`).
 *
 * # Value & Invariants
 * Fixed at `5u32` (Rev 5); verified statically in Block 4 `A.1`.
 */                                                                                                                  // | || [O.2] DOC_REV   ||
pub const FMT_ASSESS_REV: u32 = 5;                                                                                 // ==| || [O.2] PIN_REV   ||
/**
 * Leaf bitmask slot for `fmt::assess` inside Wing 7A `FMT_FULL_MASK` (`0x0010`).
 *
 * # Value & Invariants
 * Fixed at `0x0010u32`; bit 4 of the 6-leaf `0x003F` Wing 7A mask.
 */                                                                                                                  // | || [O.2] DOC_BIT   ||
pub const FMT_ASSESS_BIT: u32 = 0x0010;                                                                            // ==| || [O.2] PIN_BIT   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Conformance Score Weight Constants (`60% + 40% == 100%`) | Z=0 WEIGHTS ]-------------------------------+ || [O.3] WEIGHTS   ||
// || | DOC: WHAT - Locks `GEOMETRY_WEIGHT_PCT == 60` and `STRUCTURE_WEIGHT_PCT == 40`.                                 | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Fixes the deterministic `60/40` Option A alignment weighting formula statically.                    | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Compile-time `pub const` pins verified to sum to `100` in Block 4 `A.1`.                            | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Geometry & Structure Weighting Constants ([MIN/REQ]) ]--------------------------------------------- | || [O.3.1] WEIGHTS ||
// || | - - [ Group O.3.1.a: `GEOMETRY_WEIGHT_PCT == 60` & `STRUCTURE_WEIGHT_PCT == 40` ] - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
/**
 * Weight assigned to Option A line-geometry conformance (`60%`).
 *
 * # Value & Invariants
 * Sums with [`STRUCTURE_WEIGHT_PCT`] to exactly `100`.
 */                                                                                                                  // | || [O.3] DOC_GW    ||
pub const GEOMETRY_WEIGHT_PCT: usize = 60;                                                                         // ==| || [O.3] PIN_GW    ||
/**
 * Weight assigned to Bedrock structural landmark conformance (`40%`).
 *
 * # Value & Invariants
 * Sums with [`GEOMETRY_WEIGHT_PCT`] to exactly `100`.
 */                                                                                                                  // | || [O.3] DOC_SW    ||
pub const STRUCTURE_WEIGHT_PCT: usize = 40;                                                                        // ==| || [O.3] PIN_SW    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Leaf Status Enum & 12B/16B C-ABI POD Telemetry | Z=0 PODS ]--------------------------------------------+ || [O.4] PODS      ||
// || | DOC: WHAT - Defines `FmtAssessStatus`, 12B `FmtAssessFlightCard`, and 16B `FmtAssessProofSheet`.                | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Supplies `fmt::mod` with O(1) stack telemetry certifying leaf `0x0010`.                             | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(C)]` zero-padding PODs verified statically in Block 4 `A.1`.                                | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: `FmtAssessStatus`, Flight Card & Proof Sheet ([STD]) ]--------------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: Quad-State Status & 12B/16B Stack PODs ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
/**
 * Quad-state T4 status enum for Wing 7A `omnicheck::fmt::assess`.
 *
 * # Variants
 * - `Proceed (+1)`: Hybrid block-mask & Bedrock/Ext alignment scoring verified.
 * - `Await (0)`: Missing landmark or fragment notice held cleanly (`W/I-FMT-0501/0503`).
 * - `Rollback (-1)`: Drifted posture detected (`E-FMT-0502`).
 * - `Halt (-2)`: Static caliper or self-audit halt (`E-FMT-0504`).
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum FmtAssessStatus {                                                                                           // | || [O.4] ST_DEF    ||
    /** `+1:PROCEED` -- block-mask & conformance scoring invariants clear. */                                        // | || [O.4] ST_P      ||
    Proceed = 1,                                                                                                     // | || [O.4] ST_PV     ||
    /** `0:AWAIT` -- missing-landmark warning or fragment notice held calmly. */                                     // | || [O.4] ST_A      ||
    Await = 0,                                                                                                       // | || [O.4] ST_AV     ||
    /** `-1:ROLLBACK` -- drifted template posture fault detected. */                                                 // | || [O.4] ST_R      ||
    Rollback = -1,                                                                                                   // | || [O.4] ST_RV     ||
    /** `NULL:HALT` -- static caliper or self-audit invariant halted. */                                             // | || [O.4] ST_H      ||
    Halt = -2,                                                                                                       // | || [O.4] ST_HV     ||
}                                                                                                                  // ==| || [O.4] ST_END    ||
/**
 * Fixed 12-byte C-ABI stack flight card summarizing `fmt::assess` readiness.
 *
 * # Layout & Invariants
 * `#[repr(C)]` POD (`12` bytes, alignment `4`); verified statically in Block 4 `A.1`.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct FmtAssessFlightCard {                                                                                     // | || [O.4] FC_DEF    ||
    /** Geometry conformance weight (`60`). */                                                                       // | || [O.4] FC_1      ||
    pub geometry_weight: u32,                                                                                        // | || [POD] FC_GW     ||
    /** Structure conformance weight (`40`). */                                                                      // | || [O.4] FC_2      ||
    pub structure_weight: u32,                                                                                       // | || [POD] FC_SW     ||
    /** Macro CPI- self-audit posture (`+1` or `-2`). */                                                             // | || [O.4] FC_3      ||
    pub macro_cpi: i8,                                                                                               // | || [POD] FC_MAC    ||
    /** Micro -SI T4 verdict (`+1`, `0`, `-1`, `-2`). */                                                             // | || [O.4] FC_4      ||
    pub micro_si: i8,                                                                                                // | || [POD] FC_MIC    ||
    /** Explicit leaf bit slot (`0x10`). */                                                                          // | || [O.4] FC_5      ||
    pub leaf_bit: u8,                                                                                                // | || [POD] FC_BIT    ||
    /** Explicit zero tail locking 12-byte C-ABI layout (`0`). */                                                    // | || [O.4] FC_6      ||
    pub reserved: u8,                                                                                                // | || [POD] FC_PAD    ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte C-ABI stack Proof Sheet certifying `fmt::assess` (`0x0010`).
 *
 * # Layout & Invariants
 * `#[repr(C)]` POD (`16` bytes, alignment `4`); `earned_baton == 0x0010` strictly when valid.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct FmtAssessProofSheet {                                                                                     // | || [O.4] PS_DEF    ||
    /** Earned leaf baton (`FMT_ASSESS_BIT == 0x0010`), or `0` on failure. */                                        // | || [O.4] PS_1      ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /** Four-bit pass mask across `A.1..A.4` (`0x000F` when all 4 hold). */                                          // | || [O.4] PS_2      ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /** Zero when clean, else `DIAG_FMT_ASSESS_*` subcode (`501..=504`). */                                          // | || [O.4] PS_3      ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /** Section 1 static calipers verdict (`+1` or `-2`). */                                                         // | || [O.4] PS_4      ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /** Section 2 self-audit verdict (`+1` or `-2`). */                                                              // | || [O.4] PS_5      ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /** Section 3 live scoring verdict (`+1`, `0`, `-1`, `-2`). */                                                   // | || [O.4] PS_6      ||
    pub sec3_triad: i8,                                                                                              // | || [POD] PS_S3     ||
    /** Section 4 emergent readiness verdict (`+1`, `0`, `-1`, `-2`). */                                             // | || [O.4] PS_7      ||
    pub sec4_emerge: i8,                                                                                             // | || [POD] PS_S4     ||
    /** Formal validity (`+1` VALID, `-1` INVALID, `-2` CONFUSED). */                                                // | || [O.4] PS_8      ||
    pub validity: i8,                                                                                                // | || [POD] PS_VAL    ||
    /** Live soundness (`+1` SOUND, `0` AWAIT, `-1` UNSOUND). */                                                     // | || [O.4] PS_9      ||
    pub soundness: i8,                                                                                               // | || [POD] PS_SND    ||
    /** Monotone meet (`min`) across `sec1_verify..sec4_emerge`. */                                                  // | || [O.4] PS_10     ||
    pub t4_verdict: i8,                                                                                              // | || [POD] PS_T4     ||
    /** Explicit zero tail locking 16-byte C-ABI layout (`0`). */                                                    // | || [O.4] PS_11     ||
    pub reserved: u8,                                                                                                // | || [POD] PS_PAD    ||
}                                                                                                                  // ==| || [POD] END_PS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Scores how closely any file matches its official OmniCode template without editing it. : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Computes hybrid Option A block masks & Bedrock vs Extension counts cleanly.      : || [O.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-I/O Wing-7A scoring leaf (`0x0010`, `DIAG_FMT_ASSESS_0501..0504`)  : || [O.5] ENGINE    ||
// ||   :   honoring ledger-stream cards, `60/40` weighting, and Shell Line-1 `#!` shebang exemption.                   : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.module | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true    : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Wing 7A Hybrid Masks & Alignment Scorer  | [Z:+1] BODY     || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] Block Masks | [B.2] Alignment Scorer | [B.3] Status | [B.4] WHY & Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]---------+ || [B.0] ORG CHART ||
// || | - [class] rust_body.leaf : Non-mutating Option A block-mask & Bedrock/Ext alignment scorer (`0x0010`).          | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Block Masks  : `is_segment_option_a_framed`, `compute_option_a_block_mask`, legacy counter.  | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Scorer       : `assess_template_alignment` computing `60/40` geometry + structure metrics.   | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Status Gate  : `fmt_assess_eval_status` pure const T4 selector over `60 + 40 == 100` pins.   | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Aud WHY  : Strict zero-`#[test]` Body boundary + `@body_contract`.                       | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Option A Hybrid Block-Mask Segmentation & Legacy Counter | Z=0 MASKS ]------------------------+ || [B.1] MASKS     ||
// || | DOC: WHAT - Classifies Option A framed blocks vs classic `[80, 100]` blocks & ledger-stream framing cards.      | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Enables safe block-by-block hybrid upgrades and exempts Line-1 `#!` shebangs on Shell buffers.      | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Segment detector, per-line boolean mask builder & legacy line counter cleanly inside `B.1.1`.       | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Hybrid Block-Mask Segmentation & Legacy Framed-Line Counter ([MIN/REQ]) ]-------------------------- | || [B.1.1] MASK_FN ||
// || | - - [ Group B.1.1.a: `is_segment_option_a_framed`, `compute_option_a_block_mask` & `count_legacy_framed_lines` ]| || [GRP] B.1.1.a   ||
/**
 * Returns `true` when a slice of lines contains Option A hull caps or framed rails.
 *
 * # Arguments
 * - `seg`: Slice of lines belonging to one candidate Block segment.
 * - `tolerance`: Active near-alignment repair tolerance (`1..=24`).
 * - `profile`: Target [`FmtTemplateProfile`].
 *
 * # Returns
 * `true` if `seg` hosts any Option A hull cap (non-140) or framed rail within tolerance.
 */                                                                                                                  // | || [B.1] DOC_SEG   ||
pub(super) fn is_segment_option_a_framed(                                                                            // | || [B.1] FN_SEG0   ||
    seg: &[&str],                                                                                                    // | || [B.1] FN_SEG1   ||
    tolerance: usize,                                                                                                // | || [B.1] FN_SEG2   ||
    profile: &FmtTemplateProfile,                                                                                    // | || [B.1] FN_SEG3   ||
) -> bool {                                                                                                          // | || [B.1] FN_SEG    ||
    seg.iter().any(|&raw| {                                                                                          // | || [B.1] SEG_A0    ||
        let t = raw.strip_suffix('\r').unwrap_or(raw);                                                               // | || [B.1] SEG_CR    ||
        let wide_cap = is_hull_cap_candidate(t)                                                                      // | || [B.1] SEG_WC0   ||
            && t.len() >= profile.room_right_idx                                                                     // | || [B.1] SEG_WC1   ||
            && t.len() != LEGACY_VAULT_COLS;                                                                         // | || [B.1] SEG_WC2   ||
        let framed_rail = (t.ends_with("||") || t.ends_with("|| */")                                                 // | || [B.1] SEG_FR0A  ||
            || detect_framed_code_rail(t).is_some())                                                                 // | || [B.1] SEG_FR0   ||
            && t.len().abs_diff(profile.target_cols) <= tolerance;                                                   // | || [B.1] SEG_FR1   ||
        wide_cap || framed_rail                                                                                      // | || [B.1] SEG_OR    ||
    })                                                                                                             // ==| || [B.1] SEG_RET   ||
}                                                                                                                    // | || [B.1] FN_SEGE   ||
/**
 * Computes per-line mask of Option A framed blocks vs classic `[80, 100]` blocks.
 *
 * Also recognizes hybrid ledger-stream files (`[[seals]]` + `[groups.*]`) where framed cards
 * surround unframed TOML data entries.
 *
 * # Arguments
 * - `raw_lines`: All lines in the file (possibly containing `\r`).
 * - `tolerance`: Active near-alignment repair tolerance.
 * - `profile`: Target [`FmtTemplateProfile`].
 *
 * # Returns
 * Tuple `(per_line_mask, framed_banner_block_count)`.
 */                                                                                                                  // | || [B.1] DOC_MSK   ||
pub(super) fn compute_option_a_block_mask(                                                                           // | || [B.1] FN_MSK0   ||
    raw_lines: &[&str],                                                                                              // | || [B.1] FN_MSK1   ||
    tolerance: usize,                                                                                                // | || [B.1] FN_MSK2   ||
    profile: &FmtTemplateProfile,                                                                                    // | || [B.1] FN_MSK3   ||
) -> (Vec<bool>, usize) {                                                                                            // | || [B.1] FN_MSK    ||
    let banners: [&str; 5] = ["BLOCK 1:", "BLOCK 2:", "BLOCK 3:", "BLOCK 4:", "BLOCK 5:"];                           // | || [B.1] MSK_BN    ||
    let mut segs: Vec<(usize, bool)> = Vec::new();                                                                   // | || [B.1] MSK_SG    ||
    for (idx, &raw) in raw_lines.iter().enumerate() {                                                                // | || [B.1] MSK_LP    ||
        if !banners.iter().any(|m| is_block_banner_line(raw, m)) { continue; }                                       // | || [B.1] MSK_SK    ||
        let mut start = idx;                                                                                         // | || [B.1] MSK_ST    ||
        if idx > 0 {                                                                                                 // | || [B.1] MSK_P0    ||
            let prev = raw_lines[idx - 1].strip_suffix('\r').unwrap_or(raw_lines[idx - 1]);                          // | || [B.1] MSK_P1    ||
            let (_, prev_rest) = split_comment_prefix(prev);                                                         // | || [B.1] MSK_P2    ||
            let is_classic_beam = prev_rest.len() >= 20 && prev_rest.bytes().all(|b| b == b'=');                     // | || [B.1] MSK_P3    ||
            let is_shared_floor = idx >= 2                                                                           // | || [B.1] MSK_P4    ||
                && raw_lines[idx - 2]                                                                                // | || [B.1] MSK_P5A   ||
                    .strip_suffix('\r').unwrap_or(raw_lines[idx - 2]).contains("||");                                // | || [B.1] MSK_P5    ||
            if is_classic_beam || (is_hull_cap_candidate(prev) && !is_shared_floor) {                                // | || [B.1] MSK_P6    ||
                start = idx - 1;                                                                                     // | || [B.1] MSK_P7    ||
            }                                                                                                        // | || [B.1] MSK_P8    ||
        }                                                                                                            // | || [B.1] MSK_PE    ||
        if segs.last().is_none_or(|&(prev_s, _)| start > prev_s) { segs.push((start, true)); }                       // | || [B.1] MSK_PS    ||
    }                                                                                                                // | || [B.1] MSK_LPE   ||
    if segs.is_empty() { return (vec![true; raw_lines.len()], 1); }                                                  // | || [B.1] MSK_EM    ||
    let mut mask = vec![false; raw_lines.len()];                                                                     // | || [B.1] MSK_V     ||
    if segs[0].0 > 0 {                                                                                               // | || [B.1] MSK_L0    ||
        let lead_framed = is_segment_option_a_framed(&raw_lines[..segs[0].0], tolerance, profile);                   // | || [B.1] MSK_L1    ||
        for slot in &mut mask[..segs[0].0] { *slot = lead_framed; }                                                  // | || [B.1] MSK_L2    ||
    }                                                                                                                // | || [B.1] MSK_LE    ||
    let mut framed_blocks = 0usize;                                                                                  // | || [B.1] MSK_FB    ||
    for i in 0..segs.len() {                                                                                         // | || [B.1] MSK_S0    ||
        let start = segs[i].0;                                                                                       // | || [B.1] MSK_S1    ||
        let end = segs.get(i + 1).map_or(raw_lines.len(), |&(s, _)| s);                                              // | || [B.1] MSK_S2    ||
        let seg_lines = &raw_lines[start..end];                                                                      // | || [B.1] MSK_S3    ||
        let framed = is_segment_option_a_framed(seg_lines, tolerance, profile);                                      // | || [B.1] MSK_S4    ||
        if framed && segs[i].1 { framed_blocks += 1; }                                                               // | || [B.1] MSK_S5    ||
        let is_ledger_stream = framed                                                                                // | || [B.1] MSK_LG0   ||
            && seg_lines.iter().any(|l| l.trim() == "[[seals]]")                                                     // | || [B.1] MSK_LG1   ||
            && seg_lines.iter().any(|l| l.trim().starts_with("[groups."));                                           // | || [B.1] MSK_LG2   ||
        if is_ledger_stream {                                                                                        // | || [B.1] MSK_C0    ||
            let mut in_card = false;                                                                                 // | || [B.1] MSK_C1    ||
            for (rel_idx, &raw) in seg_lines.iter().enumerate() {                                                    // | || [B.1] MSK_C2    ||
                let t = raw.strip_suffix('\r').unwrap_or(raw);                                                       // | || [B.1] MSK_C3    ||
                let wide_cap = is_hull_cap_candidate(t)                                                              // | || [B.1] MSK_C4    ||
                    && t.len() >= profile.room_right_idx && t.len() != LEGACY_VAULT_COLS;                            // | || [B.1] MSK_C5    ||
                if wide_cap {                                                                                        // | || [B.1] MSK_C6    ||
                    mask[start + rel_idx] = true;                                                                    // | || [B.1] MSK_C7    ||
                    if !in_card {                                                                                    // | || [B.1] MSK_C8    ||
                        in_card = true;                                                                              // | || [B.1] MSK_C9    ||
                    } else {                                                                                         // | || [B.1] MSK_CA    ||
                        let continues = seg_lines[rel_idx + 1..]                                                     // | || [B.1] MSK_CB    ||
                            .iter().map(|l| l.strip_suffix('\r').unwrap_or(l))                                       // | || [B.1] MSK_CC    ||
                            .find(|l| !l.trim().is_empty())                                                          // | || [B.1] MSK_CD    ||
                            .is_some_and(|next| next.starts_with("# || "));                                          // | || [B.1] MSK_CE    ||
                        in_card = continues;                                                                         // | || [B.1] MSK_CF    ||
                    }                                                                                                // | || [B.1] MSK_CG    ||
                } else if in_card {                                                                                  // | || [B.1] MSK_CH    ||
                    mask[start + rel_idx] = !t.trim().is_empty();                                                    // | || [B.1] MSK_CI    ||
                }                                                                                                    // | || [B.1] MSK_CJ    ||
            }                                                                                                        // | || [B.1] MSK_CK    ||
        } else {                                                                                                     // | || [B.1] MSK_EL    ||
            for slot in &mut mask[start..end] { *slot = framed; }                                                    // | || [B.1] MSK_EL1   ||
        }                                                                                                            // | || [B.1] MSK_CE2   ||
    }                                                                                                                // | || [B.1] MSK_SE    ||
    (mask, framed_blocks)                                                                                          // ==| || [B.1] MSK_RET   ||
}                                                                                                                    // | || [B.1] FN_MSKE   ||
/**
 * Counts evaluable framed lines in a legacy/untemplated buffer, exempting blanks, bare `#endif`,
 * and bare Line-1 `#!` shebangs on Shell profiles.
 *
 * # Arguments
 * - `raw_lines`: Slice of lines from the untemplated buffer.
 * - `family`: Active [`TemplateFamily`] governing Line-1 `#!` exemption.
 *
 * # Returns
 * Count of non-exempt lines contributing to `framed_lines`.
 */                                                                                                                  // | || [B.1] DOC_CLF   ||
pub(super) fn count_legacy_framed_lines(raw_lines: &[&str], family: TemplateFamily) -> usize {                       // | || [B.1] FN_CLF    ||
    raw_lines                                                                                                        // | || [B.1] CLF_0     ||
        .iter()                                                                                                      // | || [B.1] CLF_1     ||
        .enumerate()                                                                                                 // | || [B.1] CLF_2     ||
        .filter(|&(idx, l)| {                                                                                        // | || [B.1] CLF_3     ||
            let line = l.strip_suffix('\r').unwrap_or(l);                                                            // | || [B.1] CLF_4     ||
            let t = line.trim();                                                                                     // | || [B.1] CLF_5     ||
            let is_shb = idx == 0 && is_bare_shebang_line(family, line);                                             // | || [B.1] CLF_6     ||
            let is_sdi = is_bare_systemd_ini_line(family, line);                                                     // | || [B.1] CLF_6B    ||
            !t.is_empty() && !is_shb && !is_sdi && !(t.starts_with("#endif") && !t.contains("||"))                   // | || [B.1] CLF_7     ||
        })                                                                                                           // | || [B.1] CLF_8     ||
        .count()                                                                                                   // ==| || [B.1] CLF_RET   ||
}                                                                                                                    // | || [B.1] FN_CLFE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Complete Bedrock-vs-Extension Alignment Conformance Scorer | Z=0 SCORER ]-------------------+ || [B.2] SCORER    ||
// || | DOC: WHAT - Computes `TemplateAlignment` across blocks, chambers, tags, flows, contracts, Z-relief & zones.     | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Quantifies OnTemplate / Fragment / Near / Drifted / Classic / Raw posture deterministically.        | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - `assess_template_alignment` applying `60% geometry + 40% structure` cleanly inside `B.2.1`.         | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: `assess_template_alignment` Conformance Scorer ([MIN/REQ]) ]--------------------------------------- | || [B.2.1] SCORE   ||
// || | - - [ Group B.2.1.a: Bedrock vs Extension Landmark & Posture Evaluator ] - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
/**
 * Computes [`TemplateAlignment`] comparing `raw_lines` against `profile`'s Option A goal.
 *
 * # Arguments
 * - `raw_lines`: Input source lines.
 * - `skipped_legacy`: `true` when `should_skip_as_legacy` routed the buffer untemplated.
 * - `changed`: `true` when Tier-1 formatting or CRLF normalization altered text.
 * - `diagnostics`: Blocking Tier-2 or Tier-3 diagnostics collected during formatting.
 * - `profile`: Target [`FmtTemplateProfile`].
 * - `line_counts`: Tuple `(aligned_lines, framed_lines)` observed during line pass.
 * - `framed_blocks`: Number of Option A framed Block banners detected.
 * - `zone_metrics`: Asymmetric column-zone distribution collected across framed lines.
 *
 * # Returns
 * Populated [`TemplateAlignment`] with `60/40` weighted score and missing Bedrock landmarks.
 */                                                                                                                  // | || [B.2] DOC_AS    ||
#[allow(clippy::too_many_arguments)]                                                                                 // | || [B.2] AS_ALW    ||
pub(super) fn assess_template_alignment(                                                                             // | || [B.2] FN_AS0    ||
    raw_lines: &[&str],                                                                                              // | || [B.2] FN_AS1    ||
    skipped_legacy: bool,                                                                                            // | || [B.2] FN_AS2    ||
    changed: bool,                                                                                                   // | || [B.2] FN_AS3    ||
    diagnostics: &[FmtDiagnostic],                                                                                   // | || [B.2] FN_AS4    ||
    profile: &FmtTemplateProfile,                                                                                    // | || [B.2] FN_AS5    ||
    line_counts: (usize, usize),                                                                                     // | || [B.2] FN_AS6    ||
    framed_blocks: usize,                                                                                            // | || [B.2] FN_AS7    ||
    zone_metrics: ColumnZoneMetrics,                                                                                 // | || [B.2] FN_AS8    ||
) -> TemplateAlignment {                                                                                             // | || [B.2] FN_AS     ||
    let (aligned_lines, framed_lines) = line_counts;                                                                 // | || [B.2] AS_LC     ||
    let mut present_mask = 0u8;                                                                                      // | || [B.2] AS_PM     ||
    let mut blocks_matched = 0usize;                                                                                 // | || [B.2] AS_BM     ||
    let mut missing_landmarks = Vec::new();                                                                          // | || [B.2] AS_ML     ||
    if skipped_legacy {                                                                                              // | || [B.2] AS_LG0    ||
        missing_landmarks.push(format!("Option A {}-col hull", profile.target_cols));                                // | || [B.2] AS_LG1    ||
    }                                                                                                                // | || [B.2] AS_LGE    ||
    for (idx, b) in profile.block_markers.iter().enumerate() {                                                       // | || [B.2] AS_B0     ||
        if raw_lines.iter().any(|l| has_block_marker_line(l, b)) {                                                   // | || [B.2] AS_B1     ||
            blocks_matched += 1;                                                                                     // | || [B.2] AS_B2     ||
            if idx < 5 { present_mask |= 1u8 << idx; }                                                               // | || [B.2] AS_B3     ||
        }                                                                                                            // | || [B.2] AS_B4     ||
    }                                                                                                                // | || [B.2] AS_BE     ||
    let is_block_fragment = !skipped_legacy && present_mask != 0 && present_mask != 0x1F;                            // | || [B.2] AS_FR     ||
    let has_blk = |b_num: usize| -> bool {                                                                           // | || [B.2] AS_HB0    ||
        let bit = (1..=5).contains(&b_num) && (present_mask & (1u8 << (b_num - 1))) != 0;                            // | || [B.2] AS_HB1A   ||
        !is_block_fragment || bit                                                                                    // | || [B.2] AS_HB1    ||
    };                                                                                                               // | || [B.2] AS_HBE    ||
    let blocks_expected = if is_block_fragment {                                                                     // | || [B.2] AS_BX0    ||
        blocks_matched                                                                                               // | || [B.2] AS_BX1    ||
    } else {                                                                                                         // | || [B.2] AS_BX2    ||
        for (idx, b) in profile.block_markers.iter().enumerate() {                                                   // | || [B.2] AS_BX3    ||
            if idx < 5 && (present_mask & (1u8 << idx)) == 0 {                                                       // | || [B.2] AS_BX4    ||
                missing_landmarks.push(b.trim_end_matches(':').to_string());                                         // | || [B.2] AS_BX5    ||
            }                                                                                                        // | || [B.2] AS_BX6    ||
        }                                                                                                            // | || [B.2] AS_BX7    ||
        profile.block_markers.len()                                                                                  // | || [B.2] AS_BX8    ||
    };                                                                                                               // | || [B.2] AS_BXE    ||
    let expected_chambers: Vec<&String> = profile                                                                    // | || [B.2] AS_CH0    ||
        .bedrock_chambers                                                                                            // | || [B.2] AS_CH1    ||
        .iter()                                                                                                      // | || [B.2] AS_CH2    ||
        .filter(|ch| {                                                                                               // | || [B.2] AS_CH3    ||
            let b_num = match ch.as_bytes().first().copied() {                                                       // | || [B.2] AS_CH4    ||
                Some(b'M') => 1, Some(b'O') => 2, Some(b'B') => 3,                                                   // | || [B.2] AS_CH5A   ||
                Some(b'A') => 4, Some(b'C') => 5, _ => 0,                                                            // | || [B.2] AS_CH5    ||
            };                                                                                                       // | || [B.2] AS_CH6    ||
            b_num == 0 || has_blk(b_num)                                                                             // | || [B.2] AS_CH7    ||
        })                                                                                                           // | || [B.2] AS_CH8    ||
        .collect();                                                                                                  // | || [B.2] AS_CHE    ||
    let mut bedrock_chambers_matched = 0usize;                                                                       // | || [B.2] AS_CM0    ||
    let mut missing_chambers_list = Vec::new();                                                                      // | || [B.2] AS_CM1    ||
    for ch in &expected_chambers {                                                                                   // | || [B.2] AS_CM2    ||
        if raw_lines.iter().any(|l| has_bounded_chamber_token(l, ch)) {                                              // | || [B.2] AS_CM3    ||
            bedrock_chambers_matched += 1;                                                                           // | || [B.2] AS_CM4    ||
        } else {                                                                                                     // | || [B.2] AS_CM5    ||
            missing_chambers_list.push((*ch).clone());                                                               // | || [B.2] AS_CM6    ||
        }                                                                                                            // | || [B.2] AS_CM7    ||
    }                                                                                                                // | || [B.2] AS_CME    ||
    if !missing_chambers_list.is_empty() {                                                                           // | || [B.2] AS_MC0    ||
        if missing_chambers_list.len() <= 10 {                                                                       // | || [B.2] AS_MC1    ||
            missing_landmarks.extend(missing_chambers_list);                                                         // | || [B.2] AS_MC2    ||
        } else {                                                                                                     // | || [B.2] AS_MC3    ||
            missing_landmarks.push(format!("chambers(-{})", missing_chambers_list.len()));                           // | || [B.2] AS_MC4    ||
        }                                                                                                            // | || [B.2] AS_MC5    ||
    }                                                                                                                // | || [B.2] AS_MCE    ||
    let rules = RuleSet::builtin_rev5();                                                                             // | || [B.2] AS_RL     ||
    let std_tags: BTreeSet<&str> = rules.all_standard_metadata_tags().into_iter().collect();                         // | || [B.2] AS_ST     ||
    let mut found_block1_tags: BTreeSet<String> = BTreeSet::new();                                                   // | || [B.2] AS_FT0    ||
    if has_blk(1) {                                                                                                  // | || [B.2] AS_FT1    ||
        for l in raw_lines {                                                                                         // | || [B.2] AS_FT2    ||
            if has_block_marker_line(l, "BLOCK 2:") { break; }                                                       // | || [B.2] AS_FT3    ||
            if let Some(key) = extract_block1_at_tag_key(l, profile.target_cols) {                                   // | || [B.2] AS_FT4    ||
                found_block1_tags.insert(key);                                                                       // | || [B.2] AS_FT5    ||
            }                                                                                                        // | || [B.2] AS_FT6    ||
        }                                                                                                            // | || [B.2] AS_FT7    ||
    }                                                                                                                // | || [B.2] AS_FTE    ||
    let expected_tags: &[String] = if has_blk(1) { &profile.bedrock_tags } else { &[] };                             // | || [B.2] AS_ET     ||
    let mut bedrock_tags_matched = 0usize;                                                                           // | || [B.2] AS_TM0    ||
    let mut missing_tags = Vec::new();                                                                               // | || [B.2] AS_TM1    ||
    for tag in expected_tags {                                                                                       // | || [B.2] AS_TM2    ||
        if found_block1_tags.contains(tag.as_str()) {                                                                // | || [B.2] AS_TM3    ||
            bedrock_tags_matched += 1;                                                                               // | || [B.2] AS_TM4    ||
        } else {                                                                                                     // | || [B.2] AS_TM5    ||
            missing_tags.push(format!("@{tag}"));                                                                    // | || [B.2] AS_TM6    ||
        }                                                                                                            // | || [B.2] AS_TM7    ||
    }                                                                                                                // | || [B.2] AS_TME    ||
    if !missing_tags.is_empty() {                                                                                    // | || [B.2] AS_MT0    ||
        if missing_tags.len() <= 6 {                                                                                 // | || [B.2] AS_MT1    ||
            missing_landmarks.extend(missing_tags);                                                                  // | || [B.2] AS_MT2    ||
        } else {                                                                                                     // | || [B.2] AS_MT3    ||
            missing_landmarks.push(format!("tags(-{})", missing_tags.len()));                                        // | || [B.2] AS_MT4    ||
        }                                                                                                            // | || [B.2] AS_MT5    ||
    }                                                                                                                // | || [B.2] AS_MTE    ||
    let ext_tags_count = found_block1_tags                                                                           // | || [B.2] AS_XT0    ||
        .iter()                                                                                                      // | || [B.2] AS_XT1A   ||
        .filter(|k| !std_tags.contains(k.as_str()) && k.as_str() != "metadata_contract")                             // | || [B.2] AS_XT1B   ||
        .count();                                                                                                    // | || [B.2] AS_XT1    ||
    let ext_chambers_count = extract_chamber_tokens(raw_lines.iter().copied())                                       // | || [B.2] AS_XC0    ||
        .into_iter().filter(|tok| !is_bedrock_chamber(tok)).count();                                                 // | || [B.2] AS_XC1    ||
    let expected_flows: Vec<&String> = profile                                                                       // | || [B.2] AS_FL0    ||
        .bedrock_flow_markers                                                                                        // | || [B.2] AS_FL1    ||
        .iter()                                                                                                      // | || [B.2] AS_FL2    ||
        .filter(|f| match f.as_str() {                                                                               // | || [B.2] AS_FL3    ||
            "METADATA --> OPENING" => has_blk(1),                                                                    // | || [B.2] AS_FL4    ||
            "OPENING --> BODY" => has_blk(2),                                                                        // | || [B.2] AS_FL5    ||
            "BODY --> AUDIT" => has_blk(3),                                                                          // | || [B.2] AS_FL6    ||
            "AUDIT --> CLOSING" => has_blk(4) || has_blk(5),                                                         // | || [B.2] AS_FL7    ||
            _ => true,                                                                                               // | || [B.2] AS_FL8    ||
        })                                                                                                           // | || [B.2] AS_FL9    ||
        .collect();                                                                                                  // | || [B.2] AS_FLE    ||
    let mut flow_matched = 0usize;                                                                                   // | || [B.2] AS_FM0    ||
    for f in &expected_flows {                                                                                       // | || [B.2] AS_FM1    ||
        if raw_lines.iter().any(|l| l.contains(f.as_str())) { flow_matched += 1; }                                   // | || [B.2] AS_FM2    ||
        else { missing_landmarks.push((*f).clone()); }                                                               // | || [B.2] AS_FM3    ||
    }                                                                                                                // | || [B.2] AS_FME    ||
    let expected_contracts: Vec<&String> = profile                                                                   // | || [B.2] AS_CT0    ||
        .contract_markers                                                                                            // | || [B.2] AS_CT1    ||
        .iter()                                                                                                      // | || [B.2] AS_CT2    ||
        .filter(|c| match c.as_str() {                                                                               // | || [B.2] AS_CT3    ||
            "@metadata_contract" | "@scripture_seal" => has_blk(1),                                                  // | || [B.2] AS_CT4    ||
            "@intake_posture" => has_blk(2),                                                                         // | || [B.2] AS_CT5    ||
            "@body_contract" => has_blk(3),                                                                          // | || [B.2] AS_CT6    ||
            "@audit_contract" => has_blk(4),                                                                         // | || [B.2] AS_CT7    ||
            "@closing_contract" | "@scripture_third_key" | "@scripture_web_echo" => has_blk(5),                      // | || [B.2] AS_CT8    ||
            _ => true,                                                                                               // | || [B.2] AS_CT9    ||
        })                                                                                                           // | || [B.2] AS_CTA    ||
        .collect();                                                                                                  // | || [B.2] AS_CTE    ||
    let mut contracts_matched = 0usize;                                                                              // | || [B.2] AS_KM0    ||
    for c in &expected_contracts {                                                                                   // | || [B.2] AS_KM1    ||
        if raw_lines.iter().any(|l| has_contract_marker_line(l, c)) { contracts_matched += 1; }                      // | || [B.2] AS_KM2    ||
        else { missing_landmarks.push((*c).clone()); }                                                               // | || [B.2] AS_KM3    ||
    }                                                                                                                // | || [B.2] AS_KME    ||
    let z_relief_matched = profile                                                                                   // | || [B.2] AS_ZR0    ||
        .z_relief_markers                                                                                            // | || [B.2] AS_ZR1A   ||
        .iter()                                                                                                      // | || [B.2] AS_ZR1B   ||
        .filter(|z| raw_lines.iter().any(|l| has_z_relief_line(l, z)))                                               // | || [B.2] AS_ZR1C   ||
        .count();                                                                                                    // | || [B.2] AS_ZR1    ||
    let expects_exec_here = profile.expects_exec_port && has_blk(5);                                                 // | || [B.2] AS_EX0    ||
    let has_exec_port = raw_lines.iter().any(|l| l.contains("C.1") && l.contains("[EXEC]"));                         // | || [B.2] AS_EX1    ||
    if expects_exec_here && !has_exec_port { missing_landmarks.push("C.1 [EXEC]".to_string()); }                     // | || [B.2] AS_EX2    ||
    let geometry_pct = if skipped_legacy || framed_lines == 0 {                                                      // | || [B.2] AS_GP0    ||
        0u8                                                                                                          // | || [B.2] AS_GP1    ||
    } else {                                                                                                         // | || [B.2] AS_GP2    ||
        ((aligned_lines * 100) / framed_lines).min(100) as u8                                                        // | || [B.2] AS_GP3    ||
    };                                                                                                               // | || [B.2] AS_GPE    ||
    let matched_landmarks = blocks_matched + bedrock_chambers_matched + bedrock_tags_matched                         // | || [B.2] AS_ML0    ||
        + flow_matched + contracts_matched + z_relief_matched                                                        // | || [B.2] AS_ML1    ||
        + usize::from(expects_exec_here && has_exec_port);                                                           // | || [B.2] AS_ML2    ||
    let expected_landmarks = blocks_expected + expected_chambers.len() + expected_tags.len()                         // | || [B.2] AS_EL0    ||
        + expected_flows.len() + expected_contracts.len() + profile.z_relief_markers.len()                           // | || [B.2] AS_EL1    ||
        + usize::from(expects_exec_here);                                                                            // | || [B.2] AS_EL2    ||
    let structure_pct = (matched_landmarks * 100)                                                                    // | || [B.2] AS_SP0    ||
        .checked_div(expected_landmarks).map_or(100, |v| v.min(100)) as u8;                                          // | || [B.2] AS_SP1    ||
    let alignment_pct = if skipped_legacy {                                                                          // | || [B.2] AS_AP0    ||
        if structure_pct == 0 { 0 }                                                                                  // | || [B.2] AS_AP1    ||
        else { ((usize::from(structure_pct) * STRUCTURE_WEIGHT_PCT) / 100).clamp(1, 100) as u8 }                     // | || [B.2] AS_AP2    ||
    } else {                                                                                                         // | || [B.2] AS_AP3    ||
        let weighted = usize::from(geometry_pct) * GEOMETRY_WEIGHT_PCT                                               // | || [B.2] AS_AP4    ||
            + usize::from(structure_pct) * STRUCTURE_WEIGHT_PCT;                                                     // | || [B.2] AS_AP5    ||
        (weighted / 100).min(100) as u8                                                                              // | || [B.2] AS_AP6    ||
    };                                                                                                               // | || [B.2] AS_APE    ||
    let has_140_cap = raw_lines.iter().any(|l| {                                                                     // | || [B.2] AS_140    ||
        let t = l.strip_suffix('\r').unwrap_or(l);                                                                   // | || [B.2] AS_141    ||
        is_hull_cap_candidate(t) && t.len() == LEGACY_VAULT_COLS                                                     // | || [B.2] AS_142    ||
    });                                                                                                              // | || [B.2] AS_14E    ||
    let posture = if skipped_legacy {                                                                                // | || [B.2] AS_PS0    ||
        if blocks_matched > 0 || has_140_cap { TemplatePosture::UntemplatedClassic }                                 // | || [B.2] AS_PS1    ||
        else { TemplatePosture::UntemplatedRaw }                                                                     // | || [B.2] AS_PS2    ||
    } else if !diagnostics.is_empty() {                                                                              // | || [B.2] AS_PS3    ||
        TemplatePosture::DriftedTemplate                                                                             // | || [B.2] AS_PS4    ||
    } else if changed {                                                                                              // | || [B.2] AS_PS5    ||
        TemplatePosture::NearTemplate                                                                                // | || [B.2] AS_PS6    ||
    } else if blocks_matched == profile.block_markers.len()                                                          // | || [B.2] AS_PS7    ||
        && framed_blocks >= profile.block_markers.len()                                                              // | || [B.2] AS_PS8    ||
    {                                                                                                                // | || [B.2] AS_PS9    ||
        TemplatePosture::OnTemplate                                                                                  // | || [B.2] AS_PSA    ||
    } else {                                                                                                         // | || [B.2] AS_PSB    ||
        TemplatePosture::OnTemplateFragment                                                                          // | || [B.2] AS_PSC    ||
    };                                                                                                               // | || [B.2] AS_PSE    ||
    TemplateAlignment {                                                                                              // | || [B.2] AS_OUT0   ||
        family: profile.family, source: profile.source.clone(), posture,                                             // | || [B.2] AS_OUT1   ||
        target_cols: profile.target_cols, target_pillar_idx: profile.pillar_idx,                                     // | || [B.2] AS_OUT2   ||
        blocks_matched, blocks_expected, chambers_matched: bedrock_chambers_matched,                                 // | || [B.2] AS_OUT3   ||
        chambers_expected: expected_chambers.len(), bedrock_chambers_matched,                                        // | || [B.2] AS_OUT4   ||
        bedrock_chambers_expected: expected_chambers.len(), bedrock_tags_matched,                                    // | || [B.2] AS_OUT5   ||
        bedrock_tags_expected: expected_tags.len(), ext_tags_count, ext_chambers_count,                              // | || [B.2] AS_OUT6   ||
        contracts_matched, contracts_expected: expected_contracts.len(), z_relief_matched,                           // | || [B.2] AS_OUT7   ||
        z_relief_expected: profile.z_relief_markers.len(), has_exec_port, aligned_lines,                             // | || [B.2] AS_OUT8   ||
        framed_lines, geometry_pct, structure_pct, alignment_pct, zone_metrics, missing_landmarks,                   // | || [B.2] AS_OUT9   ||
    }                                                                                                              // ==| || [B.2] AS_RET    ||
}                                                                                                                    // | || [B.2] FN_ASE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Quad-State Assess Status Selector | Z=0 STATUS ]-----------------------------------------+ || [B.3] STATUS    ||
// || | DOC: WHAT - Evaluates `(geom_weight, struct_weight)` into [`FmtAssessStatus`].                                  | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Guards the exact `60 + 40 == 100` scoring balance statically and dynamically.                       | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` checking weight sum and non-zero inputs inside `B.3.1`.                             | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: `fmt_assess_eval_status` Quad-State Selector ([MIN/REQ]) ]----------------------------------------- | || [B.3.1] EVAL_FN ||
// || | - - [ Group B.3.1.a: Pure Const Conformance Weight Evaluator ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/**
 * Classifies `(geom_weight, struct_weight)` into a [`FmtAssessStatus`].
 *
 * # Arguments
 * - `geom_weight`: Geometry weight percentage (normally `60`).
 * - `struct_weight`: Structure weight percentage (normally `40`).
 *
 * # Returns
 * `Halt` if both are zero, `Proceed` if `60 + 40`, `Rollback` if sum `!= 100`, else `Await`.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub const fn fmt_assess_eval_status(geom_weight: usize, struct_weight: usize) -> FmtAssessStatus {                   // | || [B.3] FN_EV     ||
    if geom_weight == 0 && struct_weight == 0 {                                                                      // | || [B.3] EV_H0     ||
        return FmtAssessStatus::Halt;                                                                                // | || [B.3] EV_H1     ||
    }                                                                                                                // | || [B.3] EV_HE     ||
    if geom_weight == GEOMETRY_WEIGHT_PCT && struct_weight == STRUCTURE_WEIGHT_PCT {                                 // | || [B.3] EV_P0     ||
        FmtAssessStatus::Proceed                                                                                   // ==| || [B.3] EV_P1     ||
    } else if geom_weight + struct_weight != 100 {                                                                   // | || [B.3] EV_R0     ||
        FmtAssessStatus::Rollback                                                                                    // | || [B.3] EV_R1     ||
    } else {                                                                                                         // | || [B.3] EV_A0     ||
        FmtAssessStatus::Await                                                                                       // | || [B.3] EV_A1     ||
    }                                                                                                                // | || [B.3] EV_END    ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Reports exact alignment percentages and missing landmarks cleanly without editing.     : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Handles hybrid Option A/classic blocks, ledger cards, and Shell `#!` cleanly.    : || [B.4] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-I/O Wing-7A `rust_body.leaf` (`0x0010`) cleanly separated from     : || [B.4] ENGINE    ||
// ||   :   Block 4 verification (`#[test]` strictly excluded from Block 3).                                            : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.module | archetype=operational | subsystems=3 | zero_deps=true                 : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri | schema_tier=standard                         : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ subsections=3 | groups=3                                                                      : || [B.4] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT BLOCK | [V-SPACE] +1 VERITAS | BODY --> AUDIT | Formatter Assess Calipers & 1x Proof | [Z:+1] AUDIT  || [Z:+1] AUDIT    ||
// || Level 2 Proofs: [A.0] Index | [A.1] VERIFY | [A.2] VALIDATE | [A.3] ASSERT | [A.4] EMERGE | [A.5] PROOF | [A.6] WHY || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: AUDIT INDEX (class=rust_audit.leaf | 4x4 Fractal DAR | BODY --> AUDIT) | Z=0 INDEX ]-------------------+ || [REQ] A.0 INDEX ||
// || | - [A.1] [VERIFY]   [MIN/REQ] Static Calipers  : 12B/16B PODs, Rev 5, `60 + 40 == 100`, `0x0010` & DAR subcodes. | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] [MIN/REQ] Self-Audit Probe : `assess_self_audit()` verifying posture, `#!` & `60/40` math.   | || [A.0] ITEM_2    ||
// || | - [A.3] [ASSERT]   [STD]     Triad & DAR Map  : Quad-state Signal Triad (`W/E/I-FMT-0501..0504` -> Tryte5).     | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   [STD]     Inline 4-Sec Mod : `#[cfg(test)]` 4-section ontological tests (`Sec 1..Sec 4`).    | || [A.0] ITEM_4    ||
// || | - [A.5] [PROOF]    [STD]     16B Proof Sheet  : `fmt_assess_proof_sheet()` certifying `0x0010` in 1x pass.      | || [A.0] ITEM_5    ||
// || | - [A.6] [WHY]      [MIN/REQ] Audit Contract   : Tri-Audience WHY + `@audit_contract`.                           | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Compile-Time ABI, `60/40` Weight & DAR Subcode Calipers | Z=0 STATIC ]------------------------+ || [A.1] STATIC    ||
// || | DOC: WHAT - Pins 12B/16B PODs, Rev 5, bit `0x0010`, `60 + 40 == 100` & `DIAG_FMT_ASSESS_0501..0504`.            | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents `fmt::assess` from compiling if scoring weights or POD layouts drift.                      | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Individual `const _: () = assert!(...)` calipers paired with `pub const fn fmt_assess_static_proof`.| || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static POD, Weight & DAR Subcode Calipers ([MIN/REQ]) ]-------------------------------------------- | || [A.1.1] CALIPER ||
// || | - - [ Group A.1.1.a: `size_of`/`align_of`, `60+40==100`, `0x0010` & `DIAG_FMT_ASSESS_0501..0504` ] - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(core::mem::size_of::<FmtAssessStatus>() == 1);                                                 // | || [A.1] SZ_ST     ||
const _: () = assert!(core::mem::size_of::<FmtAssessFlightCard>() == 12);                                            // | || [A.1] SZ_FC     ||
const _: () = assert!(core::mem::align_of::<FmtAssessFlightCard>() == 4);                                            // | || [A.1] AL_FC     ||
const _: () = assert!(core::mem::size_of::<FmtAssessProofSheet>() == 16);                                            // | || [A.1] SZ_PS     ||
const _: () = assert!(core::mem::align_of::<FmtAssessProofSheet>() == 4);                                            // | || [A.1] AL_PS     ||
const _: () = assert!(FMT_ASSESS_REV == 5 && FMT_ASSESS_BIT == 0x0010);                                              // | || [A.1] PIN_REV   ||
const _: () = assert!(GEOMETRY_WEIGHT_PCT == 60 && STRUCTURE_WEIGHT_PCT == 40);                                      // | || [A.1] PIN_WGT   ||
const _: () = assert!(GEOMETRY_WEIGHT_PCT + STRUCTURE_WEIGHT_PCT == 100);                                            // | || [A.1] PIN_SUM   ||
const _: () = assert!(                                                                                               // | || [A.1] PIN_D0    ||
    DIAG_FMT_ASSESS_LANDMARK_MISSING.subcode == 501                                                                  // | || [A.1] PIN_D1A   ||
        && DIAG_FMT_ASSESS_DRIFTED_POSTURE.subcode == 502                                                            // | || [A.1] PIN_D1B   ||
        && DIAG_FMT_ASSESS_FRAGMENT_NOTICE.subcode == 503                                                            // | || [A.1] PIN_D2A   ||
        && DIAG_FMT_ASSESS_SELF_AUDIT_HALT.subcode == 504                                                            // | || [A.1] PIN_D2B   ||
);                                                                                                                   // | || [A.1] PIN_DE    ||
/**
 * Compile-time `const` proof certifying `fmt::assess` ABI, `60 + 40 == 100` & bit `0x0010`.
 *
 * # Arguments
 * None (evaluates compile-time POD, weight sum, and leaf-bit constants).
 *
 * # Returns
 * `true` when all static calipers hold, else `false`.
 *
 * # Panics & Invariants
 * Pure `const fn` with zero side effects; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-FMT-0504 | Tryte5 243/0xF3 Halt]`: Failure withholds `FMT_ASSESS_BIT` (`0x0010`).
 */                                                                                                                  // | || [A.1] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.1] MU_SP     ||
pub const fn fmt_assess_static_proof() -> bool {                                                                     // | || [A.1] FN_SP     ||
    core::mem::size_of::<FmtAssessFlightCard>() == 12                                                                // | || [A.1] SP_FC     ||
        && core::mem::size_of::<FmtAssessProofSheet>() == 16                                                         // | || [A.1] SP_PS     ||
        && FMT_ASSESS_REV == 5 && FMT_ASSESS_BIT == 0x0010                                                           // | || [A.1] SP_REV    ||
        && GEOMETRY_WEIGHT_PCT == 60 && STRUCTURE_WEIGHT_PCT == 40                                                 // ==| || [A.1] SP_WGT    ||
}                                                                                                                    // | || [A.1] FN_SPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Pure Block-Mask & Alignment Conformance Self-Audit | Z=0 VALIDATE ]-------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies legacy counting (incl. bare Shell `#!`), posture classification & `60/40` weighting.       | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees read-only scoring distinguishes OnTemplate, Fragment, Drifted, Classic & Raw accurately. | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Zero-I/O pure checks returning `Result<(), &'static str>` inside `A.2.1`.                           | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: `assess_self_audit` Pure Scoring Probe ([MIN/REQ]) ]----------------------------------------------- | || [A.2.1] SELF    ||
// || | - - [ Group A.2.1.a: `assess_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * Executes zero-I/O self-audit over hybrid block masks, bare `#!` exemption, and alignment scoring.
 *
 * # Arguments
 * None (evaluates pure scoring functions against fixed in-memory fixtures).
 *
 * # Returns
 * `Ok(())` when posture classification, Shell `#!` exemption, and `60/40` math hold cleanly.
 *
 * # Errors
 * Returns `Err("E-FMT-0504")` on caliper/profile failure or `Err("E-FMT-0502")` on posture or
 * legacy line-count drift.
 *
 * # Panics & Invariants
 * Pure zero-I/O check; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-FMT-0502]`, `[E-FMT-0504]`.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn assess_self_audit() -> Result<(), &'static str> {                                                             // | || [A.2] FN_SA     ||
    if !fmt_assess_static_proof() { return Err("E-FMT-0504"); }                                                      // | || [A.2] SA_SP     ||
    let Ok(set) = super::profiles::FmtTemplateSet::load_embedded() else {                                            // | || [A.2] SA_LD0    ||
        return Err("E-FMT-0504");                                                                                    // | || [A.2] SA_LD1    ||
    };                                                                                                               // | || [A.2] SA_LDE    ||
    let sh_lines = ["#!/usr/bin/env bash", "", "echo ok"];                                                           // | || [A.2] SA_SH     ||
    if count_legacy_framed_lines(&sh_lines, TemplateFamily::Shell) != 1                                              // | || [A.2] SA_C0     ||
        || count_legacy_framed_lines(&sh_lines, TemplateFamily::ShellRunner) != 1                                    // | || [A.2] SA_C1     ||
        || count_legacy_framed_lines(&sh_lines, TemplateFamily::Rust) != 2                                           // | || [A.2] SA_C2     ||
    {                                                                                                                // | || [A.2] SA_C3     ||
        return Err("E-FMT-0502");                                                                                    // | || [A.2] SA_C4     ||
    }                                                                                                                // | || [A.2] SA_CE     ||
    let raw = assess_template_alignment(                                                                             // | || [A.2] SA_R0     ||
        &["fn main() {}"], true, false, &[], &set.rust, (0, 1), 0, ColumnZoneMetrics::default(),                     // | || [A.2] SA_R1     ||
    );                                                                                                               // | || [A.2] SA_R2     ||
    if raw.posture != TemplatePosture::UntemplatedRaw || raw.geometry_pct != 0 {                                     // | || [A.2] SA_R3     ||
        return Err("E-FMT-0502");                                                                                    // | || [A.2] SA_R4     ||
    }                                                                                                                // | || [A.2] SA_RE     ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Signal Triad & DAR Fault Routing Table | Z=0 ASSERT ]-----------------------------------------+ || [A.3] ASSERT    ||
// || | DOC: WHAT - Maps `FmtAssessStatus` onto `DIAG_FMT_ASSESS_0501..0504` and Quad-State Signal Triad semantics.     | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Localizes missing-landmark, drifted-posture, or weight faults in O(1).                              | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Signal Triad line, DAR_MAP coordinates & `const fn fmt_assess_dar_subcode` inside `A.3.1`.          | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Signal Triad Gate & DAR Subcode Mapper ([STD]) ]--------------------------------------------------- | || [A.3.1] DAR_TBL ||
// || | - - [ Group A.3.1.a: `fmt_assess_dar_subcode` & Signal Triad Semantics ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
// || | Signal Triad: +1:CLEAR | Catch(0:CATCH) | Throw(-1:THROW) | Tripwire(NULL:TRIPWIRE)                             | || [A.3] SIG_QUAD  ||
// || | DAR_MAP: A.1=O.3_weights@R20 | A.2=assess_self_audit@R10 | A.3=dar_subcode@R15 | A.4=assess_tests@R5            | || [A.3] DAR_MAP   ||
/**
 * Maps a [`FmtAssessStatus`] verdict onto its canonical DAR escalation subcode.
 *
 * # Arguments
 * - `st`: Observed [`FmtAssessStatus`] from [`fmt_assess_eval_status`].
 *
 * # Returns
 * `0` (`Proceed`), `501` (`Await`), `502` (`Rollback`), or `504` (`Halt`).
 *
 * # Panics & Invariants
 * Pure total `const fn` over all 4 enum variants; never panics.
 *
 * # Diagnostic & DAR Codes
 * Maps directly onto `DIAG_FMT_ASSESS_0501`, `0502`, and `0504`.
 */                                                                                                                  // | || [A.3] DOC_DC    ||
#[must_use]                                                                                                          // | || [A.3] MU_DC     ||
pub const fn fmt_assess_dar_subcode(st: FmtAssessStatus) -> u16 {                                                    // | || [A.3] FN_DC     ||
    match st {                                                                                                       // | || [A.3] DC_M0     ||
        FmtAssessStatus::Proceed => 0,                                                                               // | || [A.3] DC_P      ||
        FmtAssessStatus::Await => DIAG_FMT_ASSESS_LANDMARK_MISSING.subcode,                                          // | || [A.3] DC_A      ||
        FmtAssessStatus::Rollback => DIAG_FMT_ASSESS_DRIFTED_POSTURE.subcode,                                        // | || [A.3] DC_R      ||
        FmtAssessStatus::Halt => DIAG_FMT_ASSESS_SELF_AUDIT_HALT.subcode,                                            // | || [A.3] DC_H      ||
    }                                                                                                              // ==| || [A.3] DC_ME     ||
}                                                                                                                    // | || [A.3] FN_DCE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Inline Four-Section Ontological Unit Tests | Z=0 TESTS ]--------------------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Runs Sec 1 posture/mask, Sec 2 degraded weights, Sec 3 Shell `#!` & Sec 4 1x Proof Sheet.           | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Certifies hybrid block segmentation and Bedrock-vs-Extension scoring independently of disk I/O.     | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Four documented `#[test]` hooks (`Sec 1..Sec 4`) compiled strictly under `#[cfg(test)]`.            | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: `#[cfg(test)] mod tests` Four-Section Suite ([STD]) ]---------------------------------------------- | || [A.4.1] TESTS   ||
// || | - - [ Group A.4.1.a: Sec 1 Pass, Sec 2 Faults, Sec 3 Masks & Sec 4 Leaf Emergence ] - - - - - - - - - - - - -   | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TST   ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] ALLOW     ||
mod tests {                                                                                                          // | || [A.4] MOD_TST   ||
    use super::*;                                                                                                    // | || [A.4] USE_SUP   ||
    /**
     * Section 1 (Always Pass): Verifies UntemplatedClassic vs UntemplatedRaw and Drifted posture.
     *
     * # Invariants
     * Classic 5-block header yields `UntemplatedClassic`; non-empty diagnostics yield `Drifted`.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] ATTR_T1   ||
    fn test_fmt_assess_sec1_always_pass_postures() {                                                                 // | || [A.4] FN_T1     ||
        let set = super::super::profiles::FmtTemplateSet::load_embedded().expect("embedded");                        // | || [A.4] T1_1      ||
        let cls = assess_template_alignment(                                                                         // | || [A.4] T1_2      ||
            &["// BLOCK 1: METADATA"], true, false, &[], &set.rust,                                                  // | || [A.4] T1_3A     ||
            (0, 1), 0, ColumnZoneMetrics::default(),                                                                 // | || [A.4] T1_3      ||
        );                                                                                                           // | || [A.4] T1_4      ||
        assert_eq!(cls.posture, TemplatePosture::UntemplatedClassic);                                                // | || [A.4] T1_5      ||
        let d = [FmtDiagnostic {                                                                                     // | || [A.4] T1_6A     ||
            line: 1, tier: super::super::types::FmtTier::Tier2ReportOnly, message: "x".into(),                       // | || [A.4] T1_6B     ||
        }];                                                                                                          // | || [A.4] T1_6      ||
        let dr = assess_template_alignment(                                                                          // | || [A.4] T1_7      ||
            &["// || x ||"], false, false, &d, &set.rust, (0, 1), 1, ColumnZoneMetrics::default(),                   // | || [A.4] T1_8      ||
        );                                                                                                           // | || [A.4] T1_9      ||
        assert_eq!(dr.posture, TemplatePosture::DriftedTemplate);                                                    // | || [A.4] T1_A      ||
    }                                                                                                                // | || [A.4] FN_T1E    ||
    /**
     * Section 2 (Never Fail): Verifies broken weight balances map onto Halt/Rollback/Await.
     *
     * # Invariants
     * `0 + 0 -> Halt (504)`; `50 + 60 -> Rollback (502)`; `50 + 50 -> Await (501)`.
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] ATTR_T2   ||
    fn test_fmt_assess_sec2_never_fail_weight_bounds() {                                                             // | || [A.4] FN_T2     ||
        assert_eq!(fmt_assess_eval_status(0, 0), FmtAssessStatus::Halt);                                             // | || [A.4] T2_1      ||
        assert_eq!(fmt_assess_eval_status(50, 60), FmtAssessStatus::Rollback);                                       // | || [A.4] T2_2      ||
        assert_eq!(fmt_assess_eval_status(50, 50), FmtAssessStatus::Await);                                          // | || [A.4] T2_3      ||
        assert_eq!(fmt_assess_dar_subcode(FmtAssessStatus::Halt), 504);                                              // | || [A.4] T2_4      ||
        assert_eq!(fmt_assess_dar_subcode(FmtAssessStatus::Rollback), 502);                                          // | || [A.4] T2_5      ||
    }                                                                                                                // | || [A.4] FN_T2E    ||
    /**
     * Section 3 (Invariants): Verifies hybrid Option A block masking & bare Shell `#!` counting.
     *
     * # Invariants
     * Unframed buffers yield `framed_blocks == 1`; Shell `#!` is excluded from legacy count.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] ATTR_T3   ||
    fn test_fmt_assess_sec3_invariants_masks_and_shebang() {                                                         // | || [A.4] FN_T3     ||
        let set = super::super::profiles::FmtTemplateSet::load_embedded().expect("embedded");                        // | || [A.4] T3_1      ||
        let (mask, blks) = compute_option_a_block_mask(&["let a = 1;"], 8, &set.rust);                               // | || [A.4] T3_2      ||
        assert_eq!(mask, vec![true]);                                                                                // | || [A.4] T3_3      ||
        assert_eq!(blks, 1);                                                                                         // | || [A.4] T3_4      ||
        let sh = ["#!/usr/bin/env bash", "echo hi"];                                                                 // | || [A.4] T3_5A     ||
        assert_eq!(count_legacy_framed_lines(&sh, TemplateFamily::Shell), 1);                                        // | || [A.4] T3_5      ||
    }                                                                                                                // | || [A.4] FN_T3E    ||
    /**
     * Section 4 (Emergence): Verifies 1x Proof Sheet, Flight Card, and `0x0010` baton commit.
     *
     * # Invariants
     * `assess_self_audit().is_ok()`, `is_fmt_assess_ready()`, and commit returns `0x0010`.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] ATTR_T4   ||
    fn test_fmt_assess_sec4_emergence_proof_and_commit() {                                                           // | || [A.4] FN_T4     ||
        assert!(assess_self_audit().is_ok());                                                                        // | || [A.4] T4_1      ||
        assert!(is_fmt_assess_ready());                                                                              // | || [A.4] T4_2      ||
        assert_eq!(fmt_assess_status(), "READY");                                                                    // | || [A.4] T4_3      ||
        let ps = fmt_assess_proof_sheet();                                                                           // | || [A.4] T4_4      ||
        assert_eq!(ps.earned_baton, FMT_ASSESS_BIT);                                                                 // | || [A.4] T4_5      ||
        let card = fmt_assess_flight_card();                                                                         // | || [A.4] T4_6      ||
        assert_eq!(commit_fmt_assess_baton(&card), Ok(FMT_ASSESS_BIT));                                              // | || [A.4] T4_7      ||
    }                                                                                                                // | || [A.4] FN_T4E    ||
}                                                                                                                    // | || [A.4] MOD_TSTE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 16-Byte Leaf Proof Sheet Synthesizer | Z=0 PROOF ]----------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `FmtAssessProofSheet` evaluating A.1..A.4 once (`1x`) and releasing `0x0010`.       | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Gives `fmt::mod` O(1) proof consumption without re-running `assess_self_audit` repeatedly.          | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates calipers, self-audit, status gate & seal flag into `FmtAssessProofSheet` inside `A.5.1`.  | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: `fmt_assess_proof_sheet` 1x Synthesizer ([STD]) ]-------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: 16B `FmtAssessProofSheet` & `0x0010` Baton Interlock ] - - - - - - - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates `fmt::assess` criteria (`1x`) into a 16-byte [`FmtAssessProofSheet`].
 *
 * # Arguments
 * None (evaluates static proof, `assess_self_audit`, weight gate, and `FMT_ASSESS_SEALED`).
 *
 * # Returns
 * Exact 16-byte `#[repr(C)]` [`FmtAssessProofSheet`] earning `FMT_ASSESS_BIT` (`0x0010`).
 *
 * # Panics & Invariants
 * Pure zero-I/O single-pass proof synthesizer; never panics.
 *
 * # Diagnostic & DAR Codes
 * Encodes `0` on clean pass or `DIAG_FMT_ASSESS_*` (`501..=504`) on fault.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn fmt_assess_proof_sheet() -> FmtAssessProofSheet {                                                             // | || [A.5] FN_PS     ||
    let s1: i8 = if fmt_assess_static_proof() { 1 } else { -2 };                                                     // | || [A.5] PS_S1     ||
    let s2: i8 = if assess_self_audit().is_ok() { 1 } else { -2 };                                                   // | || [A.5] PS_S2     ||
    let st = fmt_assess_eval_status(GEOMETRY_WEIGHT_PCT, STRUCTURE_WEIGHT_PCT);                                      // | || [A.5] PS_ST     ||
    let s3: i8 = if s1 > 0 && s2 > 0 { st as i8 } else { -2 };                                                       // | || [A.5] PS_S3     ||
    let s4: i8 = if s1 == 1 && FMT_ASSESS_SEALED == 1 { s3 } else { -2 };                                            // | || [A.5] PS_S4     ||
    let t4 = s1.min(s2).min(s3).min(s4);                                                                             // | || [A.5] PS_T4     ||
    let validity: i8 = if s1 == 1 && s2 == 1 { 1 } else { -2 };                                                      // | || [A.5] PS_VAL    ||
    let soundness: i8 = if t4 >= 1 { 1 } else if t4 == 0 { 0 } else { -1 };                                          // | || [A.5] PS_SND    ||
    let mut mask: u16 = 0;                                                                                           // | || [A.5] PS_M0     ||
    if s1 >= 0 { mask |= 0x0001; }                                                                                   // | || [A.5] PS_M1     ||
    if s2 >= 0 { mask |= 0x0002; }                                                                                   // | || [A.5] PS_M2     ||
    if s3 >= 0 { mask |= 0x0004; }                                                                                   // | || [A.5] PS_M3     ||
    if s4 >= 0 { mask |= 0x0008; }                                                                                   // | || [A.5] PS_M4     ||
    let esc: u16 = if t4 >= 1 { 0 } else { fmt_assess_dar_subcode(st).max(504) };                                    // | || [A.5] PS_ESC    ||
    let earned: u32 = if validity > 0 && t4 >= 1 { FMT_ASSESS_BIT } else { 0 };                                      // | || [A.5] PS_ERN    ||
    FmtAssessProofSheet {                                                                                            // | || [A.5] PS_R0     ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_R1     ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_R2     ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_R3     ||
    }                                                                                                              // ==| || [A.5] PS_RET    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Confirms alignment scores and postures report file health accurately without editing.  : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Tests `60/40` weights, hybrid block masks & Shell `#!` counting cleanly.         : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-I/O `rust_audit.leaf` certifying `0x0010` via 16B Proof Sheet.     : || [A.6] ENGINE    ||
// ||   : @audit_contract class=rust_audit.module | domain=toolchain | verify=true | validate=true | zero_unsafe=true   : || [A.6] CONTR_1   ||
// ||   : @audit_contract+ four_sections=true | proof_sheet=true | dar_table=true | no_leak=true | audience=tri         : || [A.6] CONTR_2   ||
// ||   : @audit_contract+ schema_tier=standard | subsections=5 | groups=5                                              : || [A.6] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=rust_closing.leaf | PLAY->PROJECT->RECORD->COMMIT->WITNESS) | Z=0 T4 PORT ]-------+ || [REQ] C.0 INDEX ||
// || | - [C.1] [PLAY]    Readiness & Card : `fmt_assess_flight_card`, `is_fmt_assess_ready` & `fmt_assess_status`.     | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] Leaf Projectors  : `project_fmt_assess_{rail,diag_tag,tryte5}` + 4 safe-stop T4 exits.        | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  Leaf Baton Seal  : `FMT_ASSESS_MODULE_ID` & compile-time `FMT_ASSESS_SEALED = 1` (`0x0010`).  | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  Commit Gate      : `can_commit_fmt_assess` & `commit_fmt_assess_baton` (`0x0010`).            | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] 4 States & 3rd   : Tri-Audience WHY, 4 witness lines, `@closing_contract` & 3rd key.          | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Live 1x Flight Card & Readiness Probes | Z=0 PLAY ]--------------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 12B `FmtAssessFlightCard` via 1x `fmt_assess_proof_sheet` & exposes readiness/status.   | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero double-eval: supplies `fmt::mod::fmt_hub_active_mask()` with O(1) readiness (`0x0010`).        | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Stack-only constructors returning 12B POD, boolean readiness, and `"READY"` / `"UNAVAILABLE"`.      | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: `fmt_assess_flight_card`, `is_fmt_assess_ready` & `fmt_assess_status` ([MIN/REQ]) ]---------------- | || [C.1.1] PLAY    ||
// || | - - [ Group C.1.1.a: 1x Assess Flight Card & Readiness Probes ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Synthesizes the 12B [`FmtAssessFlightCard`] from [`fmt_assess_proof_sheet`] in one pass.
 *
 * # Arguments
 * None (evaluates `fmt_assess_proof_sheet()` once cleanly).
 *
 * # Returns
 * Exact 12B `#[repr(C)]` [`FmtAssessFlightCard`] with weights `60`/`40`, CPI/SI rails & `0x10`.
 *
 * # Panics & Invariants
 * Single-pass zero-I/O synthesis; never panics.
 *
 * # Diagnostic & DAR Codes
 * Clean pass maps `CLEAR:PROCEED`; degradation maps `W/E/I-FMT-0501..0504`.
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn fmt_assess_flight_card() -> FmtAssessFlightCard {                                                             // | || [C.1] FN_FC     ||
    let ps = fmt_assess_proof_sheet();                                                                               // | || [C.1] FC_PS     ||
    FmtAssessFlightCard {                                                                                            // | || [C.1] FC_0      ||
        geometry_weight: GEOMETRY_WEIGHT_PCT as u32,                                                                 // | || [C.1] FC_1      ||
        structure_weight: STRUCTURE_WEIGHT_PCT as u32,                                                               // | || [C.1] FC_2      ||
        macro_cpi: if ps.validity > 0 { 1 } else { -2 },                                                             // | || [C.1] FC_3      ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_4      ||
        leaf_bit: FMT_ASSESS_BIT as u8,                                                                              // | || [C.1] FC_5      ||
        reserved: 0,                                                                                                 // | || [C.1] FC_6      ||
    }                                                                                                              // ==| || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `fmt::assess` earns leaf baton `FMT_ASSESS_BIT` (`0x0010`).
 *
 * # Returns
 * `true` when `fmt_assess_proof_sheet().earned_baton == FMT_ASSESS_BIT`, else `false`.
 */                                                                                                                  // | || [C.1] DOC_RD    ||
#[must_use]                                                                                                          // | || [C.1] MU_RD     ||
pub fn is_fmt_assess_ready() -> bool {                                                                               // | || [C.1] FN_RD     ||
    fmt_assess_proof_sheet().earned_baton == FMT_ASSESS_BIT                                                        // ==| || [C.1] RD_RET    ||
}                                                                                                                    // | || [C.1] FN_RDE    ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for Wing 7A formatter orchestrator telemetry.
 *
 * # Returns
 * Static status label reflecting [`is_fmt_assess_ready`].
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn fmt_assess_status() -> &'static str {                                                                         // | || [C.1] FN_STS    ||
    if is_fmt_assess_ready() { "READY" } else { "UNAVAILABLE" }                                                    // ==| || [C.1] STS_RET   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop Exits & Double-Rail / Tryte5 Projectors | Z=0 PROJECT ]----------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `FmtAssessFlightCard` onto Double-Rail label, DAR tag & Tryte5 byte + 4 safe-stop exits.   | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Surfaces O(1) scoring weight & posture health without re-running Block 4 probes.                    | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` projectors cleanly grouped inside `C.2.1`.                                          | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: `project_fmt_assess_{rail,diag_tag,tryte5}` Projectors ([STD]) ]----------------------------------- | || [C.2.1] PROJ    ||
// || | - - [ Group C.2.1.a: Double-Rail, DAR Tag & Tryte5 Projectors ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.2.1.a   ||
/**
 * Projects [`FmtAssessFlightCard`] onto its Double-Rail `Macro:Micro` diagnostic label.
 *
 * # Arguments
 * - `card`: Borrowed 12-byte [`FmtAssessFlightCard`].
 *
 * # Returns
 * Static Double-Rail label (`"CLEAR:PROCEED"`, `"CLEAR:AWAIT"`, `"THROW:ROLLBACK"`, `"TRIP:HALT"`).
 */                                                                                                                  // | || [C.2] DOC_RL    ||
#[must_use]                                                                                                          // | || [C.2] MU_RL     ||
pub const fn project_fmt_assess_rail(card: &FmtAssessFlightCard) -> &'static str {                                   // | || [C.2] FN_RL     ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { "TRIP:HALT" }                                                    // | || [C.2] RL_H      ||
    else if card.micro_si == -1 { "THROW:ROLLBACK" }                                                                 // | || [C.2] RL_R      ||
    else if card.micro_si == 0 { "CLEAR:AWAIT" }                                                                     // | || [C.2] RL_A      ||
    else { "CLEAR:PROCEED" }                                                                                       // ==| || [C.2] RL_P      ||
}                                                                                                                    // | || [C.2] FN_RLE    ||
/**
 * Projects [`FmtAssessFlightCard`] onto its canonical DAR diagnostic tag string.
 *
 * # Arguments
 * - `card`: Borrowed 12-byte [`FmtAssessFlightCard`].
 *
 * # Returns
 * `"OK"`, `"W-FMT-0501"`, `"E-FMT-0502"`, or `"E-FMT-0504"`.
 */                                                                                                                  // | || [C.2] DOC_DT    ||
#[must_use]                                                                                                          // | || [C.2] MU_DT     ||
pub const fn project_fmt_assess_diag_tag(card: &FmtAssessFlightCard) -> &'static str {                               // | || [C.2] FN_DT     ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { "E-FMT-0504" }                                                   // | || [C.2] DT_H      ||
    else if card.micro_si == -1 { "E-FMT-0502" }                                                                     // | || [C.2] DT_R      ||
    else if card.micro_si == 0 { "W-FMT-0501" }                                                                      // | || [C.2] DT_A      ||
    else { "OK" }                                                                                                  // ==| || [C.2] DT_P      ||
}                                                                                                                    // | || [C.2] FN_DTE    ||
/**
 * Projects [`FmtAssessFlightCard`] onto its Track 0 Tryte5 sentinel trunk byte (`243..=255`).
 *
 * # Arguments
 * - `card`: Borrowed 12-byte [`FmtAssessFlightCard`].
 *
 * # Returns
 * Tryte5 sentinel byte (`246` Proceed, `245` Await, `249` TrapBounds, or `243` Halt).
 */                                                                                                                  // | || [C.2] DOC_T5    ||
#[must_use]                                                                                                          // | || [C.2] MU_T5     ||
pub const fn project_fmt_assess_tryte5(card: &FmtAssessFlightCard) -> u8 {                                           // | || [C.2] FN_T5     ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { Tryte5Trunk::Halt as u8 }                                        // | || [C.2] T5_H      ||
    else if card.micro_si == -1 { Tryte5Trunk::TrapBounds as u8 }                                                    // | || [C.2] T5_R      ||
    else if card.micro_si == 0 { Tryte5Trunk::Await as u8 }                                                          // | || [C.2] T5_A      ||
    else { Tryte5Trunk::Proceed as u8 }                                                                            // ==| || [C.2] T5_P      ||
}                                                                                                                    // | || [C.2] FN_T5E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Authoritative Leaf Identity & Compile-Time Seal Baton | Z=0 RECORD ]--------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `FMT_ASSESS_MODULE_ID` & `FMT_ASSESS_SEALED = 1` certifying `0x0010` at compile time.     | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Supplies `fmt::mod` with O(1) compile-time leaf seal verification without runtime re-climbs.        | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Static `&str` identity and `u8 = 1` baton seal inside `C.3.1`.                                      | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: `FMT_ASSESS_MODULE_ID` & `FMT_ASSESS_SEALED` ([MIN/REQ]) ]----------------------------------------- | || [C.3.1] SEAL    ||
// || | - - [ Group C.3.1.a: Canonical Leaf Identity & Compile-Time Baton ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/** Canonical module identity string for Wing 7A `omnicheck::fmt::assess`. */                                        // | || [C.3] DOC_ID    ||
pub const FMT_ASSESS_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.fmt.assess";                           // ==| || [C.3] MOD_ID    ||
/** Compile-time seal baton (`1`) certifying `fmt::assess` (`0x0010`) for `fmt::mod`. */                             // | || [C.3] DOC_SL    ||
pub const FMT_ASSESS_SEALED: u8 = 1;                                                                               // ==| || [C.3] SEALED    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Commit Law Interlock & `0x0010` Baton Release | Z=0 COMMIT ]----------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Implements `can_commit_fmt_assess` and `commit_fmt_assess_baton` gating `FMT_ASSESS_BIT` (`0x0010`).| || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Enforces Commit Law: releases `0x0010` strictly on `+1:PROCEED` (`60 + 40 == 100`).                 | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` commit predicate & `Result<u32, &'static str>` baton release inside `C.4.1`.        | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: `can_commit_fmt_assess` & `commit_fmt_assess_baton` ([MIN/REQ]) ]---------------------------------- | || [C.4.1] COMMIT  ||
// || | - - [ Group C.4.1.a: Commit Law Predicate & Leaf Baton Release (`0x0010`) ] - - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
/**
 * Returns `true` when `card` satisfies Commit Law for `fmt::assess` (`0x0010`).
 *
 * # Arguments
 * - `card`: Borrowed 12-byte [`FmtAssessFlightCard`].
 *
 * # Returns
 * `true` strictly when rails pass, weights match `60`/`40`, and seal == 1.
 */                                                                                                                  // | || [C.4] DOC_CC    ||
#[must_use]                                                                                                          // | || [C.4] MU_CC     ||
pub const fn can_commit_fmt_assess(card: &FmtAssessFlightCard) -> bool {                                             // | || [C.4] FN_CC     ||
    FMT_ASSESS_SEALED == 1 && card.macro_cpi > 0 && card.micro_si >= 1                                               // | || [C.4] CC_1      ||
        && card.geometry_weight == GEOMETRY_WEIGHT_PCT as u32                                                        // | || [C.4] CC_2      ||
        && card.structure_weight == STRUCTURE_WEIGHT_PCT as u32                                                      // | || [C.4] CC_3      ||
        && card.leaf_bit == FMT_ASSESS_BIT as u8 && card.reserved == 0                                             // ==| || [C.4] CC_RET    ||
}                                                                                                                    // | || [C.4] FN_CCE    ||
/**
 * Releases leaf baton `FMT_ASSESS_BIT` (`0x0010`) when `card` clears [`can_commit_fmt_assess`].
 *
 * # Arguments
 * - `card`: Borrowed 12-byte [`FmtAssessFlightCard`].
 *
 * # Returns
 * `Ok(FMT_ASSESS_BIT)` on `+1:PROCEED`.
 *
 * # Errors
 * Returns `Err(project_fmt_assess_diag_tag(card))` on any degraded or halted rail state.
 */                                                                                                                  // | || [C.4] DOC_CB    ||
pub const fn commit_fmt_assess_baton(card: &FmtAssessFlightCard) -> Result<u32, &'static str> {                      // | || [C.4] FN_CB     ||
    if can_commit_fmt_assess(card) {                                                                                 // | || [C.4] CB_OK0    ||
        Ok(FMT_ASSESS_BIT)                                                                                         // ==| || [C.4] CB_OK     ||
    } else {                                                                                                         // | || [C.4] CB_EL     ||
        Err(project_fmt_assess_diag_tag(card))                                                                       // | || [C.4] CB_ERR    ||
    }                                                                                                                // | || [C.4] CB_RET    ||
}                                                                                                                    // | || [C.4] FN_CBE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness States, Contract & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Closes read-only alignment scoring cleanly with verified `60/40` percentages.          : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Exposes O(1) `is_fmt_assess_ready()`, flight card & `0x0010` baton commit.       : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Sealed Wing-7A `rust_closing.leaf` (`0x0010`) handing baton upward.     : || [C.5] ENGINE    ||
// ||   : - witness_proceed  (+1:PROCEED)  : Hybrid masks & `60/40` scoring verified; releasing leaf baton `0x0010`.    : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Missing-landmark or fragment notice held cleanly (`W/I-FMT-0501/0503`).    : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Drifted template posture or weight skew caught (`E-FMT-0502`).             : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken POD caliper or failed self-audit halts leaf (`E-FMT-0504`).         : || [C.5] WIT_NULL  ||
// ||   : @closing_contract class=rust_closing.module | role=library_module | t4_positions=4 | zero_unsafe=true         : || [C.5] CONTR_1   ||
// ||   : @closing_contract+ proof_bound=true | third_key=true | no_leak=true | audience=tri | schema_tier=standard     : || [C.5] CONTR_2   ||
// ||   : @closing_contract+ subsections=4 | groups=4                                                                   : || [C.5] CONTR_3   ||
// ||   : @scripture_third_key 1 Samuel 15:24 (open:WEB) [C31.52[-0++0]]                                                : || [C.5] 3RD_KEY   ||
// ||   :   "Saul said to Samuel, I have sinned; for I have transgressed the commandment of Yahweh, and your words,     : || [C.5] 3RD_TXT   ||
// ||   :    because I feared the people, and obeyed their voice."                                                      : || [C.5] 3RD_TXT+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
