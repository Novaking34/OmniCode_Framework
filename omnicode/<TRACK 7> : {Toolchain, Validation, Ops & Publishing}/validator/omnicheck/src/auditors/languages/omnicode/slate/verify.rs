// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Wing 7C .slate Auditor Verify Leaf      | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/auditors/languages/omnicode/slate/verify.rs                              | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.auditors.languages.omnicode.slate.verify                     | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck.auditors.languages.omnicode.slate                                     | || [M.2] GROUP     ||
// || | @layer         Track 7 Wing 7C (`0x0020`) - Native `.slate` Policy Verifier, Pair Gate & DAR Emitter (`0x04`)   | || [M.2] LAYER     ||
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
// || | @system        OmniCode Clean-Room Track 7 Validator (`omnicheck` Wing 7C Native `.slate` Capsule)              | || [M.4] SYSTEM    ||
// || | @role          Enforce `.slate` Roster Brackets, Zero-Dep Cargo Parity, W^X & Emit Coded `DIAG_OMNI_SLATE_*`    | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Wing-7C `.slate` Verify Leaf)                     | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(N) whole-file and block-unit `.slate` audit + `slate_self_audit()` in-memory gate              | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0x04 (verify) | IDEAL=WholeFile + BlockUnit | MAX=Track 0..7 .slate Suite   | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: slate/mod.rs | below: slate/types.rs + slate/scan.rs + Rungs 1..6 (`0x007F`)             | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Enforces empty `[ [dependencies] ]`/`[ [dev-dependencies] ]`, Block 4/5 tables & W^X safety.  | || [M.6] INVAR 2   ||
// || |                3. Emits coded `DIAG_OMNI_SLATE_0601..0604` DAR tickets with zero warning drift on classic files.| || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Nehemiah 4:10                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "And Judah said, The strength of the bearers of burdens is decayed, and there is much rubbish; so that we   : || [Z:-1] KJV_TXT  ||
// ||   :    are not able to build the wall."                                                                           : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web Isaiah 9:10                                                                                    : || [Z:-1] WEB (+1) ||
// ||   :   "\"The bricks have fallen, but we will build with hewn stone. The sycamore fig trees have been cut down,    : || [Z:-1] WEB_TXT  ||
// ||   :    but we will put cedars in their place.\""                                                                  : || [Z:-1] WEB_TXT+ ||
// ||   :   Coordinates: [C50.219[++-0-]] (Nehemiah 4:10) | [C73.100[0-+-0]] (Isaiah 9:10) dual-witness coordinates     : || [Z:-1] ANCHOR   ||
// ||   : @principle     Verified `.slate` rosters keep dependency rubbish cleared so Track walls build cleanly         : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:3b01aa6918273470c58eb838:04a696cc0eaacfed276fa801d76479cbcf5c3eb8ec65b58a      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Verifies `.slate` rosters (`cargo.slate`, `config.slate`, templates) so double       : || [M.8] HUMAN     ||
// ||   :     brackets, `:=`/`=>` bindings, zero external dependencies, and sibling `.toml` references stay exact.      : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Implements `audit_slate_content_with_rules`, `audit_slate_file_with_rules`,    : || [M.8] INTERMED  ||
// ||   :     `audit_slate_block_unit_with_rules`, and `slate_self_audit()` backed by `DIAG_OMNI_SLATE_0601..0604`.     : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Wing-7C `.slate` verify leaf (`0x04`) completing the 3-leaf capsule   : || [M.8] ENGINE    ||
// ||   :     DAG (`0x01|0x02|0x04 == 0x07`) strictly downward over Rungs `1..6` (`0x007F`).                            : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, `.slate` verifier contract, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2. : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Native .slate Policy Verifier     | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | [O.1] Mod Doc | [O.2] Imports | [O.3] Pins | [O.4] Proof PODs | [O.5..6] Posture    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index (class=rust_opening.lib | O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]--------------+ || [MIN/REQ] O.0   ||
// || | - [O.1] Module Doc  : Inner `/*! ... */` documentation for Wing-7C `omnicode::slate::verify`.                   | || [O.0] ITEM_1    ||
// || | - [O.2] Imports     : Downward `slate::{types,scan}`, Rung-3 `core`, Rung-4 `rules` & Rung-6 `framework`.       | || [O.0] ITEM_2    ||
// || | - [O.3] Pins        : Rev 5, leaf `0x04`, and `SLATE_VERIFY_MODULE_ID`.                                         | || [O.0] ITEM_3    ||
// || | - [O.4] Proof PODs  : Fixed 12-byte `SlateVerifyFlightCard` & 16-byte `SlateVerifyProofSheet` PODs.             | || [O.0] ITEM_4    ||
// || | - [O.5..6] Posture  : Tri-Audience mental model and `@intake_posture` gate into Block 3.                        | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module-Level Rustdoc Header | Z=0 DOCS ]---------------------------------------------------------------+ || [O.1] MOD_DOC   ||
// || | DOC: WHAT - Documents Wing-7C `omnicode::slate::verify` policy verifier, manifest pairing & DAR emission.       | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Preserves 100% of `audit_slate_*` APIs while emitting coded `DIAG_OMNI_SLATE_*` (`0601..0604`).     | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Inner `/*! ... */` module rustdoc verified cleanly under `cargo doc -D warnings`.                   | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Inner Module Documentation ([MIN/REQ]) ]----------------------------------------------------------- | || [O.1.1] DOC     ||
// || | - - [ Group O.1.1.a: `omnicode::slate::verify` Module Rustdoc ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/*!
 * Policy verifier, 5-Block framework bridge, and companion manifest pair auditor for native
 * `.slate` working rosters (`auditors::languages::omnicode::slate::verify`).
 *
 * # Purpose
 * Enforces hygiene, double-bracket `[ [section] ]` headers, canonical spatial binding ops,
 * zero external dependencies, `cargo.slate` Block 4/5 metadata tables, W^X passivity, Rung-6
 * 5-Block framework checks, and sibling `.toml`/`Cargo.toml`/`CMakeLists.txt` pairing via
 * `audit_slate_*` and `slate_self_audit`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0601 | Tryte5 244/0xF4 Rollback]`: Double-bracket, bare `=`, missing op & trim hits.
 * - `[E-OMNI-0602 | Tryte5 251/0xFB TrapParityCrc]`: Missing sibling manifest or Cargo metadata.
 * - `[E-OMNI-0603 | Tryte5 243/0xF3 Halt]`: `#!` shebang, missing W^X marker, or forbidden dep.
 * - `[E-OMNI-0604 | Tryte5 243/0xF3 Halt]`: `.slate` self-audit or Proof Sheet tripwire.
 */                                                                                                                  // | || [O.1] MOD_DOCE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Approved Downward Crate Imports | Z=0 IMPORTS ]--------------------------------------------------------+ || [O.2] IMPORTS   ||
// || | DOC: WHAT - Imports `slate::{types,scan}`, Rung-3 `core`, Rung-4 `rules` & Rung-6 `framework` auditors.         | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict downward DAG (`0x01|0x02 -> 0x04`) over Rungs `1..6` (`0x007F`).                    | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports only (`zero_deps`, zero glob imports).                                       | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Approved Downward Verifier Imports ([MIN/REQ]) ]--------------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Downward `slate`, `framework`, `core` & `rules` Imports ] - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
use std::path::Path;                                                                                                 // | || [O.2] USE_PATH  ||
use super::scan::{SLATE_SCAN_SEALED, find_sibling_toml, scan_slate_content};                                         // | || [O.2] USE_SC    ||
use super::types::{                                                                                                  // | || [O.2] USE_TY0   ||
    DIAG_OMNI_SLATE_BRACKET_OR_ASSIGN, DIAG_OMNI_SLATE_PAIR_PARITY, DIAG_OMNI_SLATE_WX_OR_CLASS,                     // | || [O.2] USE_TY1   ||
    SLATE_TYPES_SEALED, SlateLeafStatus, sample_valid_cargo_slate,                                                   // | || [O.2] USE_TY2   ||
};                                                                                                                   // | || [O.2] USE_TYE   ||
use crate::auditors::audit::audit_audit_scoped;                                                                      // | || [O.2] USE_FA    ||
use crate::auditors::body::audit_body_scoped;                                                                        // | || [O.2] USE_FB    ||
use crate::auditors::closing::audit_closing_scoped;                                                                  // | || [O.2] USE_FC    ||
use crate::auditors::metadata::{MetadataFileKind, audit_metadata_scoped};                                            // | || [O.2] USE_FM    ||
use crate::auditors::opening::audit_opening_scoped;                                                                  // | || [O.2] USE_FO    ||
use crate::core::{                                                                                                   // | || [O.2] USE_CR0   ||
    CheckReport, ScopeMode, T4Verdict, audit_common_hygiene_scoped, detect_audit_scope,                              // | || [O.2] USE_CR1   ||
};                                                                                                                   // | || [O.2] USE_CRE   ||
use crate::rules::RuleSet;                                                                                           // | || [O.2] USE_RL    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Revision, Leaf Baton & Module Identity Pins | Z=0 CONSTANTS ]--------------------------------+ || [O.3] PINS      ||
// || | DOC: WHAT - Locks Rev 5, leaf baton `0x04`, and `SLATE_VERIFY_MODULE_ID`.                                       | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Anchors downward `types`/`scan` seals and `0x04` baton bit in Block 4 `A.1`.                        | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Static `pub const` pins checked at compile time prior to runtime audits.                            | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Revision, Baton & Module Identity Pins ([MIN/REQ]) ]----------------------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Immutable `slate::verify` Constants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * Interface revision pin locked by Wing-7C `slate::verify` (`Rev 5`).
 *
 * # Value & Invariants
 * Fixed to `5u32`; verified at compile time in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0604 | Tryte5 243/0xF3 Halt]`: Revision drift halts verifier commit.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const SLATE_VERIFY_INTERFACE_REV: u32 = 5;                                                                     // ==| || [PIN] REV=5     ||
/**
 * Intra-capsule leaf baton bit owned by `slate::verify` (`0x04`).
 *
 * # Value & Invariants
 * Disjoint bit `0x04` OR-ed with `types` (`0x01`) and `scan` (`0x02`) into `0x07`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0604 | Tryte5 243/0xF3 Halt]`: Unset bit blocks `slate/mod.rs` rollup.
 */                                                                                                                  // | || [O.3] DOC_BTN   ||
pub const SLATE_VERIFY_BATON_BIT: u32 = 0x04;                                                                      // ==| || [PIN] BIT=0x04  ||
/**
 * Canonical dot-separated module identifier for `slate::verify` matching Block 1 `@id`.
 *
 * # Value & Invariants
 * Fixed string `"omnicode.track7.validator.omnicheck.auditors.languages.omnicode.slate.verify"`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0604 | Tryte5 243/0xF3 Halt]`: Verified non-empty in Block 4 `A.1`.
 */                                                                                                                  // | || [O.3] DOC_MID   ||
pub const SLATE_VERIFY_MODULE_ID: &str =                                                                             // | || [O.3] MID_0     ||
    "omnicode.track7.validator.omnicheck.auditors.languages.omnicode.slate.verify";                                // ==| || [PIN] MOD_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: C-ABI Flight Card & Proof Sheet PODs | Z=0 ONTOLOGY ]--------------------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Declares exact 12-byte `SlateVerifyFlightCard` & 16-byte `SlateVerifyProofSheet` PODs.              | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Carries zero-heap O(1) verifier readiness upward to `slate/mod.rs`.                                 | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(C)]` zero-padding layouts locked statically in Block 4 `A.1`.                               | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: `SlateVerifyFlightCard` & `SlateVerifyProofSheet` ([STD]) ]---------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: 12B Flight Card & 16B Proof Sheet PODs ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Flight Card POD for `slate::verify`.
 *
 * # Fields
 * - `baton_bit`: Disjoint leaf baton (`SLATE_VERIFY_BATON_BIT == 0x04`).
 * - `interface_rev`: Locked Rev-5 ABI pin (`5`).
 * - `macro_cpi` / `micro_si`: Double-Rail CPI-SI posture (`+1/0/-1/-2`).
 * - `lower_mask` / `reserved`: Lower witness (`0x03` = types|scan) & zero alignment tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `12` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0604 | Tryte5 243/0xF3 Halt]`: Refuses `0x04` commit on ABI or audit drift.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct SlateVerifyFlightCard {                                                                                   // | || [O.4] FC_DEF    ||
    /**
     * Disjoint leaf baton bit (`SLATE_VERIFY_BATON_BIT == 0x04`).
     */                                                                                                              // | || [O.4] FC_F1     ||
    pub baton_bit: u32,                                                                                              // | || [POD] BATON     ||
    /**
     * Locked Rev-5 interface revision pin (`5`).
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
     * Downward `types|scan` witness mask (`0x03` when both sealed).
     */                                                                                                              // | || [O.4] FC_F5     ||
    pub lower_mask: u8,                                                                                              // | || [POD] LOWER     ||
    /**
     * Explicit zero alignment tail locking exact 12-byte C-ABI size (`0`).
     */                                                                                                              // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Proof Sheet POD synthesized in `slate::verify`.
 *
 * # Fields
 * - `earned_baton`: Earned baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
 * - `criteria_mask`: 4-bit section pass mask (`0x000F` full pass).
 * - `escalation_code`: Zero when clean, else `604` (`DIAG_OMNI_SLATE_SELF_AUDIT_HALT`).
 * - `sec1_verify..sec4_emerge`: Section 1..4 verdicts (`+1/0/-1/-2`).
 * - `validity` / `soundness` / `t4_verdict` / `reserved`: Formal proof summary and zero pad.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `16` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0604 | Tryte5 243/0xF3 Halt]`: Non-zero `escalation_code = 604`.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct SlateVerifyProofSheet {                                                                                   // | || [O.4] PS_DEF    ||
    /**
     * Earned baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
     */                                                                                                              // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /**
     * Four-bit pass mask across Section 1..Section 4 (`0x000F` full pass).
     */                                                                                                              // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /**
     * Zero when clean, else `604` (`DIAG_OMNI_SLATE_SELF_AUDIT_HALT`).
     */                                                                                                              // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /**
     * Section 1 compile-time caliper verdict (`+1` or `-2`).
     */                                                                                                              // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /**
     * Section 2 runtime self-audit verdict (`+1` or `-2`).
     */                                                                                                              // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /**
     * Section 3 triad gate verdict (`+1`, `0`, `-1`, or `-2`).
     */                                                                                                              // | || [O.4] PS_F6     ||
    pub sec3_triad: i8,                                                                                              // | || [POD] PS_S3     ||
    /**
     * Section 4 emergent leaf readiness verdict (`+1`, `0`, `-1`, or `-2`).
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
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Certifies `.slate` rosters stay double-bracketed, zero-dep, passive & paired cleanly.  : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Exposes `audit_slate_*` and `slate_self_audit()` backed by `0601..0604` codes.   : || [O.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-heap Wing-7C leaf (`0x04`) interlocking downward on `0x01|0x02`.   : || [O.5] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | .slate Policy Verifier & Pair Gate        | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Core Verifier | [B.2] Twin Pair Gate | [B.3] Status Gate | [B.4] Contract     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION ]---------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   Core Verifier   : `audit_slate_content{,_with_rules,_scoped}` + Rung-6 5-Block bridge.       | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Twin Pair Gate  : `audit_slate_with_pair{,_with_rules,_scoped}` checking sibling manifest.   | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Status Gate     : `eval_slate_verify_status` mapping ABI rev & audit onto `SlateLeafStatus`. | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Aud WHY     : Zero-`#[test]` Body boundary + `@body_contract` handoff to Block 4.        | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Core `.slate` Roster, Dep Firewall & Framework Verifier | Z=0 VERIFIER ]----------------------+ || [B.1] VERIFIER  ||
// || | DOC: WHAT - Audits `.slate` buffers with explicit `ScopeMode` and emits coded `DIAG_OMNI_SLATE_*` tickets.      | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Preserves 100% of legacy `.slate` roster semantics while emitting structured `0601..0603` codes.    | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Runs hygiene, `scan_slate_content`, cargo.slate locks, W^X check, Rung-6 hooks & `"slate"` trace.   | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: `audit_slate_content_scoped`, `_with_rules` & Default Entry ([MIN/REQ]) ]-------------------------- | || [B.1.1] AUDIT   ||
// || | - - [ Group B.1.1.a: `audit_slate_content*` Public Verifier API ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
/**
 * Audits a `.slate` roster buffer using rules loaded into `rules` and explicit [`ScopeMode`].
 *
 * # Arguments
 * - `path`: Logical or disk path of the `.slate` roster.
 * - `raw`: Raw file bytes to inspect.
 * - `rules`: Active [`RuleSet`] governing trim widths, binding operators, and zero-dep checks.
 * - `scope_mode`: [`ScopeMode`] selecting auto, whole-file, or block-unit framing.
 * - `report`: Mutable [`CheckReport`] collecting coded DAR issues and trace output.
 *
 * # Returns
 * `()` after recording all coded diagnostics and a single `[TRACE] [slate]` trace entry.
 *
 * # Panics & Invariants
 * Never panics; always increments `report.items_checked` by `1`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0601 | Tryte5 244/0xF4 Rollback]`: Trim, double-bracket, bare `=`, or missing op.
 * - `[E-OMNI-0602 | Tryte5 251/0xFB TrapParityCrc]`: Missing `cargo.slate` Block 4/5 tables.
 * - `[E-OMNI-0603 | Tryte5 243/0xF3 Halt]`: `#!` shebang, missing W^X, or forbidden dependency.
 */                                                                                                                  // | || [B.1] DOC_ASC   ||
pub fn audit_slate_content_scoped(                                                                                   // | || [B.1] FN_ASC    ||
    path: &Path, raw: &[u8], rules: &RuleSet, scope_mode: ScopeMode, report: &mut CheckReport,                       // | || [B.1] ASC_ARG   ||
) {                                                                                                                  // | || [B.1] ASC_SIG   ||
    report.items_checked += 1;                                                                                       // | || [B.1] ASC_CNT   ||
    let raw_str = std::str::from_utf8(raw).unwrap_or("");                                                            // | || [B.1] ASC_RS    ||
    let pre_scope = detect_audit_scope(path, raw_str, scope_mode);                                                   // | || [B.1] ASC_PS    ||
    let Some(text) = audit_common_hygiene_scoped(path, raw, true, rules, pre_scope, report) else {                   // | || [B.1] ASC_HY0   ||
        return;                                                                                                      // | || [B.1] ASC_HYR   ||
    };                                                                                                               // | || [B.1] ASC_HYE   ||
    let scope = detect_audit_scope(path, &text, scope_mode);                                                         // | || [B.1] ASC_SCP   ||
    let lines: Vec<&str> = text.lines().collect();                                                                   // | || [B.1] ASC_LNS   ||
    let out = scan_slate_content(&lines, rules);                                                                     // | || [B.1] ASC_SC    ||
    if rules.forbid_shebang && out.has_shebang {                                                                     // | || [B.1] ASC_SB0   ||
        report.push_coded_error(                                                                                     // | || [B.1] ASC_SB1   ||
            path, Some(1), DIAG_OMNI_SLATE_WX_OR_CLASS,                                                              // | || [B.1] ASC_SB2   ||
            "Slate roster must remain W^X passive (`#!` shebang forbidden)",                                         // | || [B.1] ASC_SB3   ||
        );                                                                                                           // | || [B.1] ASC_SB4   ||
    }                                                                                                                // | || [B.1] ASC_SBE   ||
    for &(ln, len) in &out.trim_issues {                                                                             // | || [B.1] ASC_TI0   ||
        let lim = rules.slate_trim_cols;                                                                             // | || [B.1] ASC_TI1   ||
        report.push_coded_error(                                                                                     // | || [B.1] ASC_TI2   ||
            path, Some(ln), DIAG_OMNI_SLATE_BRACKET_OR_ASSIGN,                                                       // | || [B.1] ASC_TI3   ||
            format!("Slate trim divider {len} cols exceeds {lim} cols"),                                             // | || [B.1] ASC_TI4   ||
        );                                                                                                           // | || [B.1] ASC_TI5   ||
    }                                                                                                                // | || [B.1] ASC_TIE   ||
    for (ln, tr) in &out.header_issues {                                                                             // | || [B.1] ASC_HI0   ||
        report.push_coded_error(                                                                                     // | || [B.1] ASC_HI1   ||
            path, Some(*ln), DIAG_OMNI_SLATE_BRACKET_OR_ASSIGN,                                                      // | || [B.1] ASC_HI2   ||
            format!("Malformed slate double-bracket section header '{tr}'"),                                         // | || [B.1] ASC_HI3   ||
        );                                                                                                           // | || [B.1] ASC_HI4   ||
    }                                                                                                                // | || [B.1] ASC_HIE   ||
    for (ln, sec, tr) in &out.dep_issues {                                                                           // | || [B.1] ASC_DI0   ||
        report.push_coded_error(                                                                                     // | || [B.1] ASC_DI1   ||
            path, Some(*ln), DIAG_OMNI_SLATE_WX_OR_CLASS,                                                            // | || [B.1] ASC_DI2   ||
            format!("Forbidden dependency entry inside [ [{sec}] ]: {tr}"),                                          // | || [B.1] ASC_DI3   ||
        );                                                                                                           // | || [B.1] ASC_DI4   ||
    }                                                                                                                // | || [B.1] ASC_DIE   ||
    for (ln, tr) in &out.bare_eq_issues {                                                                            // | || [B.1] ASC_BQ0   ||
        let ops = &rules.config_binding_ops;                                                                         // | || [B.1] ASC_BQ1   ||
        report.push_coded_error(                                                                                     // | || [B.1] ASC_BQ2   ||
            path, Some(*ln), DIAG_OMNI_SLATE_BRACKET_OR_ASSIGN,                                                      // | || [B.1] ASC_BQ3   ||
            format!("Slate entry uses bare '=' instead of canonical binding ops ({ops:?}): {tr}"),                   // | || [B.1] ASC_BQ4   ||
        );                                                                                                           // | || [B.1] ASC_BQ5   ||
    }                                                                                                                // | || [B.1] ASC_BQE   ||
    for (ln, tr) in &out.missing_op_issues {                                                                         // | || [B.1] ASC_MO0   ||
        let ops = &rules.config_binding_ops;                                                                         // | || [B.1] ASC_MO1   ||
        report.push_coded_error(                                                                                     // | || [B.1] ASC_MO2   ||
            path, Some(*ln), DIAG_OMNI_SLATE_BRACKET_OR_ASSIGN,                                                      // | || [B.1] ASC_MO3   ||
            format!("Slate entry missing canonical binding operator ({ops:?}): {tr}"),                               // | || [B.1] ASC_MO4   ||
        );                                                                                                           // | || [B.1] ASC_MO5   ||
    }                                                                                                                // | || [B.1] ASC_MOE   ||
    let need_sec = !scope.is_block_unit() || scope.has_block(2) || scope.has_block(3);                               // | || [B.1] ASC_NS0A  ||
    if out.section_count == 0 && need_sec {                                                                          // | || [B.1] ASC_NS0   ||
        report.push_coded_error(                                                                                     // | || [B.1] ASC_NS1   ||
            path, None, DIAG_OMNI_SLATE_BRACKET_OR_ASSIGN,                                                           // | || [B.1] ASC_NS2   ||
            "Slate file contains no `[ [section] ]` or `[ [[roster]] ]` headers",                                    // | || [B.1] ASC_NS3   ||
        );                                                                                                           // | || [B.1] ASC_NS4   ||
    }                                                                                                                // | || [B.1] ASC_NSE   ||
    if scope.has_block(1) {                                                                                          // | || [B.1] ASC_WX0   ||
        let meta_end = text.find("BLOCK 2:").unwrap_or(text.len());                                                  // | || [B.1] ASC_WX1   ||
        let meta_slice = &text[..meta_end];                                                                          // | || [B.1] ASC_WX2   ||
        if !rules.wx_markers.iter().any(|m| meta_slice.contains(m.as_str())) {                                       // | || [B.1] ASC_WX3   ||
            report.push_coded_error(                                                                                 // | || [B.1] ASC_WX4   ||
                path, None, DIAG_OMNI_SLATE_WX_OR_CLASS,                                                             // | || [B.1] ASC_WX5   ||
                "Slate Block 1 missing W^X passivity marker (`wx_safe` or `pure_data`)",                             // | || [B.1] ASC_WX6   ||
            );                                                                                                       // | || [B.1] ASC_WX7   ||
        }                                                                                                            // | || [B.1] ASC_WX8   ||
    }                                                                                                                // | || [B.1] ASC_WXE   ||
    if !scope.is_block_unit() && path.file_name().and_then(|s| s.to_str()) == Some("cargo.slate") {                  // | || [B.1] ASC_CG0   ||
        if !out.has_pkg_audit {                                                                                      // | || [B.1] ASC_CG1   ||
            report.push_coded_error(                                                                                 // | || [B.1] ASC_CG1A  ||
                path, None, DIAG_OMNI_SLATE_PAIR_PARITY,                                                             // | || [B.1] ASC_CG1B  ||
                "cargo.slate missing structured [ [package.metadata.audit] ] for Block 4",                           // | || [B.1] ASC_CG1C  ||
            );                                                                                                       // | || [B.1] ASC_CG1D  ||
        }                                                                                                            // | || [B.1] ASC_CG1E  ||
        if !out.has_pkg_closing {                                                                                    // | || [B.1] ASC_CG2   ||
            report.push_coded_error(                                                                                 // | || [B.1] ASC_CG2A  ||
                path, None, DIAG_OMNI_SLATE_PAIR_PARITY,                                                             // | || [B.1] ASC_CG2B  ||
                "cargo.slate missing structured [ [package.metadata.closing] ] for Block 5",                         // | || [B.1] ASC_CG2C  ||
            );                                                                                                       // | || [B.1] ASC_CG2D  ||
        }                                                                                                            // | || [B.1] ASC_CG2E  ||
    }                                                                                                                // | || [B.1] ASC_CGE   ||
    if scope.has_block(1) {                                                                                          // | || [B.1] ASC_F1    ||
        audit_metadata_scoped(path, &text, MetadataFileKind::Slate, rules, scope, report);                           // | || [B.1] ASC_F1C   ||
    }                                                                                                                // | || [B.1] ASC_F1E   ||
    if scope.has_block(2) {                                                                                          // | || [B.1] ASC_F2    ||
        audit_opening_scoped(path, &text, MetadataFileKind::Slate, rules, scope, report);                            // | || [B.1] ASC_F2C   ||
    }                                                                                                                // | || [B.1] ASC_F2E   ||
    if scope.has_block(3) {                                                                                          // | || [B.1] ASC_F3    ||
        audit_body_scoped(path, &text, MetadataFileKind::Slate, rules, scope, report);                               // | || [B.1] ASC_F3C   ||
    }                                                                                                                // | || [B.1] ASC_F3E   ||
    if scope.has_block(4) {                                                                                          // | || [B.1] ASC_F4    ||
        audit_audit_scoped(path, &text, MetadataFileKind::Slate, rules, scope, report);                              // | || [B.1] ASC_F4C   ||
    }                                                                                                                // | || [B.1] ASC_F4E   ||
    if scope.has_block(5) {                                                                                          // | || [B.1] ASC_F5    ||
        audit_closing_scoped(path, &text, MetadataFileKind::Slate, rules, scope, report);                            // | || [B.1] ASC_F5C   ||
    }                                                                                                                // | || [B.1] ASC_F5E   ||
    let secs = out.section_count;                                                                                    // | || [B.1] ASC_SCNT  ||
    report.push_trace(                                                                                               // | || [B.1] ASC_TR0   ||
        "slate", path,                                                                                               // | || [B.1] ASC_TR1   ||
        format!("{} lines ({secs} sections, mask=0x{:02X})", lines.len(), scope.present_mask()),                     // | || [B.1] ASC_TR2   ||
    );                                                                                                               // | || [B.1] ASC_TRE   ||
}                                                                                                                    // | || [B.1] FN_ASCE   ||
/**
 * Audits a `.slate` roster buffer using rules loaded into `rules` under [`ScopeMode::Auto`].
 *
 * # Arguments
 * - `path`: Logical or disk path of the `.slate` file.
 * - `raw`: Raw file bytes to inspect.
 * - `rules`: Active [`RuleSet`].
 * - `report`: Mutable [`CheckReport`].
 *
 * # Returns
 * `()` after delegating cleanly to [`audit_slate_content_scoped`].
 *
 * # Panics & Invariants
 * Never panics.
 *
 * # Diagnostic & DAR Codes
 * - Propagates `DIAG_OMNI_SLATE_0601..0603`.
 */                                                                                                                  // | || [B.1] DOC_ASR   ||
pub fn audit_slate_content_with_rules(                                                                               // | || [B.1] FN_ASR    ||
    path: &Path, raw: &[u8], rules: &RuleSet, report: &mut CheckReport,                                              // | || [B.1] ASR_ARG   ||
) {                                                                                                                  // | || [B.1] ASR_SIG   ||
    audit_slate_content_scoped(path, raw, rules, ScopeMode::Auto, report);                                           // | || [B.1] ASR_CALL  ||
}                                                                                                                    // | || [B.1] FN_ASRE   ||
/**
 * Audits a `.slate` roster file using compiled Rev 5 default rules.
 *
 * # Arguments
 * - `path`: Logical or disk path of the `.slate` file.
 * - `raw`: Raw file bytes to inspect.
 * - `report`: Mutable [`CheckReport`].
 *
 * # Returns
 * `()` after auditing against [`RuleSet::builtin_rev5`].
 *
 * # Panics & Invariants
 * Never panics.
 *
 * # Diagnostic & DAR Codes
 * - Propagates `DIAG_OMNI_SLATE_0601..0603`.
 */                                                                                                                  // | || [B.1] DOC_AS    ||
pub fn audit_slate_content(path: &Path, raw: &[u8], report: &mut CheckReport) {                                      // | || [B.1] FN_AS     ||
    let defaults = RuleSet::builtin_rev5();                                                                          // | || [B.1] AS_DEF    ||
    audit_slate_content_with_rules(path, raw, &defaults, report);                                                    // | || [B.1] AS_CALL   ||
}                                                                                                                    // | || [B.1] FN_ASE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Companion Manifest 1:1 Pairing Verifier | Z=0 PAIR_CHECK ]----------------------------------+ || [B.2] PAIR      ||
// || | DOC: WHAT - Runs `audit_slate_content_scoped` and checks sibling `.toml`/`Cargo.toml`/`CMakeLists.txt` twin.    | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures whole `.slate` rosters reference their companion manifest on disk (`0602`).                 | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Uses `find_sibling_toml(path)` and emits `DIAG_OMNI_SLATE_PAIR_PARITY` when omitted.                | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: `audit_slate_with_pair_scoped`, `_with_rules` & Default Entry ([MIN/REQ]) ]------------------------ | || [B.2.1] PAIR    ||
// || | - - [ Group B.2.1.a: `audit_slate_with_pair*` Public Pair API ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
/**
 * Runs [`audit_slate_content_scoped`] and checks companion manifest reference on disk.
 *
 * # Arguments
 * - `path`: Disk path to the `.slate` roster.
 * - `raw`: Raw file bytes to inspect.
 * - `rules`: Active [`RuleSet`].
 * - `scope_mode`: Explicit [`ScopeMode`].
 * - `report`: Mutable [`CheckReport`] collecting coded diagnostics.
 *
 * # Returns
 * `()` after content and optional sibling manifest pairing verification.
 *
 * # Panics & Invariants
 * Never panics; skips pairing check for single-block fragments.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0602 | Tryte5 251/0xFB TrapParityCrc]`: Sibling manifest unreferenced.
 */                                                                                                                  // | || [B.2] DOC_SPS   ||
pub fn audit_slate_with_pair_scoped(                                                                                 // | || [B.2] FN_SPS    ||
    path: &Path, raw: &[u8], rules: &RuleSet, scope_mode: ScopeMode, report: &mut CheckReport,                       // | || [B.2] SPS_ARG   ||
) {                                                                                                                  // | || [B.2] SPS_SIG   ||
    audit_slate_content_scoped(path, raw, rules, scope_mode, report);                                                // | || [B.2] SPS_CALL  ||
    let raw_str = std::str::from_utf8(raw).unwrap_or("");                                                            // | || [B.2] SPS_RS    ||
    if detect_audit_scope(path, raw_str, scope_mode).is_block_unit() { return; }                                     // | || [B.2] SPS_BU    ||
    if let Some((_, expected_name)) = find_sibling_toml(path)                                                        // | || [B.2] SPS_C0    ||
        && let Ok(text) = std::str::from_utf8(raw)                                                                   // | || [B.2] SPS_C1    ||
        && !text.contains(&expected_name)                                                                            // | || [B.2] SPS_C2    ||
    {                                                                                                                // | || [B.2] SPS_C3    ||
        report.push_coded_error(                                                                                     // | || [B.2] SPS_E1    ||
            path, None, DIAG_OMNI_SLATE_PAIR_PARITY,                                                                 // | || [B.2] SPS_E2    ||
            format!("Sibling '{expected_name}' exists but is unreferenced inside .slate"),                           // | || [B.2] SPS_E3    ||
        );                                                                                                           // | || [B.2] SPS_E4    ||
    }                                                                                                                // | || [B.2] SPS_CE    ||
}                                                                                                                    // | || [B.2] FN_SPSE   ||
/**
 * Runs [`audit_slate_with_pair_scoped`] under [`ScopeMode::Auto`] with custom rules.
 *
 * # Arguments
 * - `path`: Disk path to the `.slate` roster.
 * - `raw`: Raw file bytes to inspect.
 * - `rules`: Active [`RuleSet`].
 * - `report`: Mutable [`CheckReport`].
 *
 * # Returns
 * `()` after content and sibling manifest pairing verification.
 *
 * # Panics & Invariants
 * Never panics.
 *
 * # Diagnostic & DAR Codes
 * - Propagates `DIAG_OMNI_SLATE_0601..0603`.
 */                                                                                                                  // | || [B.2] DOC_SPR   ||
pub fn audit_slate_with_pair_with_rules(                                                                             // | || [B.2] FN_SPR    ||
    path: &Path, raw: &[u8], rules: &RuleSet, report: &mut CheckReport,                                              // | || [B.2] SPR_ARG   ||
) {                                                                                                                  // | || [B.2] SPR_SIG   ||
    audit_slate_with_pair_scoped(path, raw, rules, ScopeMode::Auto, report);                                         // | || [B.2] SPR_CALL  ||
}                                                                                                                    // | || [B.2] FN_SPRE   ||
/**
 * Runs companion manifest pair verification for `.slate` files using Rev 5 default rules.
 *
 * # Arguments
 * - `path`: Disk path to the `.slate` roster.
 * - `raw`: Raw file bytes to inspect.
 * - `report`: Mutable [`CheckReport`].
 *
 * # Returns
 * `()` after auditing against [`RuleSet::builtin_rev5`].
 *
 * # Panics & Invariants
 * Never panics.
 *
 * # Diagnostic & DAR Codes
 * - Propagates `DIAG_OMNI_SLATE_0601..0603`.
 */                                                                                                                  // | || [B.2] DOC_SP    ||
pub fn audit_slate_with_pair(path: &Path, raw: &[u8], report: &mut CheckReport) {                                    // | || [B.2] FN_SP     ||
    let defaults = RuleSet::builtin_rev5();                                                                          // | || [B.2] SP_DEF    ||
    audit_slate_with_pair_with_rules(path, raw, &defaults, report);                                                  // | || [B.2] SP_CALL   ||
}                                                                                                                    // | || [B.2] FN_SPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Quad-State Verifier Status Evaluator | Z=0 GATE ]----------------------------------------+ || [B.3] GATE      ||
// || | DOC: WHAT - Evaluates Rev 5 and readiness into `SlateLeafStatus` (`Proceed/Rollback/Halt`).                     | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Grounds Block 4 triad gate and 16B Proof Sheet synthesis on one pure `const fn`.                    | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Checks `SLATE_TYPES_SEALED`, `SLATE_SCAN_SEALED`, `rev == 5` & `ready`.                             | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: `eval_slate_verify_status` Pure Evaluator ([MIN/REQ]) ]-------------------------------------------- | || [B.3.1] EVAL    ||
// || | - - [ Group B.3.1.a: `eval_slate_verify_status` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
/**
 * Evaluates [`SlateLeafStatus`] for `slate::verify` from ABI revision and readiness flag.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 * - `ready`: `true` when `slate_self_audit()` passed all positive and negative probes.
 *
 * # Returns
 * - [`SlateLeafStatus::Halt`] (`-2`) if lower leaves are unsealed or `rev != 5`.
 * - [`SlateLeafStatus::Rollback`] (`-1`) if `ready` is `false`.
 * - [`SlateLeafStatus::Proceed`] (`+1`) otherwise.
 *
 * # Panics & Invariants
 * Pure `const fn` with zero allocation; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0604 | Tryte5 243/0xF3 Halt]`: Returned on ABI revision or lower-leaf drift.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub const fn eval_slate_verify_status(rev: u32, ready: bool) -> SlateLeafStatus {                                    // | || [B.3] FN_EV     ||
    if SLATE_TYPES_SEALED != 1 || SLATE_SCAN_SEALED != 1                                                             // | || [B.3] EV_C1A    ||
        || rev != SLATE_VERIFY_INTERFACE_REV                                                                         // | || [B.3] EV_C1B    ||
    {                                                                                                                // | || [B.3] EV_C1C    ||
        SlateLeafStatus::Halt                                                                                        // | || [B.3] EV_H      ||
    } else if !ready {                                                                                               // | || [B.3] EV_C2     ||
        SlateLeafStatus::Rollback                                                                                    // | || [B.3] EV_R      ||
    } else {                                                                                                         // | || [B.3] EV_C3     ||
        SlateLeafStatus::Proceed                                                                                   // ==| || [B.3] EV_P      ||
    }                                                                                                                // | || [B.3] EV_END    ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - + || [B.4] CONTRACT  ||
// ||   : For Everyday Builders: Reports malformed `.slate` brackets, bad bindings, hidden deps & missing twin pairs.   : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Preserves `audit_slate_*` with coded `DIAG_OMNI_SLATE_0601..0603` tickets.       : || [B.4] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Pure `rust_body.lib` Wing-7C leaf (`subsystems=3`, zero tests).         : || [B.4] ENGINE    ||
// ||   : @body_contract class=rust_body.lib | subsystems=3 | zero_deps=true | zero_unsafe=true | no_leak=true          : || [B.4] CONTR_1   ||
// ||   : @body_contract+ audience=tri | schema_tier=standard | subsections=3 | groups=3                                : || [B.4] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | `slate::verify` QA      | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Calipers | [A.2] Self-Audit | [A.3] Triad | [A.4] Tests | [A.5] Proof | [A.6]    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX (class=rust_audit.lib | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 ATRIUM ]-------------------+ || [MIN/REQ] A.0   ||
// || | - [A.1] [VERIFY]   Calipers    : Compile-time pins for `types`/`scan` seals, Rev 5, `0x04` & POD ABI sizes.     | || [A.0] STEP_1    ||
// || | - [A.2] [VALIDATE] Self-Audit  : `slate_self_audit` verifying `cargo.slate`, dep firewall, headers & W^X.       | || [A.0] STEP_2    ||
// || | - [A.3] [TRIAD]    Triad Gate  : `slate_verify_triad_gate` & O(1) `DAR_MAP` for `slate::verify`.                | || [A.0] STEP_3    ||
// || | - [A.4] [UNIT]     Unit Suite  : Four-Section tests including composite ops, `cmake.slate` twin & disk template.| || [A.0] STEP_4    ||
// || | - [A.5] [PROOF]    Proof Sheet : 1x executable `slate_verify_proof_sheet` synthesizing 16B Proof Sheet (`0x04`).| || [A.0] STEP_5    ||
// || | - [A.6] [WHY]      Contract    : Tri-Audience WHY + `@audit_contract` sealing Block 4.                          | || [A.0] STEP_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers) | Z=0 VERIFY ]--------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks `SLATE_TYPES_SEALED`, `SLATE_SCAN_SEALED`, Rev 5, `0x04` & 1B/12B/16B POD sizes.              | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops compilation immediately if lower leaves or POD ABI layout drift.                              | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Six zero-cost `const _: () = assert!(...)` assertions verified before runtime.                      | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Pins & C-ABI Layout Assertions ([MIN/REQ]) ]------------------------------------------------ | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Six Compile-Time `slate::verify` Calipers ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(SLATE_TYPES_SEALED == 1 && SLATE_SCAN_SEALED == 1);                                          // ==| || [A.1] LWR_PIN   ||
const _: () = assert!(SLATE_VERIFY_INTERFACE_REV == 5 && SLATE_VERIFY_BATON_BIT == 0x04);                          // ==| || [A.1] REV_PIN   ||
const _: () = assert!(!SLATE_VERIFY_MODULE_ID.is_empty());                                                         // ==| || [A.1] ID_PIN    ||
const _: () = assert!(core::mem::size_of::<SlateLeafStatus>() == 1);                                               // ==| || [A.1] ENM_PIN   ||
const _: () = assert!(core::mem::size_of::<SlateVerifyFlightCard>() == 12);                                        // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<SlateVerifyProofSheet>() == 16);                                        // ==| || [A.1] PS_SIZE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (In-Memory Slate Self-Audit) | Z=0 VALIDATE ]------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies clean `cargo.slate`, dep firewall, bare header rejection & missing W^X rejection.          | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Preserves exact legacy `slate_self_audit()` contract expected by Track 7 callers.                   | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive in-memory probe returning `Ok(())` or static `[E-OMNI-0604]` error string.          | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive `slate_self_audit` Probe ([MIN/REQ]) ]--------------------------------------------- | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: `slate_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * Executes O(1) pure in-memory verification of `.slate` syntax and dependency firewall gates.
 *
 * # Arguments
 * None (evaluates synthetic `cargo.slate` probes in memory with zero disk I/O).
 *
 * # Returns
 * `Ok(())` when nominal `cargo.slate` passes and dep/header/W^X faults trip rollback.
 *
 * # Errors
 * Returns a static `[E-OMNI-0604]` diagnostic string if any positive or negative probe fails.
 *
 * # Panics & Invariants
 * Pure in-memory audit; never panics or writes to disk.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0604 | Tryte5 243/0xF3 Halt]`: Returned if any self-audit probe fails.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn slate_self_audit() -> Result<(), &'static str> {                                                              // | || [A.2] FN_SA     ||
    let valid = sample_valid_cargo_slate();                                                                          // | || [A.2] SA_V1     ||
    let mut ok_report = CheckReport::default();                                                                      // | || [A.2] SA_R1     ||
    audit_slate_content(Path::new("cargo.slate"), valid.as_bytes(), &mut ok_report);                                 // | || [A.2] SA_A1     ||
    if ok_report.verdict() != T4Verdict::Proceed {                                                                   // | || [A.2] SA_C1     ||
        return Err("[E-OMNI-0604] slate self-audit failed: valid cargo.slate rejected");                             // | || [A.2] SA_E1     ||
    }                                                                                                                // | || [A.2] SA_C1E    ||
    let bad_dep = valid.replacen("[ [dependencies] ]", "[ [dependencies] ]\n  serde := \"1.0\"", 1);                 // | || [A.2] SA_BD     ||
    let mut dr = CheckReport::default();                                                                             // | || [A.2] SA_R2     ||
    audit_slate_content(Path::new("cargo.slate"), bad_dep.as_bytes(), &mut dr);                                      // | || [A.2] SA_A2     ||
    if dr.verdict() != T4Verdict::Rollback {                                                                         // | || [A.2] SA_C2     ||
        return Err("[E-OMNI-0604] slate self-audit failed: dependency firewall breached");                           // | || [A.2] SA_E2     ||
    }                                                                                                                // | || [A.2] SA_C2E    ||
    let bad_hdr = valid.replacen("[ [package] ]", "[package]", 1);                                                   // | || [A.2] SA_BH     ||
    let mut hr = CheckReport::default();                                                                             // | || [A.2] SA_R3     ||
    audit_slate_content(Path::new("cargo.slate"), bad_hdr.as_bytes(), &mut hr);                                      // | || [A.2] SA_A3     ||
    if hr.verdict() != T4Verdict::Rollback {                                                                         // | || [A.2] SA_C3     ||
        return Err("[E-OMNI-0604] slate self-audit failed: bare TOML header escaped slate check");                   // | || [A.2] SA_E3     ||
    }                                                                                                                // | || [A.2] SA_C3E    ||
    let no_wx = valid.replacen("wx_safe", "unknown", 1);                                                             // | || [A.2] SA_WX     ||
    let mut wxr = CheckReport::default();                                                                            // | || [A.2] SA_R4     ||
    audit_slate_content(Path::new("cargo.slate"), no_wx.as_bytes(), &mut wxr);                                       // | || [A.2] SA_A4     ||
    if wxr.verdict() != T4Verdict::Rollback {                                                                        // | || [A.2] SA_C4     ||
        return Err("[E-OMNI-0604] slate self-audit failed: missing Block 1 wx_safe escaped");                        // | || [A.2] SA_E4     ||
    }                                                                                                                // | || [A.2] SA_C4E    ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Triad Gate & Tryte5 DAR Ledger | Z=0 TRIAD ]----------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `slate_verify_triad_gate(rev)` and pins `DAR_MAP` for `slate::verify`.                         | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) on revision drift or self-audit fault before releasing `0x04`.                | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `slate_self_audit()` then `eval_slate_verify_status(rev, true)`.                              | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: `slate_verify_triad_gate` & O(1) DAR Fault Map ([STD]) ]------------------------------------------- | || [A.3.1] TRIAD   ||
// || | - - [ Group A.3.1.a: `slate_verify_triad_gate` & O(1) `DAR_MAP` ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
// || | DAR_MAP  : A.1=O.3_pins_12B@R20 | A.2=slate_self_audit@R10 | A.3=triad_gate@R15 | A.4=unit_suite@R5             | || [A.3] DAR_MAP   ||
/**
 * Runs the Wing-7C `slate::verify` Signal Triad gate for revision `rev`.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 *
 * # Returns
 * [`SlateLeafStatus::Proceed`] when self-audit passes at Rev 5, else [`SlateLeafStatus::Halt`].
 *
 * # Panics & Invariants
 * Fails closed on any self-audit failure or revision mismatch; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0604 | Tryte5 243/0xF3 Halt]`: Returned whenever self-audit or revision fails.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn slate_verify_triad_gate(rev: u32) -> SlateLeafStatus {                                                        // | || [A.3] FN_TG     ||
    if slate_self_audit().is_err() { return SlateLeafStatus::Halt; }                                                 // | || [A.3] TG_SA     ||
    eval_slate_verify_status(rev, true)                                                                            // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [UNIT] Section 4 - Four-Section Inline Unit Tests | Z=0 UNIT_TESTS ]-----------------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Verifies clean rosters, composite ops, `cmake.slate` twin, disk templates & `0x04` commit.          | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Preserves 100% of original `.slate` tests while verifying coded `0601..0604` emissions.             | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]` with zero test leakage outside Block 4.                      | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section `slate::verify` Unit Suite ([STD]) ]-------------------------------------------------- | || [A.4.1] SUITE   ||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants & Templates / Emergence ] - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_T     ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] CLIPPY    ||
mod tests {                                                                                                          // | || [A.4] MOD_T     ||
    use super::*;                                                                                                    // | || [A.4] USE_S     ||
    /**
     * Section 1 (`Always Pass`) inline test verifying clean `cargo.slate` & composite operators.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when standard and composite-operator `.slate` rosters pass with `+1:PROCEED`.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` on any audit regression.
     *
     * # Diagnostic & DAR Codes
     * Confirms clean `+1:PROCEED` `.slate` baseline.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_AT     ||
    fn test_slate_sec1_always_pass_clean_and_composite() {                                                           // | || [A.4] T1_FN     ||
        let doc = sample_valid_cargo_slate();                                                                        // | || [A.4] T1_DC     ||
        let mut r = CheckReport::default();                                                                          // | || [A.4] T1_R      ||
        audit_slate_content(Path::new("cargo.slate"), doc.as_bytes(), &mut r);                                       // | || [A.4] T1_C      ||
        assert_eq!(r.verdict(), T4Verdict::Proceed, "issues: {:?}", r.issues);                                       // | || [A.4] T1_A1     ||
        let shaped = concat!(                                                                                        // | || [A.4] T1_S0     ||
            "# ==============================================================================\n",                    // | || [A.4] T1_S1     ||
            "# BLOCK 1: METADATA | [wx_safe]\n",                                                                     // | || [A.4] T1_S2     ||
            "[ [package] ]\n  [ name := \"sample\" :: version := \"0.2.0\" ]\n",                                     // | || [A.4] T1_S3     ||
            "# BLOCK 2: OPENING\n[ [dependencies] ]\n[ [features] ]\n",                                              // | || [A.4] T1_S4     ||
            "  { mode_dial } =: [ std ] |! [ bare_metal ]\n",                                                        // | || [A.4] T1_S5     ||
            "# BLOCK 3: BODY\n[ [[bin]] ]\n  . bin => \"src/main.rs\" --> { std }\n",                                // | || [A.4] T1_S6     ||
            "# BLOCK 4: AUDIT\n[ [dev-dependencies] ]\n",                                                            // | || [A.4] T1_S7     ||
            "[ [package.metadata.audit] ]\n  max_external_deps := 0\n",                                              // | || [A.4] T1_S8     ||
            "# BLOCK 5: CLOSING\n[ [package.metadata.closing] ]\n  status := \"OK\"\n",                              // | || [A.4] T1_S9     ||
        );                                                                                                           // | || [A.4] T1_SE     ||
        let mut r2 = CheckReport::default();                                                                         // | || [A.4] T1_R2     ||
        audit_slate_content(Path::new("cargo.slate"), shaped.as_bytes(), &mut r2);                                   // | || [A.4] T1_C2     ||
        assert_eq!(r2.verdict(), T4Verdict::Proceed, "issues: {:?}", r2.issues);                                     // | || [A.4] T1_A2     ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Section 2 (`Never Fail`) inline test verifying coded `0601`/`0602`/`0603` error tickets.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when bare `=`, missing `audit` table, and forbidden dev-dep emit exact coded errors.
     *
     * # Panics & Invariants
     * Panics via `assert!` if coded diagnostics drift.
     *
     * # Diagnostic & DAR Codes
     * Asserts `E-OMNI-0601`, `E-OMNI-0602`, and `E-OMNI-0603`.
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_AT     ||
    fn test_slate_sec2_never_fail_coded_dep_meta_and_assign() {                                                      // | || [A.4] T2_FN     ||
        let dep = sample_valid_cargo_slate()                                                                         // | || [A.4] T2_DP0    ||
            .replacen("[ [dev-dependencies] ]", "[ [dev-dependencies] ]\n  anyhow := \"1\"", 1);                     // | || [A.4] T2_DP1    ||
        let mut r1 = CheckReport::default();                                                                         // | || [A.4] T2_R1     ||
        audit_slate_content(Path::new("cargo.slate"), dep.as_bytes(), &mut r1);                                      // | || [A.4] T2_C1     ||
        assert!(r1.issues.iter().any(|i| i.diag_code == Some(DIAG_OMNI_SLATE_WX_OR_CLASS)));                         // | || [A.4] T2_A1     ||
        let nometa = sample_valid_cargo_slate()                                                                      // | || [A.4] T2_NM0    ||
            .replacen("[ [package.metadata.audit] ]", "[ [package.extra] ]", 1);                                     // | || [A.4] T2_NM1    ||
        let mut r2 = CheckReport::default();                                                                         // | || [A.4] T2_R2     ||
        audit_slate_content(Path::new("cargo.slate"), nometa.as_bytes(), &mut r2);                                   // | || [A.4] T2_C2     ||
        assert!(r2.issues.iter().any(|i| i.diag_code == Some(DIAG_OMNI_SLATE_PAIR_PARITY)));                         // | || [A.4] T2_A2     ||
        let bare = sample_valid_cargo_slate()                                                                        // | || [A.4] T2_BR0    ||
            .replacen("name := \"sample\"", "name = \"sample\"", 1);                                                 // | || [A.4] T2_BR     ||
        let mut r3 = CheckReport::default();                                                                         // | || [A.4] T2_R3     ||
        audit_slate_content(Path::new("config.slate"), bare.as_bytes(), &mut r3);                                    // | || [A.4] T2_C3     ||
        assert!(r3.issues.iter().any(|i| i.diag_code == Some(DIAG_OMNI_SLATE_BRACKET_OR_ASSIGN)));                   // | || [A.4] T2_A3     ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Section 3 (`Invariants`) test verifying `cmake.slate` <-> `CMakeLists.txt` & disk templates.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `cmake.slate` sibling pairing enforces `0602` and disk templates pass block scope.
     *
     * # Panics & Invariants
     * Cleans up its temporary directory before asserting; never leaves scratch files behind.
     *
     * # Diagnostic & DAR Codes
     * Asserts `E-OMNI-0602` on missing `CMakeLists.txt` reference and `0` errors on templates.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_AT     ||
    fn test_slate_sec3_invariants_cmake_pair_and_templates() {                                                       // | || [A.4] T3_FN     ||
        let pid = std::process::id();                                                                                // | || [A.4] T3_PID    ||
        let tmp = std::env::temp_dir().join(format!("omnicheck_cmake_slate_{pid}"));                                 // | || [A.4] T3_TMP    ||
        let _ = std::fs::create_dir_all(&tmp);                                                                       // | || [A.4] T3_MK     ||
        let _ = std::fs::write(                                                                                      // | || [A.4] T3_WR0    ||
            tmp.join("CMakeLists.txt"), "cmake_minimum_required(VERSION 3.20)\n",                                    // | || [A.4] T3_WR1    ||
        );                                                                                                           // | || [A.4] T3_WR     ||
        let cmake_slate = tmp.join("cmake.slate");                                                                   // | || [A.4] T3_CS     ||
        let bad = sample_valid_cargo_slate();                                                                        // | || [A.4] T3_BD     ||
        let mut r_miss = CheckReport::default();                                                                     // | || [A.4] T3_RM     ||
        audit_slate_with_pair(&cmake_slate, bad.as_bytes(), &mut r_miss);                                            // | || [A.4] T3_CM     ||
        let good = format!("{bad}\n# companion: CMakeLists.txt\n");                                                  // | || [A.4] T3_GD     ||
        let mut r_ok = CheckReport::default();                                                                       // | || [A.4] T3_RO     ||
        audit_slate_with_pair(&cmake_slate, good.as_bytes(), &mut r_ok);                                             // | || [A.4] T3_CO     ||
        let _ = std::fs::remove_dir_all(&tmp);                                                                       // | || [A.4] T3_DL     ||
        assert!(r_miss.issues.iter().any(|i| i.diag_code == Some(DIAG_OMNI_SLATE_PAIR_PARITY)));                     // | || [A.4] T3_A1     ||
        assert_eq!(r_ok.verdict(), T4Verdict::Proceed, "issues: {:?}", r_ok.issues);                                 // | || [A.4] T3_A2     ||
        let tpl_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../templates/slate");                              // | || [A.4] T3_TD     ||
        let rules = RuleSet::builtin_rev5();                                                                         // | || [A.4] T3_RL     ||
        let names = [                                                                                                // | || [A.4] T3_NM0    ||
            "opening_block.slate", "body_block.slate", "audit_block.slate", "closing_block.slate",                   // | || [A.4] T3_NM1    ||
        ];                                                                                                           // | || [A.4] T3_NM2    ||
        for name in names {                                                                                          // | || [A.4] T3_L0     ||
            let p = tpl_dir.join(name);                                                                              // | || [A.4] T3_L1     ||
            let raw = std::fs::read(&p).expect("read slate tpl");                                                    // | || [A.4] T3_L2     ||
            let mut rt = CheckReport::default();                                                                     // | || [A.4] T3_L3     ||
            audit_slate_content_scoped(&p, &raw, &rules, ScopeMode::Block, &mut rt);                                 // | || [A.4] T3_L4     ||
            assert_eq!(rt.error_count(), 0, "{name} issues: {:?}", rt.issues);                                       // | || [A.4] T3_L5     ||
        }                                                                                                            // | || [A.4] T3_LE     ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Section 4 (`Emergence`) inline test verifying 16B Proof Sheet, Flight Card & `0x04` commit.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `slate_verify_proof_sheet` packs `0x04` and commit succeeds.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` on proof or commit law regression.
     *
     * # Diagnostic & DAR Codes
     * Verifies `+1:PROCEED` `0x04` release without `[E-OMNI-0604 | Tryte5 243/0xF3 Halt]`.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_AT     ||
    fn test_slate_sec4_emergence_proof_sheet_and_commit() {                                                          // | || [A.4] T4_FN     ||
        let ps = slate_verify_proof_sheet();                                                                         // | || [A.4] T4_PS     ||
        let card = slate_verify_flight_card();                                                                       // | || [A.4] T4_FC     ||
        assert_ne!(ps.earned_baton, 0);                                                                              // | || [A.4] T4_BT     ||
        assert_eq!(ps.criteria_mask, 0x000F);                                                                        // | || [A.4] T4_MK     ||
        assert!(is_slate_verify_ready());                                                                            // | || [A.4] T4_RD     ||
        assert_eq!(commit_slate_verify_baton(&card), Ok(SLATE_VERIFY_BATON_BIT));                                    // | || [A.4] T4_CM     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]---------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `SlateVerifyProofSheet` evaluating Sec 1..Sec 4 once (`1x`) -> `0x04`.              | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Lets `slate/mod.rs` verify `slate::verify` in O(1) cleanly.                                         | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `slate_verify_flight_card` and `is_slate_verify_ready`.                      | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `slate_verify_proof_sheet` & Baton Interlock ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates `slate::verify` criteria once (`1x`) and synthesizes a 16-byte
 * [`SlateVerifyProofSheet`].
 *
 * # Arguments
 * None (evaluates compiled static pins and [`slate_self_audit`] in a single pass).
 *
 * # Returns
 * Exact 16-byte `#[repr(C)]` [`SlateVerifyProofSheet`] packing `earned_baton`, criteria mask,
 * section verdicts, validity, soundness, and escalation subcode.
 *
 * # Panics & Invariants
 * Single-pass zero-heap evaluation consumed once by Block 5 Flight Card builders; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Releases `earned_baton` (`0x04` in high 16 bits) strictly when `validity > 0` and `t4 >= 0`.
 * - Encodes `escalation_code = 604` (`[E-OMNI-0604 | Tryte5 243/0xF3 Halt]`) on failure.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn slate_verify_proof_sheet() -> SlateVerifyProofSheet {                                                         // | || [A.5] FN_PS     ||
    let s1: i8 = if SLATE_TYPES_SEALED == 1 && SLATE_SCAN_SEALED == 1                                                // | || [A.5] PS_S10    ||
        && SLATE_VERIFY_INTERFACE_REV == 5                                                                           // | || [A.5] PS_S11    ||
    { 1 } else { -2 };                                                                                               // | || [A.5] PS_S1     ||
    let s2: i8 = if slate_self_audit().is_ok() { 1 } else { -2 };                                                    // | || [A.5] PS_S2     ||
    let s3: i8 = if s2 == 1 {                                                                                        // | || [A.5] PS_S3A    ||
        eval_slate_verify_status(SLATE_VERIFY_INTERFACE_REV, true) as i8                                             // | || [A.5] PS_S3B    ||
    } else { -2 };                                                                                                   // | || [A.5] PS_S3E    ||
    let s4: i8 = if s1 == 1 && s2 == 1 && SLATE_VERIFY_SEALED == 1 { s3 } else { -2 };                               // | || [A.5] PS_S4     ||
    let t4 = s1.min(s2).min(s3).min(s4);                                                                             // | || [A.5] PS_T4     ||
    let validity: i8 = if s1 == 1 && s2 == 1 { 1 } else { -2 };                                                      // | || [A.5] PS_VAL    ||
    let soundness: i8 = if t4 >= 1 { 1 } else if t4 == 0 { 0 } else { -1 };                                          // | || [A.5] PS_SND    ||
    let mut mask: u16 = 0;                                                                                           // | || [A.5] PS_M0     ||
    if s1 >= 0 { mask |= 0x0001; }                                                                                   // | || [A.5] PS_M1     ||
    if s2 >= 0 { mask |= 0x0002; }                                                                                   // | || [A.5] PS_M2     ||
    if s3 >= 0 { mask |= 0x0004; }                                                                                   // | || [A.5] PS_M3     ||
    if s4 >= 0 { mask |= 0x0008; }                                                                                   // | || [A.5] PS_M4     ||
    let esc: u16 = if t4 < 0 { 604 } else { 0 };                                                                     // | || [A.5] PS_ESC    ||
    let earned: u32 = if validity > 0 && t4 >= 0 {                                                                   // | || [A.5] PS_E0     ||
        (SLATE_VERIFY_BATON_BIT << 16) | (u32::from(soundness > 0) << 8) | u32::from(mask)                           // | || [A.5] PS_E1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_EE     ||
    SlateVerifyProofSheet {                                                                                          // | || [A.5] PS_RET0   ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_RET1   ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_RET2   ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_RET3   ||
    }                                                                                                              // ==| || [A.5] PS_RET    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Proves `cargo.slate`, `cmake.slate` twins & disk templates pass with zero errors.      : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Locks `slate_self_audit`, pairing test, template check & `0x04` Proof Sheet.     : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Pure 1x Proof Sheet interlock releasing `0x04` strictly when Sound.     : || [A.6] ENGINE    ||
// ||   : @audit_contract class=rust_audit.lib | sections=4 | proof_sheet=16B | baton=0x04 | no_leak=true               : || [A.6] CONTR_1   ||
// ||   : @audit_contract+ audience=tri | schema_tier=standard | subsections=5 | groups=5                               : || [A.6] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] Play | [C.2] Project | [C.3] Record | [C.4] Commit | [C.5] Witness & 3rd Key     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=rust_closing.lib | AUDIT --> CLOSING) | Z=0 T4 OUTPUT PORT ]----------------------+ || [MIN/REQ] C.0   ||
// || | - [C.1] [PLAY]    : `SLATE_VERIFY_SEALED = 1` & 1x `is_slate_verify_ready()` readiness probe.                   | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] : Double-Rail CPI-SI projector (`project_slate_verify_rail`) & Tryte5 trunk mapper.           | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  : 1x `slate_verify_flight_card()` packing Block 4 A.5 Proof Sheet into 12B stack POD.         | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  : Pure `const fn` `can_commit_slate_verify` & `commit_slate_verify_baton` (`0x04`).           | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] : Tri-Audience WHY, 4 witness states, `@closing_contract` & `@scripture_third_key`.           | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] Leaf Readiness Seal & Health Handshake | Z=0 PLAY ]---------------------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Publishes `SLATE_VERIFY_SEALED = 1` and 1x Proof-bound `is_slate_verify_ready()`.                   | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Lets `slate/mod.rs` confirm leaf `0x04` readiness in O(1) before emitting `0x0020`.                 | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluates `slate_verify_proof_sheet().earned_baton != 0`.                                           | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: `SLATE_VERIFY_SEALED` & `is_slate_verify_ready` ([MIN/REQ]) ]-------------------------------------- | || [C.1.1] PLAY    ||
// || | - - [ Group C.1.1.a: Leaf `0x04` Seal & Readiness Probe ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Compile-time seal pin attesting Wing-7C `slate::verify` Option A `5/5 +1:STANDARD` alignment.
 *
 * # Value & Invariants
 * Fixed to `1u8`; checked statically by `slate/mod.rs`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0604 | Tryte5 243/0xF3 Halt]`: Unset seal halts downstream compilation.
 */                                                                                                                  // | || [C.1] DOC_SL    ||
pub const SLATE_VERIFY_SEALED: u8 = 1;                                                                             // ==| || [SEAL] VERIFY=1 ||
/**
 * Returns `true` when `slate::verify` synthesizes a non-zero earned baton in its 16B Proof Sheet.
 *
 * # Arguments
 * None (evaluates [`slate_verify_proof_sheet`] once).
 *
 * # Returns
 * `true` on clean `+1:PROCEED` baton release, else `false`.
 *
 * # Panics & Invariants
 * Pure read-only readiness probe; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0604 | Tryte5 243/0xF3 Halt]`: Returns `false` if any self-audit check fails.
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_slate_verify_ready() -> bool {                                                                             // | || [C.1] FN_RDY    ||
    slate_verify_proof_sheet().earned_baton != 0                                                                   // ==| || [C.1] RDY_RET   ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Double-Rail CPI-SI & Tryte5 Trunk Projectors | Z=0 PROJECT ]---------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `SlateVerifyFlightCard` into Double-Rail CPI-SI string & `Tryte5Trunk` sentinel.           | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps safe-stop quad-state diagnostics uniform across Wing-7C leaves.                               | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` match over `(macro_cpi, micro_si)`.                                                 | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: `project_slate_verify_rail` & `project_slate_verify_trunk` ([STD]) ]------------------------------- | || [C.2.1] PROJ    ||
// || | - - [ Group C.2.1.a: Double-Rail String & Tryte5 Trunk Mapping ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
/**
 * Projects a [`SlateVerifyFlightCard`] onto its Double-Rail CPI-SI status string.
 *
 * # Arguments
 * - `card`: Reference to the 12-byte [`SlateVerifyFlightCard`] to project.
 *
 * # Returns
 * Static posture string (`"CLEAR:PROCEED"`, `"CLEAR:AWAIT"`, `"CLEAR:ROLLBACK"`, or `"HALT:HALT"`).
 *
 * # Panics & Invariants
 * Pure `const fn` with zero allocation; never panics.
 *
 * # Diagnostic & DAR Codes
 * Maps `[E-OMNI-0604]` halts strictly onto `"HALT:HALT"`.
 */                                                                                                                  // | || [C.2] DOC_PR    ||
#[must_use]                                                                                                          // | || [C.2] MU_PR     ||
pub const fn project_slate_verify_rail(card: &SlateVerifyFlightCard) -> &'static str {                               // | || [C.2] FN_PR     ||
    match (card.macro_cpi, card.micro_si) {                                                                          // | || [C.2] PR_M0     ||
        (1, 1) => "CLEAR:PROCEED",                                                                                   // | || [C.2] PR_P1     ||
        (1, 0) => "CLEAR:AWAIT",                                                                                     // | || [C.2] PR_0      ||
        (1, -1) => "CLEAR:ROLLBACK",                                                                                 // | || [C.2] PR_N1     ||
        _ => "HALT:HALT",                                                                                            // | || [C.2] PR_HL     ||
    }                                                                                                              // ==| || [C.2] PR_END    ||
}                                                                                                                    // | || [C.2] FN_PRE    ||
/**
 * Maps a [`SlateVerifyFlightCard`] onto its Tryte5 sentinel trunk (`Proceed/Await/Rollback/Halt`).
 *
 * # Arguments
 * - `card`: Reference to the 12-byte [`SlateVerifyFlightCard`] to classify.
 *
 * # Returns
 * Corresponding [`crate::error::Tryte5Trunk`] sentinel (`246`, `245`, `244`, or `243`).
 *
 * # Panics & Invariants
 * Pure `const fn` with zero allocation; never panics.
 *
 * # Diagnostic & DAR Codes
 * Routes non-proceed states to `Rollback` (`244`) or `Halt` (`243`).
 */                                                                                                                  // | || [C.2] DOC_PT    ||
#[must_use]                                                                                                          // | || [C.2] MU_PT     ||
pub const fn project_slate_verify_trunk(card: &SlateVerifyFlightCard) -> crate::error::Tryte5Trunk {                 // | || [C.2] FN_PT     ||
    if card.macro_cpi <= -2 || card.micro_si <= -2 {                                                                 // | || [C.2] PT_C1     ||
        crate::error::Tryte5Trunk::Halt                                                                              // | || [C.2] PT_H      ||
    } else if card.micro_si == -1 {                                                                                  // | || [C.2] PT_C2     ||
        crate::error::Tryte5Trunk::Rollback                                                                          // | || [C.2] PT_R      ||
    } else if card.micro_si == 0 {                                                                                   // | || [C.2] PT_C3     ||
        crate::error::Tryte5Trunk::Await                                                                             // | || [C.2] PT_A      ||
    } else {                                                                                                         // | || [C.2] PT_C4     ||
        crate::error::Tryte5Trunk::Proceed                                                                         // ==| || [C.2] PT_P      ||
    }                                                                                                                // | || [C.2] PT_END    ||
}                                                                                                                    // | || [C.2] FN_PTE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Stack-Only 12-Byte Flight Card Synthesizer | Z=0 RECORD ]-------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Synthesizes 12B `SlateVerifyFlightCard` consuming Block 4 A.5 Proof Sheet once (`1x`).              | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Prevents redundant self-audit cascades by binding Block 5 directly to A.5 Proof Sheet truth.        | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reads `ps.validity` and `ps.t4_verdict` into stack-only C-ABI fields.                               | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: `slate_verify_flight_card` Proof-Bound Constructor ([MIN/REQ]) ]----------------------------------- | || [C.3.1] CARD    ||
// || | - - [ Group C.3.1.a: `slate_verify_flight_card` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Synthesizes a 12-byte [`SlateVerifyFlightCard`] bound directly to Block 4 A.5 Proof Sheet truth.
 *
 * # Arguments
 * None (consumes [`slate_verify_proof_sheet`] in a single pass).
 *
 * # Returns
 * Exact 12-byte `#[repr(C)]` [`SlateVerifyFlightCard`] reflecting live leaf readiness.
 *
 * # Panics & Invariants
 * Stack-only zero-heap constructor; never panics.
 *
 * # Diagnostic & DAR Codes
 * Sets `macro_cpi = -2` whenever Proof Sheet validity fails (`E-OMNI-0604`).
 */                                                                                                                  // | || [C.3] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.3] MU_FC     ||
pub fn slate_verify_flight_card() -> SlateVerifyFlightCard {                                                         // | || [C.3] FN_FC     ||
    let ps = slate_verify_proof_sheet();                                                                             // | || [C.3] FC_PS     ||
    let macro_cpi: i8 = if ps.validity > 0 { 1 } else { -2 };                                                        // | || [C.3] FC_MC     ||
    let lower: u8 = (SLATE_TYPES_SEALED & 1) | ((SLATE_SCAN_SEALED & 1) << 1);                                       // | || [C.3] FC_LW     ||
    SlateVerifyFlightCard {                                                                                          // | || [C.3] FC_R0     ||
        baton_bit: SLATE_VERIFY_BATON_BIT, interface_rev: SLATE_VERIFY_INTERFACE_REV,                                // | || [C.3] FC_R1     ||
        macro_cpi, micro_si: ps.t4_verdict, lower_mask: lower, reserved: 0,                                          // | || [C.3] FC_R2     ||
    }                                                                                                              // ==| || [C.3] FC_RE     ||
}                                                                                                                    // | || [C.3] FN_FCE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Law Gate (`0x04`) | Z=0 COMMIT ]------------------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Verifies Commit Law via `can_commit_slate_verify` & releases baton `0x04` cleanly.                  | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Refuses forged or degraded Flight Cards fail-closed before `slate/mod.rs` accepts `0x04`.           | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` guard checking `baton_bit`, `interface_rev`, `lower_mask == 0x03` & rails.          | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: `can_commit_slate_verify` & `commit_slate_verify_baton` ([MIN/REQ]) ]------------------------------ | || [C.4.1] COMMIT  ||
// || | - - [ Group C.4.1.a: Atomic `0x04` Leaf Commit Gate ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
/**
 * Returns `true` iff `card` satisfies Commit Law for Wing-7C `slate::verify` (`0x04`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`SlateVerifyFlightCard`].
 *
 * # Returns
 * `true` when `baton_bit == 0x04`, `interface_rev == 5`, `lower_mask == 0x03`, `macro_cpi == 1`,
 * and `micro_si >= 0`.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Prevents `[E-OMNI-0604]` degraded cards from committing `0x04`.
 */                                                                                                                  // | || [C.4] DOC_CC    ||
#[must_use]                                                                                                          // | || [C.4] MU_CC     ||
pub const fn can_commit_slate_verify(card: &SlateVerifyFlightCard) -> bool {                                         // | || [C.4] FN_CC     ||
    card.baton_bit == SLATE_VERIFY_BATON_BIT                                                                         // | || [C.4] CC_1      ||
        && card.interface_rev == SLATE_VERIFY_INTERFACE_REV                                                          // | || [C.4] CC_2      ||
        && card.lower_mask == 0x03                                                                                   // | || [C.4] CC_3      ||
        && card.macro_cpi == 1                                                                                       // | || [C.4] CC_4      ||
        && card.micro_si >= 0                                                                                      // ==| || [C.4] CC_5      ||
}                                                                                                                    // | || [C.4] FN_CCE    ||
/**
 * Atomically verifies [`can_commit_slate_verify`] before releasing leaf baton `0x04`.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`SlateVerifyFlightCard`] seeking baton commit.
 *
 * # Returns
 * `Ok(SLATE_VERIFY_BATON_BIT)` (`0x04`) on clean Commit Law pass.
 *
 * # Errors
 * Returns `Err("E-OMNI-0604")` whenever Commit Law refuses release.
 *
 * # Panics & Invariants
 * Pure `const fn` atomic gate; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-OMNI-0604 | Tryte5 243/0xF3 Halt]`: Returned on Commit Law refusal.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_slate_verify_baton(card: &SlateVerifyFlightCard) -> Result<u32, &'static str> {                  // | || [C.4] FN_CMT    ||
    if can_commit_slate_verify(card) { Ok(SLATE_VERIFY_BATON_BIT) } else { Err("E-OMNI-0604") }                    // ==| || [C.4] CMT_RET   ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness States, Contract & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Closes the `.slate` verifier cleanly so every zero-dep roster stays exact.             : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes `SLATE_VERIFY_SEALED`, 12B Flight Card & atomic `0x04` commit gate.    : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-heap Wing-7C leaf port sealing `slate::verify` with 3rd witness.   : || [C.5] ENGINE    ||
// ||   : @closing_contract class=rust_closing.lib | archetype=rust_closing_port | t4_state=+1:PROCEED                  : || [C.5] CONTRACT  ||
// ||   : @closing_contract+ t4_positions=4 | double_rail=true | proof_bound=true | commit_mode=pass_on | no_leak=true  : || [C.5] CONTRACT+ ||
// ||   : @closing_contract+ witness_states=4 | audience=tri | schema_tier=standard | third_key=true                    : || [C.5] CONTR_3   ||
// ||   : @closing_contract+ subsections=4 | groups=4                                                                   : || [C.5] CONTR_4   ||
// ||   : - witness_proceed  (+1:PROCEED)  : `slate::verify` verified Sound; committing baton `0x04` cleanly.           : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Verifier rests calmly at equilibrium awaiting next roster wave.            : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Reverse walk `Closing <-- Audit` localizes verifier drift via DAR.         : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : ABI drift or `[E-OMNI-0604]` fault locks `0x04` promotion closed.          : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Psalms 89:38 (open:WEB) [C63.59[-+-0+]]                                                  : || [C.5] 3RD_KEY   ||
// ||   :   "But you have rejected and spurned. You have been angry with your anointed."                                : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
