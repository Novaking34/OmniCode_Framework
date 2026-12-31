// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Rung-8 Track Sweep & Layer Orchestrator  | [Z:+1] META   || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [REQ] M.0 INDEX ||
// || | - [M.1..M.3] [MIN/REQ] Identity & Lifecycle : Project, file, @id, @group, @layer, bounded @archetype & dates.   | || [M.0] ITEM_1    ||
// || | - [M.4..M.6] [MIN/REQ] Role, Chassis & Seams: System, role, maturity, whole-Track sweeper chassis & seams.      | || [M.0] ITEM_2    ||
// || | - [M.7]      [MIN/REQ] Triadic V2 Seal      : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96.      | || [M.0] ITEM_3    ||
// || | - [M.8]      [STD]     Tri-Audience Purpose : Everyday Builders + Intermediate Devs + Senior/CPI-SI Agents.     | || [M.0] ITEM_4    ||
// || | - [M.9]      [STD]     @metadata_contract   : Block 1 handoff lock (`METADATA --> OPENING`) & schema tier.      | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | ---[ M.1.1: Project, File, Identity & Lifecycle Coordinates ([MIN/REQ]) ]-------------------------------------- | || [M.1.1] ID_LIFE ||
// || | - - [ Group M.1.1.a: Header Lineage & Bounded Rust Library Ontology ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.a   ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          validator/omnicheck/src/auditors/track/sweep.rs                                                  | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.auditors.track.sweep                                         | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung 8 - Whole-Track Manifest, Data Pair, CMake & Layer Sweep Leaf (`0x10`)              | || [M.2] LAYER     ||
// || | @archetype     rust_lib | operational | zero_deps | zero_unsafe | tier_1_working                                | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ rust_vault_lib ] | Option A 143+1 LF = 144 B | Rust 2024                              | || [M.2] ONTOLOGY  ||
// || | - - [ Group M.1.1.b: Version, Coordinate & Provenance ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.b   ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-28                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-28                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Sweep Seams ([MIN/REQ]) ]----------------------------------- | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Clean-Room Track 7 Validator (`omnicheck`)                                              | || [M.4] SYSTEM    ||
// || | @role          Sweep Track Contracts, Data Pairs, CMake Modules, Code Layers & Polyglot Headers (`0x10`)        | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-8 Track Sweep Leaf)                          | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(F + H) deterministic Track directory sweep across manifests, pairs & headers                   | || [M.5] SCALE     ||
// || | @format        rust_vault_lib                                                                                   | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=root manifests | IDEAL=data+layers | MAX=full polyglot sweep                | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         in: types, discovery, pairing, polyglot, languages, rules | out: track/mod.rs, cli/dispatch.rs   | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Deterministic lexical sweep honoring `TrackPolicy` counts, 0-byte stubs & `--no-tools`.       | || [M.6] INVAR 2   ||
// || |                3. Links `E-TRCK-0501..0504` & releases Leaf 0x10 baton via 16B `TrackSweepProofSheet`.          | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Job 34:11                                                                                      : || [Z:-1] KJV (0)  ||
// ||   :   "For the work of a man shall he render unto him, and cause every man to find according to his ways."        : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Psalms 62:12                                                                                   : || [Z:-1] WEB (+1) ||
// ||   :   "Also to you, Lord, belongs loving kindness, for you reward every man according to his work."               : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C56.86[0--0+]] (Job 34:11) | [C61.16[--0+0]] (Psalms 62:12) dual-witness coordinates          : || [Z:-1] ANCHOR   ||
// ||   : @principle     Every Track manifest, data pair, CMake file, and source layer is judged honestly by its work   : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:3f29855abbbcfc29de840786:a15be428ed3ad5bec2826fc857b9369857a7a10442ab0c75      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Walks an entire Track folder from root contracts down to data sheets and headers so  : || [M.8] HUMAN     ||
// ||   :     missing manuals, unmatched tables, or broken build files are caught in one predictable pass.              : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Slims `audit_track_dir_with_options`, `sweep_track_layers_with`, and           : || [M.8] INTERMED  ||
// ||   :     `audit_cmake_modules_in_dir` cleanly out of `track/mod.rs` so the hub stays thin and zero-heap.           : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Rung-8 Leaf `0x10` uniting `TrackPolicy`, `discovery`, `pairing`,     : || [M.8] ENGINE    ||
// ||   :     `polyglot`, and Wing 7B/7C language auditors behind `DIAG_TRCK_SWEEP_*` (`E-TRCK-0501..0504`).            : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, Rung-8 Track sweep ontology, and ALGO-02 V2 placeholder locked; yielding Static Hemisphere X.       : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Track Sweeper Firewall & PODs     | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Mod Doc | O.2 Imports | O.3 Pins | O.4 PODs | O.5 Model | O.6 Gate              || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Sweep Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]---------------------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Rung-8 Leaf `0x10` orchestrating whole-Track contract, data-pair & layer sweeps.  | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Mod Rustdoc   : Closed `/*! ... */` docs with `E-TRCK-0501..0504` DAR codes.               | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Firewall      : Downward `track/{types..polyglot}`, language auditors, `rules` & DAR pins. | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Leaf Pins     : `TRACK_SWEEP_REV = 5` & `TRACK_SWEEP_BATON_BIT = 0x10`.                    | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Proof PODs    : 12B `TrackSweepFlightCard` & 16B `TrackSweepProofSheet`.                   | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Model & Gate  : Tri-Audience mental model + verified `@intake_posture` into Block 3.       | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module-Level Multi-Line Rustdoc Header | Z=0 THRESHOLD ]-----------------------------------------------+ || [O.1] MOD_DOC   ||
// || | DOC: WHAT - Documents Rung-8 Leaf `0x10` (`auditors::track::sweep`) directory & layer orchestration engine.     | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Slims `audit_track_dir*` & `sweep_track_layers_with` out of `track/mod.rs` so the hub stays thin.   | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed `/*! ... */` docstring window (`<= 96` cols) verified clean under `cargo doc -D warnings`.   | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Module Documentation ([MIN/REQ]) ]----------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Rung-8 Track Sweep Rustdoc & Covered DAR Codes ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/*!
 * Rung-8 whole-Track manifest, data-pair, CMake, and source-layer sweep engine
 * (`auditors::track::sweep`, leaf baton `0x10`).
 *
 * # Purpose
 * Drives `audit_track_dir_with_options`, `audit_track_dir_with_rules`, `audit_track_dir`,
 * `sweep_track_layers_with`, and `audit_cmake_modules_in_dir` cleanly apart from `track/mod.rs`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-TRCK-0501 | Tryte5 244/0xF4 Rollback]`: Missing required Track manifest or surface.
 * - `[E-TRCK-0502 | Tryte5 251/0xFB TrapParityCrc]`: `track.toml`/`track.frame` or CMake drift.
 * - `[E-TRCK-0503 | Tryte5 249/0xF9 TrapBounds]`: Layer file, header, or data-pair count fault.
 * - `[E-TRCK-0504 | Tryte5 243/0xF3 Halt]`: `track::sweep` static or self-audit halt.
 */                                                                                                                  // | || [O.1] MOD_DOCE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-Dep Downward Import Firewall | Z=0 FIREWALL ]-----------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Imports `track/{types,discovery,pairing,polyglot}`, language auditors, `CheckReport` & `RuleSet`.   | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Leaf `0x10` strictly downward-DAG below `track/mod.rs` with explicit named imports.           | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Named imports confined strictly to `O.2.1`; zero glob imports or upward hub references.             | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Peer Leaves, Language Auditors & DAR Bindings ([MIN/REQ]) ]---------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Std, Track Leaves, Language Auditors & `DIAG_TRCK_SWEEP_*` ] - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
use std::collections::BTreeMap;                                                                                      // | || [O.2] USE_MAP   ||
use std::fs;                                                                                                         // | || [O.2] USE_FS    ||
use std::path::{Path, PathBuf};                                                                                      // | || [O.2] USE_PATH  ||
use super::discovery::{                                                                                              // | || [O.2] USE_DS0   ||
    TRACK_DISCOVERY_SEALED, collect_files_by_ext, collect_files_by_name, dedup_sorted,                               // | || [O.2] USE_DS1   ||
    read_track_item_with_rules,                                                                                      // | || [O.2] USE_DS2   ||
};                                                                                                                   // | || [O.2] USE_DSE   ||
use super::pairing::{                                                                                                // | || [O.2] USE_PR0   ||
    TRACK_PAIRING_SEALED, find_unpaired_data_stems, verify_data_pair_identity,                                       // | || [O.2] USE_PR1   ||
    verify_unique_track_scripture_pairs,                                                                             // | || [O.2] USE_PR2   ||
};                                                                                                                   // | || [O.2] USE_PRE   ||
use super::polyglot::{                                                                                               // | || [O.2] USE_PL0   ||
    TRACK_POLYGLOT_SEALED, sweep_cpp_header_with_includes, sweep_polyglot_header_with_includes,                      // | || [O.2] USE_PL1   ||
};                                                                                                                   // | || [O.2] USE_PLE   ||
use super::types::{CODE_LAYER_DIRS, TRACK_TYPES_SEALED, TrackLeafStatus};                                            // | || [O.2] USE_TY    ||
use crate::auditors::languages::omnicode::frame::audit_frame_with_pair_with_rules;                                   // | || [O.2] USE_FRM   ||
use crate::auditors::languages::omnicode::omni_tape::audit_omni_tape_content_with_rules;                             // | || [O.2] USE_OMT   ||
use crate::auditors::languages::omnicode::slate::audit_slate_with_pair_with_rules;                                   // | || [O.2] USE_SLT   ||
use crate::auditors::languages::omnicode::tablet::audit_tablet_with_pair_with_rules;                                 // | || [O.2] USE_TAB   ||
use crate::auditors::languages::traditional::adoc::audit_adoc_content_with_rules;                                    // | || [O.2] USE_ADO   ||
use crate::auditors::languages::traditional::asm::audit_asm_content_scoped_with_tools;                               // | || [O.2] USE_ASM   ||
use crate::auditors::languages::traditional::c::audit_c_content_with_rules;                                          // | || [O.2] USE_CSRC  ||
use crate::auditors::languages::traditional::cmake::{                                                                // | || [O.2] USE_CM0   ||
    audit_cmake_content_with_rules, audit_cmake_registry_parity,                                                     // | || [O.2] USE_CM1   ||
};                                                                                                                   // | || [O.2] USE_CME   ||
use crate::auditors::languages::traditional::go::{                                                                   // | || [O.2] USE_GO0   ||
    audit_go_content_with_rules, audit_go_mod_content_with_rules,                                                    // | || [O.2] USE_GO1   ||
};                                                                                                                   // | || [O.2] USE_GOE   ||
use crate::auditors::languages::traditional::json::audit_json_content_with_rules;                                    // | || [O.2] USE_JSN   ||
use crate::auditors::languages::traditional::ld::audit_ld_content_with_rules;                                        // | || [O.2] USE_LD    ||
use crate::auditors::languages::traditional::modelfile::audit_modelfile_content_with_rules;                          // | || [O.2] USE_MF    ||
use crate::auditors::languages::traditional::rust::audit_rust_content_with_rules;                                    // | || [O.2] USE_RS    ||
use crate::auditors::languages::traditional::shell::audit_shell_content_with_rules;                                  // | || [O.2] USE_SHL   ||
use crate::auditors::languages::traditional::systemd::audit_systemd_content_with_rules;                              // | || [O.2] USE_SD    ||
use crate::auditors::languages::traditional::toml::audit_toml_content_with_rules;                                    // | || [O.2] USE_TML   ||
use crate::auditors::languages::traditional::yaml::audit_yaml_content_with_rules;                                    // | || [O.2] USE_YML   ||
use crate::core::{CheckReport, ScopeMode};                                                                           // | || [O.2] USE_CORE  ||
pub use crate::error::{                                                                                              // | || [O.2] RE_ER0    ||
    DIAG_TRCK_SWEEP_LAYER_FAULT, DIAG_TRCK_SWEEP_MANIFEST_MISSING, DIAG_TRCK_SWEEP_POLICY_PARITY,                    // | || [O.2] RE_ER1    ||
    DIAG_TRCK_SWEEP_SELF_AUDIT_HALT,                                                                                 // | || [O.2] RE_ER2    ||
};                                                                                                                   // | || [O.2] RE_ERE    ||
use crate::rules::{RuleSet, TrackPolicy, parse_track_policy_frame, parse_track_policy_toml};                       // ==| || [O.2] USE_RULE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Leaf Revision & Baton Bitmask Pins | Z=0 PINS ]----------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks `TRACK_SWEEP_REV = 5` and intra-folder leaf baton bit `0x10`.                                 | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Coordinates Leaf `0x10` cleanly inside `auditors::track`'s 5-leaf `0x1F` convergence mask.          | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Compile-time `pub const` pins verified statically in Block 4 `A.1`.                                 | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Sweep Revision & Baton Bit ([MIN/REQ]) ]----------------------------------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Immutable Sweep Leaf Constants ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
/**
 * Interface revision pin for `auditors::track::sweep` (`Rev 5`).
 *
 * # Value & Invariants
 * - Fixed at `5u32`; asserted at compile time in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-TRCK-0504 | Tryte5 243/0xF3 Halt]`: Revision drift halts baton release.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const TRACK_SWEEP_REV: u32 = 5;                                                                                // ==| || [PIN] REV=5     ||
/**
 * Intra-folder child baton bit owned by `auditors::track::sweep` (`0x10`).
 *
 * # Value & Invariants
 * - Fixed at `0x10u32`; bitwise-disjoint from sibling `track/` leaves (`0x01..0x08`).
 *
 * # Diagnostic & DAR Codes
 * - `[W-TRCK-0603 | Tryte5 245/0xF5 Await]`: Missing bit yields partial hub mask.
 */                                                                                                                  // | || [O.3] DOC_BIT   ||
pub const TRACK_SWEEP_BATON_BIT: u32 = 0x10;                                                                       // ==| || [PIN] BIT=10    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: 12B Flight Card & 16B Proof Sheet C-ABI PODs | Z=0 ONTOLOGY ]------------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines 12B `TrackSweepFlightCard` and 16B `TrackSweepProofSheet` stack PODs.                       | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Reports Leaf `0x10` readiness and DAR fault localization without touching disk.                     | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(C)]` zero-padding PODs pinned statically to `12` and `16` bytes in Block 4 `A.1`.           | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Sweep Flight Card & Proof Sheet PODs ([STD]) ]----------------------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: 12B FlightCard & 16B ProofSheet ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Flight Card POD emitted by `track::sweep` `C.1`.
 *
 * # Fields
 * - `rev`, `baton_mask`: interface Rev 5 pin and earned Leaf `0x10` baton (`0` on fault).
 * - `macro_cpi`, `micro_si`, `dar_code`: Double-Rail state and numeric DAR fault ID.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]` POD (`12` bytes, alignment `4`), pinned statically in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * - `dar_code == 0` clean; `501..=504` maps `[E-TRCK-0501..0504]`.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct TrackSweepFlightCard {                                                                                    // | || [O.4] FC_DEF    ||
    /** Interface revision stamped at preflight (`TRACK_SWEEP_REV == 5`). */                                         // | || [O.4] FC_F1     ||
    pub rev: u32,                                                                                                    // | || [POD] REV       ||
    /** Earned leaf baton bit (`0x10` when clear, `0x00` on fault). */                                               // | || [O.4] FC_F2     ||
    pub baton_mask: u32,                                                                                             // | || [POD] BATON     ||
    /** Macro CPI- rail ground clarity (`+1` clear, `-2` tripwire). */                                               // | || [O.4] FC_F3     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /** Micro -SI rail leaf verdict (`+1`, `0`, `-1`, `-2`). */                                                      // | || [O.4] FC_F4     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /** Numeric DAR fault indicator (`0` clean, `501..=504` on fault). */                                            // | || [O.4] FC_F5     ||
    pub dar_code: u16,                                                                                               // | || [POD] DAR       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Proof Sheet POD synthesized by `track::sweep` `A.5`.
 *
 * # Fields
 * - `earned_baton`, `criteria_mask`, `escalation_code`: O(1) baton relay & DAR escalation slot.
 * - `sec1_verify..sec4_emerge`, `validity`, `soundness`, `t4_verdict`, `reserved`: proof lattice.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]` POD (`16` bytes, alignment `4`), pinned statically in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * - Stamps `escalation_code = 504` (`[E-TRCK-0504 | Tryte5 243/0xF3 Halt]`) on audit trip.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct TrackSweepProofSheet {                                                                                    // | || [O.4] PS_DEF    ||
    /** Earned Leaf `0x10` baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`). */                         // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /** Four-bit pass mask across `A.1..A.4` (`0x000F` when all 4 sections hold). */                                 // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /** Zero when clean, else DAR subcode (`501..=504`). */                                                          // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /** Section 1 (`A.1` static calipers) T4 verdict (`+1` or `-2`). */                                              // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /** Section 2 (`A.2` self-audit probe) T4 verdict (`+1` or `-2`). */                                             // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /** Section 3 (`A.3` triad gate) T4 verdict (`+1`, `0`, `-1`, `-2`). */                                          // | || [O.4] PS_F6     ||
    pub sec3_triad: i8,                                                                                              // | || [POD] PS_S3     ||
    /** Section 4 (`A.4` emergent readiness) T4 verdict (`+1`, `0`, `-1`, `-2`). */                                  // | || [O.4] PS_F7     ||
    pub sec4_emerge: i8,                                                                                             // | || [POD] PS_S4     ||
    /** Formal validity (`+1` VALID, `-1` INVALID, `-2` CONFUSED). */                                                // | || [O.4] PS_F8     ||
    pub validity: i8,                                                                                                // | || [POD] PS_VAL    ||
    /** Live soundness (`+1` SOUND, `0` AWAIT, `-1` UNSOUND). */                                                     // | || [O.4] PS_F9     ||
    pub soundness: i8,                                                                                               // | || [POD] PS_SND    ||
    /** Monotone meet (`min`) across `sec1_verify..sec4_emerge`. */                                                  // | || [O.4] PS_F10    ||
    pub t4_verdict: i8,                                                                                              // | || [POD] PS_T4     ||
    /** Explicit zero alignment tail locking exact 16-byte C-ABI size (`0`). */                                      // | || [O.4] PS_F11    ||
    pub reserved: u8,                                                                                                // | || [POD] PS_PAD    ||
}                                                                                                                  // ==| || [POD] END_PS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Wires every language and data inspector together before walking a Track directory.     : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Gathers `discovery`, `pairing`, `polyglot`, and Wing 7B/7C language auditors     : || [O.5] INTERMED  ||
// ||   :   with Rev 5, bit `0x10`, and 12B/16B PODs ahead of Block 3 `audit_track_dir_with_options`.                   : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-8 Leaf `0x10` gated on all 4 peer leaf seals (`0x01..0x08`)        : || [O.5] ENGINE    ||
// ||   :   under `DIAG_TRCK_SWEEP_0501..0504` so `track/mod.rs` remains a pure zero-heap orchestrator hub.             : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | repr_c=true | zero_unsafe=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Whole-Track Sweep & Layer Engine         | [Z:+1] BODY     || [Z:+1] BODY     ||
// || Level 2 Chambers: [B.0] Map | B.1 CMake & Layer Sweepers | B.2 Track Dir Entrypoints & T4 Gate | B.3 WHY & Contract || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Body Index & Track Sweep Map (class=rust_body.lib | B.1..B.2 -> B.3 | BODY --> AUDIT) | Z=0 INDEX ]----+ || [REQ] B.0 INDEX ||
// || | - [B.1] [Square]   [MIN/REQ] Layer Sweepers   : `audit_cmake_modules_in_dir` & `sweep_track_layers_with`.       | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Track Entrypoints: `audit_track_dir_with_options`, `_with_rules`, default & T4.    | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Tri-Aud WHY/Gate : Slimmed Track orchestration boundary + `@body_contract`.        | || [B.0] ITEM_3    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] CMake Module Sweeper & Track Layer/Header Sweeper | Z=0 SWEEP ]-------------------------------+ || [B.1] SWEEP     ||
// || | DOC: WHAT - Audits direct `*.cmake` modules and sweeps `.rs`/`.c`/`.go`/`.omni`/`.tape`/`.h`/`.hpp` layers.     | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps whole-Track layer traversal, 0-byte stub trace skips, and header counts deterministic.        | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Uses `discovery`, `pairing`, `polyglot`, and Wing 7B/7C language auditors over sorted roots.        | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: `audit_cmake_modules_in_dir` & `sweep_track_layers_with` ([MIN/REQ]) ]----------------------------- | || [B.1.1] LAYERS  ||
// || | - - [ Group B.1.1.a: CMake Module Directory Sweeper & Code-Layer Sweeper ] - - - - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
/**
 * Audits all direct `*.cmake` module files inside `dir` in deterministic lexical path order.
 *
 * # Arguments
 * - `dir`: Directory scanned non-recursively for direct `*.cmake` modules.
 * - `rules`: Effective [`RuleSet`] governing CMake validation.
 * - `docs`: Shared Track-wide document buffer receiving `(path, bytes)` entries.
 * - `report`: Mutable [`CheckReport`] recording CMake findings or read errors.
 *
 * # Returns
 * Count (`usize`) of `*.cmake` module files discovered inside `dir` (`0` if missing).
 *
 * # Panics & Invariants
 * Never panics; missing or unreadable directories return `0` cleanly.
 *
 * # Diagnostic & DAR Codes
 * - `[E-TRCK-0502 | Tryte5 251/0xFB TrapParityCrc]`: Failed to read CMake module on disk.
 */                                                                                                                  // | || [B.1] DOC_CMK   ||
pub fn audit_cmake_modules_in_dir(                                                                                   // | || [B.1] FN_CMK0   ||
    dir: &Path, rules: &RuleSet, docs: &mut Vec<(PathBuf, Vec<u8>)>, report: &mut CheckReport,                       // | || [B.1] FN_CMK1   ||
) -> usize {                                                                                                         // | || [B.1] FN_CMK    ||
    let Ok(entries) = fs::read_dir(dir) else { return 0; };                                                          // | || [B.1] CMK_RD    ||
    let mut paths: Vec<PathBuf> = entries                                                                            // | || [B.1] CMK_P0    ||
        .filter_map(Result::ok).map(|ent| ent.path())                                                                // | || [B.1] CMK_P1    ||
        .filter(|p| {                                                                                                // | || [B.1] CMK_P2    ||
            p.is_file() && p.extension().and_then(|s| s.to_str())                                                    // | || [B.1] CMK_P3    ||
                .is_some_and(|e| e.eq_ignore_ascii_case("cmake"))                                                    // | || [B.1] CMK_P4    ||
        })                                                                                                           // | || [B.1] CMK_P5    ||
        .collect();                                                                                                  // | || [B.1] CMK_P6    ||
    paths.sort();                                                                                                    // | || [B.1] CMK_SRT   ||
    let count = paths.len();                                                                                         // | || [B.1] CMK_CNT   ||
    for p in paths {                                                                                                 // | || [B.1] CMK_LP    ||
        match fs::read(&p) {                                                                                         // | || [B.1] CMK_M0    ||
            Ok(bytes) => {                                                                                           // | || [B.1] CMK_OK    ||
                audit_cmake_content_with_rules(&p, &bytes, rules, report);                                           // | || [B.1] CMK_AUD   ||
                docs.push((p, bytes));                                                                               // | || [B.1] CMK_PSH   ||
            }                                                                                                        // | || [B.1] CMK_OKE   ||
            Err(e) => report.push_coded_error(                                                                       // | || [B.1] CMK_E0    ||
                &p, None, DIAG_TRCK_SWEEP_POLICY_PARITY,                                                             // | || [B.1] CMK_E1    ||
                format!("Failed to read CMake module: {e}"),                                                         // | || [B.1] CMK_E2    ||
            ),                                                                                                       // | || [B.1] CMK_EE    ||
        }                                                                                                            // | || [B.1] CMK_ME    ||
    }                                                                                                                // | || [B.1] CMK_LPE   ||
    count                                                                                                          // ==| || [B.1] CMK_RET   ||
}                                                                                                                    // | || [B.1] FN_CMKE   ||
/**
 * Sweeps `.rs`, `.c`/`.cpp`/`.cc`, `.go`/`go.mod`, `.omni`/`.tape`, and `.h`/`.hpp` layers.
 *
 * # Arguments
 * - `track_dir`: Root directory of the target Track being swept.
 * - `policy`: Parsed [`TrackPolicy`] supplying layer roots, header dirs, and expected counts.
 * - `rules`: Effective [`RuleSet`] governing all language auditors and compiler standards.
 * - `run_external_tools`: Enables host `gcc`/`g++` polyglot sweeps when `true`.
 * - `collected_docs`: Shared Track-wide document buffer feeding Scripture uniqueness checks.
 * - `report`: Mutable [`CheckReport`] recording language, pairing, header, and stub diagnostics.
 *
 * # Returns
 * Unit `()`; appends coded diagnostics and traces directly onto `report`.
 *
 * # Panics & Invariants
 * Never panics; skips `0`-byte staged placeholders calmly with `track-stub` traces (`0:AWAIT`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-TRCK-0301 | 0503]`: Unpaired `.omni`/`.tape` stems or `expected_headers` count drift.
 */                                                                                                                  // | || [B.1] DOC_LYR   ||
pub fn sweep_track_layers_with(                                                                                      // | || [B.1] FN_LYR0   ||
    track_dir: &Path, policy: &TrackPolicy, rules: &RuleSet, run_external_tools: bool,                               // | || [B.1] FN_LYR1   ||
    collected_docs: &mut Vec<(PathBuf, Vec<u8>)>, report: &mut CheckReport,                                          // | || [B.1] FN_LYR2   ||
) {                                                                                                                  // | || [B.1] FN_LYR    ||
    let mut scan_roots: Vec<PathBuf> = Vec::new();                                                                   // | || [B.1] LYR_SR0   ||
    if !policy.layers.is_empty() {                                                                                   // | || [B.1] LYR_SR1   ||
        for layer in &policy.layers {                                                                                // | || [B.1] LYR_SR2   ||
            if !policy.data_dirs.iter().any(|d| d == &layer.path) {                                                  // | || [B.1] LYR_SR3   ||
                scan_roots.push(track_dir.join(&layer.path));                                                        // | || [B.1] LYR_SR4   ||
            }                                                                                                        // | || [B.1] LYR_SR5   ||
        }                                                                                                            // | || [B.1] LYR_SR6   ||
    } else {                                                                                                         // | || [B.1] LYR_SR7   ||
        for layer in CODE_LAYER_DIRS { scan_roots.push(track_dir.join(layer)); }                                     // | || [B.1] LYR_SR8   ||
    }                                                                                                                // | || [B.1] LYR_SRE   ||
    dedup_sorted(&mut scan_roots);                                                                                   // | || [B.1] LYR_DD0   ||
    let (mut rs_files, mut c_files, mut go_files) = (Vec::new(), Vec::new(), Vec::new());                            // | || [B.1] LYR_V1    ||
    let (mut go_mod_files, mut omni_files, mut tape_files) = (Vec::new(), Vec::new(), Vec::new());                   // | || [B.1] LYR_V2    ||
    let (mut asm_files, mut ld_files) = (Vec::new(), Vec::new());                                                    // | || [B.1] LYR_V3    ||
    let (mut sh_files, mut json_files, mut unit_files) = (Vec::new(), Vec::new(), Vec::new());                       // | || [B.1] LYR_V4    ||
    let (mut yaml_files, mut modelfile_files) = (Vec::new(), Vec::new());                                            // | || [B.1] LYR_V5    ||
    for dir in &scan_roots {                                                                                         // | || [B.1] LYR_CL0   ||
        collect_files_by_ext(dir, "rs", &mut rs_files);                                                              // | || [B.1] LYR_CL1   ||
        collect_files_by_ext(dir, "c", &mut c_files);                                                                // | || [B.1] LYR_CL2   ||
        collect_files_by_ext(dir, "cpp", &mut c_files);                                                              // | || [B.1] LYR_CL3   ||
        collect_files_by_ext(dir, "cc", &mut c_files);                                                               // | || [B.1] LYR_CL4   ||
        collect_files_by_ext(dir, "go", &mut go_files);                                                              // | || [B.1] LYR_CL5   ||
        collect_files_by_name(dir, "go.mod", &mut go_mod_files);                                                     // | || [B.1] LYR_CL6   ||
        collect_files_by_ext(dir, "omni", &mut omni_files);                                                          // | || [B.1] LYR_CL7   ||
        collect_files_by_ext(dir, "tape", &mut tape_files);                                                          // | || [B.1] LYR_CL8   ||
        collect_files_by_ext(dir, "asm", &mut asm_files);                                                            // | || [B.1] LYR_CL9   ||
        collect_files_by_ext(dir, "nasm", &mut asm_files);                                                           // | || [B.1] LYR_CL10  ||
        collect_files_by_ext(dir, "inc", &mut asm_files);                                                            // | || [B.1] LYR_CL11  ||
        collect_files_by_ext(dir, "s", &mut asm_files);                                                              // | || [B.1] LYR_CL12  ||
        collect_files_by_ext(dir, "S", &mut asm_files);                                                              // | || [B.1] LYR_CL13  ||
        collect_files_by_ext(dir, "ld", &mut ld_files);                                                              // | || [B.1] LYR_CL14  ||
        collect_files_by_ext(dir, "lds", &mut ld_files);                                                             // | || [B.1] LYR_CL15  ||
        collect_files_by_ext(dir, "sh", &mut sh_files);                                                              // | || [B.1] LYR_CL16  ||
        collect_files_by_ext(dir, "json", &mut json_files);                                                          // | || [B.1] LYR_CL17  ||
        collect_files_by_ext(dir, "service", &mut unit_files);                                                       // | || [B.1] LYR_CL18  ||
        collect_files_by_ext(dir, "timer", &mut unit_files);                                                         // | || [B.1] LYR_CL19  ||
        collect_files_by_ext(dir, "socket", &mut unit_files);                                                        // | || [B.1] LYR_CL20  ||
        collect_files_by_ext(dir, "target", &mut unit_files);                                                        // | || [B.1] LYR_CL21  ||
        collect_files_by_ext(dir, "path", &mut unit_files);                                                          // | || [B.1] LYR_CL22  ||
        collect_files_by_ext(dir, "mount", &mut unit_files);                                                         // | || [B.1] LYR_CL23  ||
        collect_files_by_ext(dir, "yaml", &mut yaml_files);                                                          // | || [B.1] LYR_CL24  ||
        collect_files_by_ext(dir, "yml", &mut yaml_files);                                                           // | || [B.1] LYR_CL25  ||
        collect_files_by_ext(dir, "modelfile", &mut modelfile_files);                                                // | || [B.1] LYR_CL26  ||
        collect_files_by_name(dir, "Modelfile", &mut modelfile_files);                                               // | || [B.1] LYR_CL27  ||
    }                                                                                                                // | || [B.1] LYR_CLE   ||
    let root_gomod = track_dir.join("go.mod");                                                                       // | || [B.1] LYR_GM0   ||
    if root_gomod.is_file() { go_mod_files.push(root_gomod); }                                                       // | || [B.1] LYR_GM1   ||
    dedup_sorted(&mut rs_files);                                                                                     // | || [B.1] LYR_D1    ||
    dedup_sorted(&mut c_files);                                                                                      // | || [B.1] LYR_D2    ||
    dedup_sorted(&mut go_files);                                                                                     // | || [B.1] LYR_D3    ||
    dedup_sorted(&mut go_mod_files);                                                                                 // | || [B.1] LYR_D4    ||
    dedup_sorted(&mut omni_files);                                                                                   // | || [B.1] LYR_D5    ||
    dedup_sorted(&mut tape_files);                                                                                   // | || [B.1] LYR_D6    ||
    dedup_sorted(&mut asm_files);                                                                                    // | || [B.1] LYR_D7    ||
    dedup_sorted(&mut ld_files);                                                                                     // | || [B.1] LYR_D8    ||
    dedup_sorted(&mut sh_files);                                                                                     // | || [B.1] LYR_D9    ||
    dedup_sorted(&mut json_files);                                                                                   // | || [B.1] LYR_D10   ||
    dedup_sorted(&mut unit_files);                                                                                   // | || [B.1] LYR_D11   ||
    dedup_sorted(&mut yaml_files);                                                                                   // | || [B.1] LYR_D12   ||
    dedup_sorted(&mut modelfile_files);                                                                              // | || [B.1] LYR_D13   ||
    for p in rs_files {                                                                                              // | || [B.1] LYR_RS0   ||
        if fs::metadata(&p).is_ok_and(|m| m.len() == 0) {                                                            // | || [B.1] LYR_RS1   ||
            report.push_trace("track-stub", &p, "0:AWAIT staged 0-byte placeholder source skipped");                 // | || [B.1] LYR_RS2   ||
            continue;                                                                                                // | || [B.1] LYR_RS3   ||
        }                                                                                                            // | || [B.1] LYR_RS4   ||
        read_track_item_with_rules(                                                                                  // | || [B.1] LYR_RS5A  ||
            &p, rules, collected_docs, report, audit_rust_content_with_rules,                                        // | || [B.1] LYR_RS5B  ||
        );                                                                                                           // | || [B.1] LYR_RS5C  ||
    }                                                                                                                // | || [B.1] LYR_RSE   ||
    for p in c_files {                                                                                               // | || [B.1] LYR_C0    ||
        read_track_item_with_rules(&p, rules, collected_docs, report, audit_c_content_with_rules);                   // | || [B.1] LYR_C1    ||
    }                                                                                                                // | || [B.1] LYR_CE    ||
    for p in go_files {                                                                                              // | || [B.1] LYR_G0    ||
        read_track_item_with_rules(&p, rules, collected_docs, report, audit_go_content_with_rules);                  // | || [B.1] LYR_G1    ||
    }                                                                                                                // | || [B.1] LYR_GE    ||
    for p in go_mod_files {                                                                                          // | || [B.1] LYR_M0    ||
        read_track_item_with_rules(                                                                                  // | || [B.1] LYR_M1A   ||
            &p, rules, collected_docs, report, audit_go_mod_content_with_rules,                                      // | || [B.1] LYR_M1B   ||
        );                                                                                                           // | || [B.1] LYR_M1C   ||
    }                                                                                                                // | || [B.1] LYR_ME    ||
    for p in asm_files {                                                                                             // | || [B.1] LYR_AS0   ||
        if fs::metadata(&p).is_ok_and(|m| m.len() == 0) {                                                            // | || [B.1] LYR_AS1   ||
            report.push_trace(                                                                                       // | || [B.1] LYR_AS2A  ||
                "track-stub", &p, "0:AWAIT staged 0-byte assembly placeholder skipped",                              // | || [B.1] LYR_AS2B  ||
            );                                                                                                       // | || [B.1] LYR_AS2   ||
            continue;                                                                                                // | || [B.1] LYR_AS3   ||
        }                                                                                                            // | || [B.1] LYR_AS4   ||
        match fs::read(&p) {                                                                                         // | || [B.1] LYR_AS5   ||
            Ok(bytes) => {                                                                                           // | || [B.1] LYR_AS6   ||
                audit_asm_content_scoped_with_tools(                                                                 // | || [B.1] LYR_AS7A  ||
                    &p, &bytes, run_external_tools, rules, ScopeMode::Auto, report,                                  // | || [B.1] LYR_AS7B  ||
                );                                                                                                   // | || [B.1] LYR_AS7C  ||
                collected_docs.push((p, bytes));                                                                     // | || [B.1] LYR_AS8   ||
            }                                                                                                        // | || [B.1] LYR_AS9   ||
            Err(e) => report.push_coded_error(                                                                       // | || [B.1] LYR_AS10  ||
                &p, None, DIAG_TRCK_SWEEP_LAYER_FAULT, format!("Failed to read assembly file: {e}"),                 // | || [B.1] LYR_AS11  ||
            ),                                                                                                       // | || [B.1] LYR_AS12  ||
        }                                                                                                            // | || [B.1] LYR_AS13  ||
    }                                                                                                                // | || [B.1] LYR_ASE   ||
    for p in ld_files {                                                                                              // | || [B.1] LYR_LD0   ||
        if fs::metadata(&p).is_ok_and(|m| m.len() == 0) {                                                            // | || [B.1] LYR_LD1   ||
            report.push_trace("track-stub", &p, "0:AWAIT staged 0-byte linker placeholder skipped");                 // | || [B.1] LYR_LD2   ||
            continue;                                                                                                // | || [B.1] LYR_LD3   ||
        }                                                                                                            // | || [B.1] LYR_LD4   ||
        read_track_item_with_rules(&p, rules, collected_docs, report, audit_ld_content_with_rules);                  // | || [B.1] LYR_LD5   ||
    }                                                                                                                // | || [B.1] LYR_LDE   ||
    for p in sh_files {                                                                                              // | || [B.1] LYR_SH0   ||
        if fs::metadata(&p).is_ok_and(|m| m.len() == 0) {                                                            // | || [B.1] LYR_SH1   ||
            report.push_trace("track-stub", &p, "0:AWAIT staged 0-byte shell placeholder skipped");                  // | || [B.1] LYR_SH2   ||
            continue;                                                                                                // | || [B.1] LYR_SH3   ||
        }                                                                                                            // | || [B.1] LYR_SH4   ||
        read_track_item_with_rules(                                                                                  // | || [B.1] LYR_SH5A  ||
            &p, rules, collected_docs, report, audit_shell_content_with_rules,                                       // | || [B.1] LYR_SH5B  ||
        );                                                                                                           // | || [B.1] LYR_SH5C  ||
    }                                                                                                                // | || [B.1] LYR_SHE   ||
    for p in json_files {                                                                                            // | || [B.1] LYR_JS0   ||
        if fs::metadata(&p).is_ok_and(|m| m.len() == 0) {                                                            // | || [B.1] LYR_JS1   ||
            report.push_trace("track-stub", &p, "0:AWAIT staged 0-byte JSON placeholder skipped");                   // | || [B.1] LYR_JS2   ||
            continue;                                                                                                // | || [B.1] LYR_JS3   ||
        }                                                                                                            // | || [B.1] LYR_JS4   ||
        read_track_item_with_rules(                                                                                  // | || [B.1] LYR_JS5A  ||
            &p, rules, collected_docs, report, audit_json_content_with_rules,                                        // | || [B.1] LYR_JS5B  ||
        );                                                                                                           // | || [B.1] LYR_JS5C  ||
    }                                                                                                                // | || [B.1] LYR_JSE   ||
    for p in unit_files {                                                                                            // | || [B.1] LYR_UN0   ||
        if fs::metadata(&p).is_ok_and(|m| m.len() == 0) {                                                            // | || [B.1] LYR_UN1   ||
            report.push_trace("track-stub", &p, "0:AWAIT staged 0-byte unit placeholder skipped");                   // | || [B.1] LYR_UN2   ||
            continue;                                                                                                // | || [B.1] LYR_UN3   ||
        }                                                                                                            // | || [B.1] LYR_UN4   ||
        read_track_item_with_rules(                                                                                  // | || [B.1] LYR_UN5A  ||
            &p, rules, collected_docs, report, audit_systemd_content_with_rules,                                     // | || [B.1] LYR_UN5B  ||
        );                                                                                                           // | || [B.1] LYR_UN5C  ||
    }                                                                                                                // | || [B.1] LYR_UNE   ||
    for p in yaml_files {                                                                                            // | || [B.1] LYR_YM0   ||
        if fs::metadata(&p).is_ok_and(|m| m.len() == 0) {                                                            // | || [B.1] LYR_YM1   ||
            report.push_trace("track-stub", &p, "0:AWAIT staged 0-byte YAML placeholder skipped");                   // | || [B.1] LYR_YM2   ||
            continue;                                                                                                // | || [B.1] LYR_YM3   ||
        }                                                                                                            // | || [B.1] LYR_YM4   ||
        read_track_item_with_rules(                                                                                  // | || [B.1] LYR_YM5A  ||
            &p, rules, collected_docs, report, audit_yaml_content_with_rules,                                        // | || [B.1] LYR_YM5B  ||
        );                                                                                                           // | || [B.1] LYR_YM5C  ||
    }                                                                                                                // | || [B.1] LYR_YME   ||
    for p in modelfile_files {                                                                                       // | || [B.1] LYR_MF0   ||
        if fs::metadata(&p).is_ok_and(|m| m.len() == 0) {                                                            // | || [B.1] LYR_MF1   ||
            report.push_trace(                                                                                       // | || [B.1] LYR_MF2A  ||
                "track-stub", &p, "0:AWAIT staged 0-byte Modelfile placeholder skipped",                             // | || [B.1] LYR_MF2   ||
            );                                                                                                       // | || [B.1] LYR_MF2E  ||
            continue;                                                                                                // | || [B.1] LYR_MF3   ||
        }                                                                                                            // | || [B.1] LYR_MF4   ||
        read_track_item_with_rules(                                                                                  // | || [B.1] LYR_MF5A  ||
            &p, rules, collected_docs, report, audit_modelfile_content_with_rules,                                   // | || [B.1] LYR_MF5B  ||
        );                                                                                                           // | || [B.1] LYR_MF5C  ||
    }                                                                                                                // | || [B.1] LYR_MFE   ||
    let mut omni_stems = Vec::with_capacity(omni_files.len());                                                       // | || [B.1] LYR_OM0   ||
    for p in &omni_files {                                                                                           // | || [B.1] LYR_OM1   ||
        if let Ok(rel) = p.strip_prefix(track_dir) {                                                                 // | || [B.1] LYR_OM2   ||
            omni_stems.push(rel.with_extension("").to_string_lossy().into_owned());                                  // | || [B.1] LYR_OM3   ||
        }                                                                                                            // | || [B.1] LYR_OM4   ||
        read_track_item_with_rules(                                                                                  // | || [B.1] LYR_OM5A  ||
            p, rules, collected_docs, report, audit_omni_tape_content_with_rules,                                    // | || [B.1] LYR_OM5B  ||
        );                                                                                                           // | || [B.1] LYR_OM5C  ||
    }                                                                                                                // | || [B.1] LYR_OME   ||
    let mut tape_stems = Vec::with_capacity(tape_files.len());                                                       // | || [B.1] LYR_TP0   ||
    for p in &tape_files {                                                                                           // | || [B.1] LYR_TP1   ||
        if let Ok(rel) = p.strip_prefix(track_dir) {                                                                 // | || [B.1] LYR_TP2   ||
            tape_stems.push(rel.with_extension("").to_string_lossy().into_owned());                                  // | || [B.1] LYR_TP3   ||
        }                                                                                                            // | || [B.1] LYR_TP4   ||
        read_track_item_with_rules(                                                                                  // | || [B.1] LYR_TP5A  ||
            p, rules, collected_docs, report, audit_omni_tape_content_with_rules,                                    // | || [B.1] LYR_TP5B  ||
        );                                                                                                           // | || [B.1] LYR_TP5C  ||
    }                                                                                                                // | || [B.1] LYR_TPE   ||
    let (missing_tapes, missing_omnis) = find_unpaired_data_stems(&omni_stems, &tape_stems);                         // | || [B.1] LYR_OT0   ||
    for stem in missing_tapes {                                                                                      // | || [B.1] LYR_OT1   ||
        report.push_coded_error(                                                                                     // | || [B.1] LYR_OT2   ||
            track_dir, None, DIAG_TRCK_SWEEP_LAYER_FAULT,                                                            // | || [B.1] LYR_OT3   ||
            format!("OmniCode object '{stem}.omni' missing companion '{stem}.tape'"),                                // | || [B.1] LYR_OT4   ||
        );                                                                                                           // | || [B.1] LYR_OT5   ||
    }                                                                                                                // | || [B.1] LYR_OT6   ||
    for stem in missing_omnis {                                                                                      // | || [B.1] LYR_OT7   ||
        report.push_coded_error(                                                                                     // | || [B.1] LYR_OT8   ||
            track_dir, None, DIAG_TRCK_SWEEP_LAYER_FAULT,                                                            // | || [B.1] LYR_OT9   ||
            format!("OmniCode ribbon '{stem}.tape' missing companion '{stem}.omni'"),                                // | || [B.1] LYR_OT10  ||
        );                                                                                                           // | || [B.1] LYR_OT11  ||
    }                                                                                                                // | || [B.1] LYR_OTE   ||
    let mut header_roots: Vec<PathBuf> = Vec::new();                                                                 // | || [B.1] LYR_HR0   ||
    if policy.has_explicit_header_dirs {                                                                             // | || [B.1] LYR_HR1   ||
        for rel in &policy.header_dirs { header_roots.push(track_dir.join(rel)); }                                   // | || [B.1] LYR_HR2   ||
    } else if !policy.layers.is_empty() {                                                                            // | || [B.1] LYR_HR3   ||
        header_roots = scan_roots;                                                                                   // | || [B.1] LYR_HR4   ||
        let inc_dir = track_dir.join("include");                                                                     // | || [B.1] LYR_HR5   ||
        if inc_dir.is_dir() { header_roots.push(inc_dir); }                                                          // | || [B.1] LYR_HR6   ||
    } else {                                                                                                         // | || [B.1] LYR_HR7   ||
        header_roots.push(track_dir.join("include"));                                                                // | || [B.1] LYR_HR8   ||
        header_roots.push(track_dir.join("bedrock"));                                                                // | || [B.1] LYR_HR9   ||
        header_roots.push(track_dir.join("boot/common"));                                                            // | || [B.1] LYR_HR10  ||
    }                                                                                                                // | || [B.1] LYR_HRE   ||
    dedup_sorted(&mut header_roots);                                                                                 // | || [B.1] LYR_HD0   ||
    if header_roots.is_empty() { return; }                                                                           // | || [B.1] LYR_HD1   ||
    let (mut headers, mut cpp_headers) = (Vec::new(), Vec::new());                                                   // | || [B.1] LYR_HD2   ||
    for dir in &header_roots {                                                                                       // | || [B.1] LYR_HD3   ||
        collect_files_by_ext(dir, "h", &mut headers);                                                                // | || [B.1] LYR_HD4   ||
        collect_files_by_ext(dir, "hpp", &mut cpp_headers);                                                          // | || [B.1] LYR_HD5   ||
    }                                                                                                                // | || [B.1] LYR_HDE   ||
    dedup_sorted(&mut headers);                                                                                      // | || [B.1] LYR_HS1   ||
    dedup_sorted(&mut cpp_headers);                                                                                  // | || [B.1] LYR_HS2   ||
    if policy.expected_headers != 0 {                                                                                // | || [B.1] LYR_EH0   ||
        let live_total = headers.len() + cpp_headers.len();                                                          // | || [B.1] LYR_EH1   ||
        if live_total != policy.expected_headers {                                                                   // | || [B.1] LYR_EH2   ||
            report.push_coded_error(                                                                                 // | || [B.1] LYR_EH3   ||
                track_dir, None, DIAG_TRCK_SWEEP_LAYER_FAULT,                                                        // | || [B.1] LYR_EH4   ||
                format!(                                                                                             // | || [B.1] LYR_EH5A  ||
                    concat!(                                                                                         // | || [B.1] LYR_EH5B  ||
                        "TrackPolicy expected_headers={} disagrees with live disk .h/.hpp count ",                   // | || [B.1] LYR_EH5C  ||
                        "({})",                                                                                      // | || [B.1] LYR_EH5D  ||
                    ),                                                                                               // | || [B.1] LYR_EH5E  ||
                    policy.expected_headers, live_total,                                                             // | || [B.1] LYR_EH5F  ||
                ),                                                                                                   // | || [B.1] LYR_EH5G  ||
            );                                                                                                       // | || [B.1] LYR_EH6   ||
        }                                                                                                            // | || [B.1] LYR_EH7   ||
    }                                                                                                                // | || [B.1] LYR_EHE   ||
    if headers.is_empty() && cpp_headers.is_empty() {                                                                // | || [B.1] LYR_NT0   ||
        report.notes.push(String::from(                                                                              // | || [B.1] LYR_NT1   ||
            "No .h/.hpp headers found under declared header_dirs (C/C++ polyglot sweep ready)",                      // | || [B.1] LYR_NT2   ||
        ));                                                                                                          // | || [B.1] LYR_NT3   ||
    } else {                                                                                                         // | || [B.1] LYR_HL0   ||
        for h in headers {                                                                                           // | || [B.1] LYR_HL1   ||
            if fs::metadata(&h).is_ok_and(|m| m.len() == 0) {                                                        // | || [B.1] LYR_HL2   ||
                report.push_trace(                                                                                   // | || [B.1] LYR_HL3A  ||
                    "track-stub", &h, "0:AWAIT staged 0-byte placeholder header skipped",                            // | || [B.1] LYR_HL3B  ||
                );                                                                                                   // | || [B.1] LYR_HL3C  ||
                continue;                                                                                            // | || [B.1] LYR_HL4   ||
            }                                                                                                        // | || [B.1] LYR_HL5   ||
            read_track_item_with_rules(                                                                              // | || [B.1] LYR_HL6A  ||
                &h, rules, collected_docs, report, audit_c_content_with_rules,                                       // | || [B.1] LYR_HL6B  ||
            );                                                                                                       // | || [B.1] LYR_HL6C  ||
            if run_external_tools {                                                                                  // | || [B.1] LYR_HL7   ||
                sweep_polyglot_header_with_includes(                                                                 // | || [B.1] LYR_HL8   ||
                    &h, &header_roots, &rules.c_standards, &rules.cpp_standards, report,                             // | || [B.1] LYR_HL9   ||
                );                                                                                                   // | || [B.1] LYR_HL10  ||
            }                                                                                                        // | || [B.1] LYR_HL11  ||
        }                                                                                                            // | || [B.1] LYR_HLE   ||
        for hpp in cpp_headers {                                                                                     // | || [B.1] LYR_XL0   ||
            if fs::metadata(&hpp).is_ok_and(|m| m.len() == 0) {                                                      // | || [B.1] LYR_XL1   ||
                report.push_trace(                                                                                   // | || [B.1] LYR_XL2   ||
                    "track-stub", &hpp, "0:AWAIT staged 0-byte placeholder C++ header skipped",                      // | || [B.1] LYR_XL3   ||
                );                                                                                                   // | || [B.1] LYR_XL4   ||
                continue;                                                                                            // | || [B.1] LYR_XL5   ||
            }                                                                                                        // | || [B.1] LYR_XL6   ||
            read_track_item_with_rules(                                                                              // | || [B.1] LYR_XL7   ||
                &hpp, rules, collected_docs, report, audit_c_content_with_rules,                                     // | || [B.1] LYR_XL8   ||
            );                                                                                                       // | || [B.1] LYR_XL9   ||
            if run_external_tools {                                                                                  // | || [B.1] LYR_XL10  ||
                sweep_cpp_header_with_includes(&hpp, &header_roots, &rules.cpp_standards, report);                   // | || [B.1] LYR_XL11  ||
            }                                                                                                        // | || [B.1] LYR_XL12  ||
        }                                                                                                            // | || [B.1] LYR_XLE   ||
    }                                                                                                                // | || [B.1] LYR_NTE   ||
}                                                                                                                    // | || [B.1] FN_LYRE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Whole-Track Directory Audit Entrypoints & Leaf T4 Evaluator | Z=0 TRACK ]-------------------+ || [B.2] TRACK     ||
// || | DOC: WHAT - Runs complete Track sweeps (`track.toml`, `track.frame`, Cargo, CMake, `data/`, layers & seals).    | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Executes the full Track contract once in deterministic order while emitting coded `E-TRCK-05xx`.    | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - `audit_track_dir_with_options` orchestrates root manifests, data pairs, layers, seals & summaries.  | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: `audit_track_dir*` & `eval_track_sweep_status` ([MIN/REQ]) ]--------------------------------------- | || [B.2.1] ENTRY   ||
// || | - - [ Group B.2.1.a: Whole-Track Audit Entrypoints & Pure Leaf `0x10` T4 Gate ] - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
/**
 * Runs data-driven Track verification with optional external compiler/doc tool execution.
 *
 * # Arguments
 * - `track_dir`: Root directory of the target Track (for example `<TRACK 0> : ...`).
 * - `base_rules`: Workspace baseline [`RuleSet`] merged with `<track_dir>/track.toml`.
 * - `run_external_tools`: Enables host `gcc`/`g++`/`asciidoctor` probes when `true`.
 * - `report`: Mutable [`CheckReport`] collecting all Track findings and 5-Block summaries.
 *
 * # Returns
 * Unit `()`; appends coded diagnostics and traces directly onto `report`.
 *
 * # Panics & Invariants
 * Never panics; degrades gracefully to `TrackPolicy::defaults_from` if `track.toml` is missing.
 *
 * # Diagnostic & DAR Codes
 * - `[E-TRCK-0501]`: Missing required Track manifest or declared surface.
 * - `[E-TRCK-0502]`: `track.toml`/`track.frame` parity or CMake count drift.
 * - `[E-TRCK-0503]`: Unpaired `data/` stems, `expected_schema_pairs`, or layer faults.
 */                                                                                                                  // | || [B.2] DOC_ATO   ||
pub fn audit_track_dir_with_options(                                                                                 // | || [B.2] FN_ATO0   ||
    track_dir: &Path, base_rules: &RuleSet, run_external_tools: bool, report: &mut CheckReport,                      // | || [B.2] FN_ATO1   ||
) {                                                                                                                  // | || [B.2] FN_ATO    ||
    let track_toml = track_dir.join("track.toml");                                                                   // | || [B.2] ATO_TT    ||
    let mut root_docs: Vec<(PathBuf, Vec<u8>)> = Vec::new();                                                         // | || [B.2] ATO_RD    ||
    let policy = match fs::read(&track_toml) {                                                                       // | || [B.2] ATO_P0    ||
        Ok(bytes) => {                                                                                               // | || [B.2] ATO_P1    ||
            audit_toml_content_with_rules(&track_toml, &bytes, base_rules, report);                                  // | || [B.2] ATO_P2    ||
            let parsed = match parse_track_policy_toml(&bytes, base_rules) {                                         // | || [B.2] ATO_P3    ||
                Ok(p) => {                                                                                           // | || [B.2] ATO_P4    ||
                    report.push_trace(                                                                               // | || [B.2] ATO_P5    ||
                        "policy", &track_toml,                                                                       // | || [B.2] ATO_P6    ||
                        format!("track={} layers={} data_dirs={} max_cols={}",                                       // | || [B.2] ATO_P7    ||
                            p.track_id, p.layers.len(), p.data_dirs.len(), p.max_line_cols),                         // | || [B.2] ATO_P8    ||
                    );                                                                                               // | || [B.2] ATO_P9    ||
                    p                                                                                                // | || [B.2] ATO_P10   ||
                }                                                                                                    // | || [B.2] ATO_P11   ||
                Err(e) => {                                                                                          // | || [B.2] ATO_P12   ||
                    report.push_coded_error(                                                                         // | || [B.2] ATO_P13   ||
                        &track_toml, None, DIAG_TRCK_SWEEP_POLICY_PARITY,                                            // | || [B.2] ATO_P14   ||
                        format!("TrackPolicy parse failed: {e}"),                                                    // | || [B.2] ATO_P15   ||
                    );                                                                                               // | || [B.2] ATO_P16   ||
                    TrackPolicy::defaults_from(base_rules)                                                           // | || [B.2] ATO_P17   ||
                }                                                                                                    // | || [B.2] ATO_P18   ||
            };                                                                                                       // | || [B.2] ATO_P19   ||
            root_docs.push((track_toml.clone(), bytes));                                                             // | || [B.2] ATO_P20   ||
            parsed                                                                                                   // | || [B.2] ATO_P21   ||
        }                                                                                                            // | || [B.2] ATO_P22   ||
        Err(e) => {                                                                                                  // | || [B.2] ATO_P23   ||
            report.push_coded_error(                                                                                 // | || [B.2] ATO_P24   ||
                &track_toml, None, DIAG_TRCK_SWEEP_MANIFEST_MISSING,                                                 // | || [B.2] ATO_P25   ||
                format!("Missing required Track file: {e}"),                                                         // | || [B.2] ATO_P26   ||
            );                                                                                                       // | || [B.2] ATO_P27   ||
            TrackPolicy::defaults_from(base_rules)                                                                   // | || [B.2] ATO_P28   ||
        }                                                                                                            // | || [B.2] ATO_P29   ||
    };                                                                                                               // | || [B.2] ATO_PE    ||
    let eff_rules = policy.effective_ruleset(base_rules);                                                            // | || [B.2] ATO_ER    ||
    for surf in &policy.required_surfaces {                                                                          // | || [B.2] ATO_SF0   ||
        if !track_dir.join(surf).exists() {                                                                          // | || [B.2] ATO_SF1   ||
            report.push_coded_error(                                                                                 // | || [B.2] ATO_SF2   ||
                track_dir, None, DIAG_TRCK_SWEEP_MANIFEST_MISSING,                                                   // | || [B.2] ATO_SF3   ||
                format!("TrackPolicy required surface '{surf}' missing on disk"),                                    // | || [B.2] ATO_SF4   ||
            );                                                                                                       // | || [B.2] ATO_SF5   ||
        }                                                                                                            // | || [B.2] ATO_SF6   ||
    }                                                                                                                // | || [B.2] ATO_SFE   ||
    let track_frame = track_dir.join("track.frame");                                                                 // | || [B.2] ATO_FR0   ||
    if track_frame.is_file() {                                                                                       // | || [B.2] ATO_FR1   ||
        match fs::read(&track_frame) {                                                                               // | || [B.2] ATO_FR2   ||
            Ok(bytes) => {                                                                                           // | || [B.2] ATO_FR3   ||
                audit_frame_with_pair_with_rules(&track_frame, &bytes, &eff_rules, report);                          // | || [B.2] ATO_FR4   ||
                match parse_track_policy_frame(&bytes, base_rules) {                                                 // | || [B.2] ATO_FR5   ||
                    Ok(frame_pol) if frame_pol == policy => report.push_trace(                                       // | || [B.2] ATO_FR6   ||
                        "policy-pair", &track_frame,                                                                 // | || [B.2] ATO_FR7   ||
                        format!("track.toml == track.frame (track={} layers={})",                                    // | || [B.2] ATO_FR8   ||
                            policy.track_id, policy.layers.len()),                                                   // | || [B.2] ATO_FR9   ||
                    ),                                                                                               // | || [B.2] ATO_FR10  ||
                    Ok(_) => report.push_coded_error(                                                                // | || [B.2] ATO_FR11  ||
                        &track_frame, None, DIAG_TRCK_SWEEP_POLICY_PARITY,                                           // | || [B.2] ATO_FR12  ||
                        "Policy parity mismatch: track.frame contract diverges from track.toml",                     // | || [B.2] ATO_FR13  ||
                    ),                                                                                               // | || [B.2] ATO_FR14  ||
                    Err(e) => report.push_coded_error(                                                               // | || [B.2] ATO_FR15  ||
                        &track_frame, None, DIAG_TRCK_SWEEP_POLICY_PARITY,                                           // | || [B.2] ATO_FR16  ||
                        format!("TrackPolicy .frame parse failed: {e}"),                                             // | || [B.2] ATO_FR17  ||
                    ),                                                                                               // | || [B.2] ATO_FR18  ||
                }                                                                                                    // | || [B.2] ATO_FR19  ||
                root_docs.push((track_frame, bytes));                                                                // | || [B.2] ATO_FR20  ||
            }                                                                                                        // | || [B.2] ATO_FR21  ||
            Err(e) => report.push_coded_error(                                                                       // | || [B.2] ATO_FR22  ||
                &track_frame, None, DIAG_TRCK_SWEEP_MANIFEST_MISSING,                                                // | || [B.2] ATO_FR23  ||
                format!("Failed to read Track frame: {e}"),                                                          // | || [B.2] ATO_FR24  ||
            ),                                                                                                       // | || [B.2] ATO_FR25  ||
        }                                                                                                            // | || [B.2] ATO_FR26  ||
    }                                                                                                                // | || [B.2] ATO_FRE   ||
    let cargo_toml = track_dir.join(&policy.cargo_manifest);                                                         // | || [B.2] ATO_CG0   ||
    let track_adoc = track_dir.join(&policy.primary_doc);                                                            // | || [B.2] ATO_AD0   ||
    match fs::read(&cargo_toml) {                                                                                    // | || [B.2] ATO_CG1   ||
        Ok(bytes) => {                                                                                               // | || [B.2] ATO_CG2   ||
            audit_toml_content_with_rules(&cargo_toml, &bytes, &eff_rules, report);                                  // | || [B.2] ATO_CG3   ||
            root_docs.push((cargo_toml.clone(), bytes));                                                             // | || [B.2] ATO_CG4   ||
        }                                                                                                            // | || [B.2] ATO_CG5   ||
        Err(e) => report.push_coded_error(                                                                           // | || [B.2] ATO_CG6   ||
            &cargo_toml, None, DIAG_TRCK_SWEEP_MANIFEST_MISSING,                                                     // | || [B.2] ATO_CG7   ||
            format!("Missing required Track Cargo manifest: {e}"),                                                   // | || [B.2] ATO_CG8   ||
        ),                                                                                                           // | || [B.2] ATO_CGE   ||
    }                                                                                                                // | || [B.2] ATO_CGX   ||
    let track_cmake = track_dir.join("CMakeLists.txt");                                                              // | || [B.2] ATO_CM0A  ||
    let cmake_path = if track_cmake.is_file() {                                                                      // | || [B.2] ATO_CM0B  ||
        track_cmake                                                                                                  // | || [B.2] ATO_CM0C  ||
    } else {                                                                                                         // | || [B.2] ATO_CM0D  ||
        cargo_toml.with_file_name("CMakeLists.txt")                                                                  // | || [B.2] ATO_CM0E  ||
    };                                                                                                               // | || [B.2] ATO_CM0   ||
    if cmake_path.is_file() {                                                                                        // | || [B.2] ATO_CM1   ||
        match fs::read(&cmake_path) {                                                                                // | || [B.2] ATO_CM2   ||
            Ok(bytes) => {                                                                                           // | || [B.2] ATO_CM3   ||
                audit_cmake_content_with_rules(&cmake_path, &bytes, &eff_rules, report);                             // | || [B.2] ATO_CM4   ||
                root_docs.push((cmake_path.clone(), bytes));                                                         // | || [B.2] ATO_CM5   ||
            }                                                                                                        // | || [B.2] ATO_CM6   ||
            Err(e) => report.push_coded_error(                                                                       // | || [B.2] ATO_CM7   ||
                &cmake_path, None, DIAG_TRCK_SWEEP_POLICY_PARITY,                                                    // | || [B.2] ATO_CM8   ||
                format!("Failed to read Track CMakeLists.txt: {e}"),                                                 // | || [B.2] ATO_CM9   ||
            ),                                                                                                       // | || [B.2] ATO_CM10  ||
        }                                                                                                            // | || [B.2] ATO_CM11  ||
        audit_cmake_modules_in_dir(&track_dir.join("cmake"), &eff_rules, &mut root_docs, report);                    // | || [B.2] ATO_CM12  ||
        if let Some(ws_root) = track_dir.parent() {                                                                  // | || [B.2] ATO_WS0   ||
            let shared_cmake = ws_root.join("cmake");                                                                // | || [B.2] ATO_WS1   ||
            let reg_toml = shared_cmake.join("registry.toml");                                                       // | || [B.2] ATO_WS2   ||
            if reg_toml.is_file() {                                                                                  // | || [B.2] ATO_WS3   ||
                match fs::read(&reg_toml) {                                                                          // | || [B.2] ATO_WS4   ||
                    Ok(bytes) => {                                                                                   // | || [B.2] ATO_WS5   ||
                        audit_toml_content_with_rules(&reg_toml, &bytes, &eff_rules, report);                        // | || [B.2] ATO_WS6   ||
                        root_docs.push((reg_toml, bytes));                                                           // | || [B.2] ATO_WS7   ||
                    }                                                                                                // | || [B.2] ATO_WS8   ||
                    Err(e) => report.push_coded_error(                                                               // | || [B.2] ATO_WS9   ||
                        &reg_toml, None, DIAG_TRCK_SWEEP_POLICY_PARITY,                                              // | || [B.2] ATO_WS10  ||
                        format!("Failed to read shared cmake/registry.toml: {e}"),                                   // | || [B.2] ATO_WS11  ||
                    ),                                                                                               // | || [B.2] ATO_WS12  ||
                }                                                                                                    // | || [B.2] ATO_WS13  ||
            }                                                                                                        // | || [B.2] ATO_WS14  ||
            let reg_frame = shared_cmake.join("registry.frame");                                                     // | || [B.2] ATO_WS15  ||
            if reg_frame.is_file() {                                                                                 // | || [B.2] ATO_WS16  ||
                match fs::read(&reg_frame) {                                                                         // | || [B.2] ATO_WS17  ||
                    Ok(bytes) => {                                                                                   // | || [B.2] ATO_WS18  ||
                        audit_frame_with_pair_with_rules(&reg_frame, &bytes, &eff_rules, report);                    // | || [B.2] ATO_WS19  ||
                        root_docs.push((reg_frame, bytes));                                                          // | || [B.2] ATO_WS20  ||
                    }                                                                                                // | || [B.2] ATO_WS21  ||
                    Err(e) => report.push_coded_error(                                                               // | || [B.2] ATO_WS22  ||
                        &reg_frame, None, DIAG_TRCK_SWEEP_POLICY_PARITY,                                             // | || [B.2] ATO_WS23  ||
                        format!("Failed to read shared cmake/registry.frame: {e}"),                                  // | || [B.2] ATO_WS24  ||
                    ),                                                                                               // | || [B.2] ATO_WS25  ||
                }                                                                                                    // | || [B.2] ATO_WS26  ||
            }                                                                                                        // | || [B.2] ATO_WS27  ||
            let mut cmake_mod_count =                                                                                // | || [B.2] ATO_WS28  ||
                audit_cmake_modules_in_dir(&shared_cmake, &eff_rules, &mut root_docs, report);                       // | || [B.2] ATO_WS29  ||
            if !policy.track_id.is_empty() {                                                                         // | || [B.2] ATO_WS30  ||
                cmake_mod_count += audit_cmake_modules_in_dir(                                                       // | || [B.2] ATO_WS31  ||
                    &shared_cmake.join(&policy.track_id), &eff_rules, &mut root_docs, report,                        // | || [B.2] ATO_WS32  ||
                );                                                                                                   // | || [B.2] ATO_WS33  ||
            }                                                                                                        // | || [B.2] ATO_WS34  ||
            let exp_cmk = policy.expected_cmake_modules;                                                             // | || [B.2] ATO_WS35A ||
            if exp_cmk != 0 && cmake_mod_count != exp_cmk {                                                          // | || [B.2] ATO_WS35B ||
                report.push_coded_error(                                                                             // | || [B.2] ATO_WS36  ||
                    &shared_cmake, None, DIAG_TRCK_SWEEP_POLICY_PARITY,                                              // | || [B.2] ATO_WS37  ||
                    format!(                                                                                         // | || [B.2] ATO_WS38A ||
                        concat!(                                                                                     // | || [B.2] ATO_WS38B ||
                            "TrackPolicy expected_cmake_modules={} disagrees with live disk ",                       // | || [B.2] ATO_WS38C ||
                            ".cmake count ({})",                                                                     // | || [B.2] ATO_WS38D ||
                        ),                                                                                           // | || [B.2] ATO_WS38E ||
                        exp_cmk, cmake_mod_count,                                                                    // | || [B.2] ATO_WS38F ||
                    ),                                                                                               // | || [B.2] ATO_WS38G ||
                );                                                                                                   // | || [B.2] ATO_WS39  ||
            }                                                                                                        // | || [B.2] ATO_WS40  ||
            audit_cmake_registry_parity(&shared_cmake, &policy.track_id, report);                                    // | || [B.2] ATO_WS41  ||
        }                                                                                                            // | || [B.2] ATO_WSE   ||
    }                                                                                                                // | || [B.2] ATO_CME   ||
    for (slate_name, kind_label, base_ref) in [                                                                      // | || [B.2] ATO_SL0A  ||
        ("cargo.slate", "Cargo", &cargo_toml), ("cmake.slate", "CMake", &cmake_path),                                // | || [B.2] ATO_SL0B  ||
    ] {                                                                                                              // | || [B.2] ATO_SL0   ||
        let slate_path = base_ref.with_file_name(slate_name);                                                        // | || [B.2] ATO_SL1   ||
        if slate_path.is_file() {                                                                                    // | || [B.2] ATO_SL2   ||
            match fs::read(&slate_path) {                                                                            // | || [B.2] ATO_SL3   ||
                Ok(bytes) => {                                                                                       // | || [B.2] ATO_SL4   ||
                    audit_slate_with_pair_with_rules(&slate_path, &bytes, &eff_rules, report);                       // | || [B.2] ATO_SL5   ||
                    root_docs.push((slate_path, bytes));                                                             // | || [B.2] ATO_SL6   ||
                }                                                                                                    // | || [B.2] ATO_SL7   ||
                Err(e) => report.push_coded_error(                                                                   // | || [B.2] ATO_SL8   ||
                    &slate_path, None, DIAG_TRCK_SWEEP_MANIFEST_MISSING,                                             // | || [B.2] ATO_SL9   ||
                    format!("Failed to read Track {kind_label} slate: {e}"),                                         // | || [B.2] ATO_SL10  ||
                ),                                                                                                   // | || [B.2] ATO_SL11  ||
            }                                                                                                        // | || [B.2] ATO_SL12  ||
        }                                                                                                            // | || [B.2] ATO_SL13  ||
    }                                                                                                                // | || [B.2] ATO_SLE   ||
    match fs::read(&track_adoc) {                                                                                    // | || [B.2] ATO_AD1   ||
        Ok(bytes) => {                                                                                               // | || [B.2] ATO_AD2   ||
            audit_adoc_content_with_rules(                                                                           // | || [B.2] ATO_AD3A  ||
                &track_adoc, &bytes, run_external_tools, &eff_rules, report,                                         // | || [B.2] ATO_AD3B  ||
            );                                                                                                       // | || [B.2] ATO_AD3C  ||
            root_docs.push((track_adoc, bytes));                                                                     // | || [B.2] ATO_AD4   ||
        }                                                                                                            // | || [B.2] ATO_AD5   ||
        Err(e) => report.push_coded_error(                                                                           // | || [B.2] ATO_AD6   ||
            &track_adoc, None, DIAG_TRCK_SWEEP_MANIFEST_MISSING,                                                     // | || [B.2] ATO_AD7   ||
            format!("Missing required Track primary manual: {e}"),                                                   // | || [B.2] ATO_AD8   ||
        ),                                                                                                           // | || [B.2] ATO_ADE   ||
    }                                                                                                                // | || [B.2] ATO_ADX   ||
    let mut total_data_pairs = 0usize;                                                                               // | || [B.2] ATO_DP0   ||
    for rel_data in &policy.data_dirs {                                                                              // | || [B.2] ATO_DP1   ||
        let data_dir = track_dir.join(rel_data);                                                                     // | || [B.2] ATO_DP2   ||
        if !data_dir.is_dir() { continue; }                                                                          // | || [B.2] ATO_DP3   ||
        let (mut tomls, mut tablets) = (Vec::new(), Vec::new());                                                     // | || [B.2] ATO_DP4   ||
        collect_files_by_ext(&data_dir, "toml", &mut tomls);                                                         // | || [B.2] ATO_DP5   ||
        collect_files_by_ext(&data_dir, "tablet", &mut tablets);                                                     // | || [B.2] ATO_DP6   ||
        let mut toml_stems = Vec::with_capacity(tomls.len());                                                        // | || [B.2] ATO_TL0   ||
        let mut toml_cache: BTreeMap<String, Vec<u8>> = BTreeMap::new();                                             // | || [B.2] ATO_TL1   ||
        for p in &tomls {                                                                                            // | || [B.2] ATO_TL2   ||
            let stem = p.strip_prefix(&data_dir).ok()                                                                // | || [B.2] ATO_TL3   ||
                .map(|rel| rel.with_extension("").to_string_lossy().into_owned());                                   // | || [B.2] ATO_TL4   ||
            if let Some(ref s) = stem { toml_stems.push(s.clone()); }                                                // | || [B.2] ATO_TL5   ||
            match fs::read(p) {                                                                                      // | || [B.2] ATO_TL6   ||
                Ok(bytes) => {                                                                                       // | || [B.2] ATO_TL7   ||
                    audit_toml_content_with_rules(p, &bytes, &eff_rules, report);                                    // | || [B.2] ATO_TL8   ||
                    root_docs.push((p.clone(), bytes.clone()));                                                      // | || [B.2] ATO_TL9   ||
                    if let Some(s) = stem { toml_cache.insert(s, bytes); }                                           // | || [B.2] ATO_TL10  ||
                }                                                                                                    // | || [B.2] ATO_TL11  ||
                Err(e) => report.push_coded_error(                                                                   // | || [B.2] ATO_TL12  ||
                    p, None, DIAG_TRCK_SWEEP_LAYER_FAULT, format!("Failed to read data toml: {e}"),                  // | || [B.2] ATO_TL13  ||
                ),                                                                                                   // | || [B.2] ATO_TL14  ||
            }                                                                                                        // | || [B.2] ATO_TL15  ||
        }                                                                                                            // | || [B.2] ATO_TLE   ||
        let mut tablet_stems = Vec::with_capacity(tablets.len());                                                    // | || [B.2] ATO_TB0   ||
        let mut tablet_cache: BTreeMap<String, Vec<u8>> = BTreeMap::new();                                           // | || [B.2] ATO_TB1   ||
        for p in &tablets {                                                                                          // | || [B.2] ATO_TB2   ||
            let stem = p.strip_prefix(&data_dir).ok()                                                                // | || [B.2] ATO_TB3   ||
                .map(|rel| rel.with_extension("").to_string_lossy().into_owned());                                   // | || [B.2] ATO_TB4   ||
            if let Some(ref s) = stem { tablet_stems.push(s.clone()); }                                              // | || [B.2] ATO_TB5   ||
            match fs::read(p) {                                                                                      // | || [B.2] ATO_TB6   ||
                Ok(bytes) => {                                                                                       // | || [B.2] ATO_TB7   ||
                    audit_tablet_with_pair_with_rules(p, &bytes, &eff_rules, report);                                // | || [B.2] ATO_TB8   ||
                    root_docs.push((p.clone(), bytes.clone()));                                                      // | || [B.2] ATO_TB9   ||
                    if let Some(s) = stem { tablet_cache.insert(s, bytes); }                                         // | || [B.2] ATO_TB10  ||
                }                                                                                                    // | || [B.2] ATO_TB11  ||
                Err(e) => report.push_coded_error(                                                                   // | || [B.2] ATO_TB12  ||
                    p, None, DIAG_TRCK_SWEEP_LAYER_FAULT,                                                            // | || [B.2] ATO_TB13A ||
                    format!("Failed to read data tablet: {e}"),                                                      // | || [B.2] ATO_TB13B ||
                ),                                                                                                   // | || [B.2] ATO_TB14  ||
            }                                                                                                        // | || [B.2] ATO_TB15  ||
        }                                                                                                            // | || [B.2] ATO_TBE   ||
        let (missing_tablets, missing_tomls) = find_unpaired_data_stems(&toml_stems, &tablet_stems);                 // | || [B.2] ATO_UP0   ||
        for stem in missing_tablets {                                                                                // | || [B.2] ATO_UP1   ||
            report.push_coded_error(                                                                                 // | || [B.2] ATO_UP2   ||
                &data_dir, None, DIAG_TRCK_SWEEP_LAYER_FAULT,                                                        // | || [B.2] ATO_UP3   ||
                format!("Data contract '{stem}.toml' missing companion '{stem}.tablet'"),                            // | || [B.2] ATO_UP4   ||
            );                                                                                                       // | || [B.2] ATO_UP5   ||
        }                                                                                                            // | || [B.2] ATO_UP6   ||
        for stem in missing_tomls {                                                                                  // | || [B.2] ATO_UP7   ||
            report.push_coded_error(                                                                                 // | || [B.2] ATO_UP8   ||
                &data_dir, None, DIAG_TRCK_SWEEP_LAYER_FAULT,                                                        // | || [B.2] ATO_UP9   ||
                format!("Data schema '{stem}.tablet' missing companion '{stem}.toml'"),                              // | || [B.2] ATO_UP10  ||
            );                                                                                                       // | || [B.2] ATO_UP11  ||
        }                                                                                                            // | || [B.2] ATO_UPE   ||
        total_data_pairs += toml_cache.keys().filter(|k| tablet_cache.contains_key(*k)).count();                     // | || [B.2] ATO_CNT   ||
        if eff_rules.enforce_pair_identity_parity {                                                                  // | || [B.2] ATO_IP0   ||
            for (stem, toml_bytes) in &toml_cache {                                                                  // | || [B.2] ATO_IP1   ||
                if let Some(tab_bytes) = tablet_cache.get(stem) {                                                    // | || [B.2] ATO_IP2   ||
                    verify_data_pair_identity(&data_dir, stem, toml_bytes, tab_bytes, report);                       // | || [B.2] ATO_IP3   ||
                }                                                                                                    // | || [B.2] ATO_IP4   ||
            }                                                                                                        // | || [B.2] ATO_IP5   ||
        }                                                                                                            // | || [B.2] ATO_IPE   ||
    }                                                                                                                // | || [B.2] ATO_DPE   ||
    if policy.expected_schema_pairs != 0 && total_data_pairs != policy.expected_schema_pairs {                       // | || [B.2] ATO_SP0   ||
        report.push_coded_error(                                                                                     // | || [B.2] ATO_SP1   ||
            track_dir, None, DIAG_TRCK_SWEEP_LAYER_FAULT,                                                            // | || [B.2] ATO_SP2   ||
            format!(                                                                                                 // | || [B.2] ATO_SP3A  ||
                concat!(                                                                                             // | || [B.2] ATO_SP3B  ||
                    "TrackPolicy expected_schema_pairs={} disagrees with live disk data/ pairs ",                    // | || [B.2] ATO_SP3C  ||
                    "({})",                                                                                          // | || [B.2] ATO_SP3D  ||
                ),                                                                                                   // | || [B.2] ATO_SP3E  ||
                policy.expected_schema_pairs, total_data_pairs,                                                      // | || [B.2] ATO_SP3F  ||
            ),                                                                                                       // | || [B.2] ATO_SP3G  ||
        );                                                                                                           // | || [B.2] ATO_SP4   ||
    }                                                                                                                // | || [B.2] ATO_SPE   ||
    sweep_track_layers_with(                                                                                         // | || [B.2] ATO_SW0   ||
        track_dir, &policy, &eff_rules, run_external_tools, &mut root_docs, report,                                  // | || [B.2] ATO_SW1   ||
    );                                                                                                               // | || [B.2] ATO_SWE   ||
    verify_unique_track_scripture_pairs(&root_docs, &eff_rules, report);                                             // | || [B.2] ATO_UNQ   ||
    report.push_trace(                                                                                               // | || [B.2] ATO_S1A   ||
        "meta-summary", track_dir,                                                                                   // | || [B.2] ATO_S1B   ||
        format!("standard={} outdated={} misaligned={}",                                                             // | || [B.2] ATO_S1C   ||
            report.metadata_standard, report.metadata_outdated, report.metadata_misaligned),                         // | || [B.2] ATO_S1D   ||
    );                                                                                                               // | || [B.2] ATO_S1E   ||
    report.push_trace(                                                                                               // | || [B.2] ATO_S2A   ||
        "open-summary", track_dir,                                                                                   // | || [B.2] ATO_S2B   ||
        format!("standard={} outdated={} misaligned={}",                                                             // | || [B.2] ATO_S2C   ||
            report.opening_standard, report.opening_outdated, report.opening_misaligned),                            // | || [B.2] ATO_S2D   ||
    );                                                                                                               // | || [B.2] ATO_S2E   ||
    report.push_trace(                                                                                               // | || [B.2] ATO_S3A   ||
        "body-summary", track_dir,                                                                                   // | || [B.2] ATO_S3B   ||
        format!("standard={} minimal={} outdated={} misaligned={}",                                                  // | || [B.2] ATO_S3C   ||
            report.body_standard, report.body_minimal,                                                               // | || [B.2] ATO_S3D1  ||
            report.body_outdated, report.body_misaligned),                                                           // | || [B.2] ATO_S3D2  ||
    );                                                                                                               // | || [B.2] ATO_S3E   ||
    report.push_trace(                                                                                               // | || [B.2] ATO_S4A   ||
        "audit-summary", track_dir,                                                                                  // | || [B.2] ATO_S4B   ||
        format!("standard={} minimal={} outdated={} misaligned={}",                                                  // | || [B.2] ATO_S4C   ||
            report.audit_standard, report.audit_minimal,                                                             // | || [B.2] ATO_S4D1  ||
            report.audit_outdated, report.audit_misaligned),                                                         // | || [B.2] ATO_S4D2  ||
    );                                                                                                               // | || [B.2] ATO_S4E   ||
    report.push_trace(                                                                                               // | || [B.2] ATO_S5A   ||
        "closing-summary", track_dir,                                                                                // | || [B.2] ATO_S5B   ||
        format!("standard={} minimal={} outdated={} misaligned={}",                                                  // | || [B.2] ATO_S5C   ||
            report.closing_standard, report.closing_minimal, report.closing_outdated,                                // | || [B.2] ATO_S5D   ||
            report.closing_misaligned),                                                                              // | || [B.2] ATO_S5E   ||
    );                                                                                                               // | || [B.2] ATO_S5X   ||
}                                                                                                                    // | || [B.2] FN_ATOE   ||
/**
 * Runs full Track verification with external compiler/doc tools enabled over `base_rules`.
 *
 * # Arguments
 * - `track_dir`: Root directory of the target Track.
 * - `base_rules`: Workspace baseline [`RuleSet`] merged with `<track_dir>/track.toml`.
 * - `report`: Mutable [`CheckReport`] recording all Track findings and traces.
 *
 * # Returns
 * Unit `()`; delegates directly to [`audit_track_dir_with_options`] with `run_external_tools=true`.
 *
 * # Panics & Invariants
 * Never panics; read-only Track verification pass.
 *
 * # Diagnostic & DAR Codes
 * - `[E-TRCK-0501..0503]`: Delegated via [`audit_track_dir_with_options`].
 */                                                                                                                  // | || [B.2] DOC_ATR   ||
pub fn audit_track_dir_with_rules(                                                                                   // | || [B.2] FN_ATR0   ||
    track_dir: &Path, base_rules: &RuleSet, report: &mut CheckReport,                                                // | || [B.2] FN_ATR1   ||
) {                                                                                                                  // | || [B.2] FN_ATR    ||
    audit_track_dir_with_options(track_dir, base_rules, true, report);                                               // | || [B.2] ATR_CAL   ||
}                                                                                                                    // | || [B.2] FN_ATRE   ||
/**
 * Runs full Track verification using compiled Rev 5 default rules merged with `track.toml`.
 *
 * # Arguments
 * - `track_dir`: Root directory of the target Track.
 * - `report`: Mutable [`CheckReport`] recording all Track findings and traces.
 *
 * # Returns
 * Unit `()`; builds `RuleSet::builtin_rev5()` and delegates to [`audit_track_dir_with_rules`].
 *
 * # Panics & Invariants
 * Never panics; read-only Track verification pass.
 *
 * # Diagnostic & DAR Codes
 * - `[E-TRCK-0501..0503]`: Delegated via [`audit_track_dir_with_options`].
 */                                                                                                                  // | || [B.2] DOC_ATD   ||
pub fn audit_track_dir(track_dir: &Path, report: &mut CheckReport) {                                                 // | || [B.2] FN_ATD    ||
    let defaults = RuleSet::builtin_rev5();                                                                          // | || [B.2] ATD_DEF   ||
    audit_track_dir_with_rules(track_dir, &defaults, report);                                                        // | || [B.2] ATD_CAL   ||
}                                                                                                                    // | || [B.2] FN_ATDE   ||
/**
 * Evaluates [`TrackLeafStatus`] for `auditors::track::sweep` from revision and peer leaf seals.
 *
 * # Arguments
 * - `rev`: Observed leaf interface revision (expected `TRACK_SWEEP_REV == 5`).
 * - `policy_ok`: `true` when default `TrackPolicy` construction holds cleanly.
 *
 * # Returns
 * - [`TrackLeafStatus::Halt`] (`-2`) if any peer leaf seal (`0x01..0x08`) drifts or `rev != 5`.
 * - [`TrackLeafStatus::Rollback`] (`-1`) if `policy_ok` is `false`.
 * - [`TrackLeafStatus::Proceed`] (`+1`) when all peer seals and defaults hold cleanly.
 *
 * # Panics & Invariants
 * Pure `const fn` with zero disk I/O; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-TRCK-0504]`: Halt; `[E-TRCK-0502]`: Policy parity drift rollback.
 */                                                                                                                  // | || [B.2] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.2] MU_EV     ||
pub const fn eval_track_sweep_status(rev: u32, policy_ok: bool) -> TrackLeafStatus {                                 // | || [B.2] FN_EV     ||
    if TRACK_TYPES_SEALED != 1                                                                                       // | || [B.2] EV_C1A    ||
        || TRACK_DISCOVERY_SEALED != 1                                                                               // | || [B.2] EV_C1B    ||
        || TRACK_PAIRING_SEALED != 1                                                                                 // | || [B.2] EV_C1C    ||
        || TRACK_POLYGLOT_SEALED != 1                                                                                // | || [B.2] EV_C1D    ||
        || rev != TRACK_SWEEP_REV                                                                                    // | || [B.2] EV_C1E    ||
    {                                                                                                                // | || [B.2] EV_C1F    ||
        TrackLeafStatus::Halt                                                                                        // | || [B.2] EV_H      ||
    } else if !policy_ok {                                                                                           // | || [B.2] EV_C2     ||
        TrackLeafStatus::Rollback                                                                                    // | || [B.2] EV_R      ||
    } else {                                                                                                         // | || [B.2] EV_C3     ||
        TrackLeafStatus::Proceed                                                                                   // ==| || [B.2] EV_P      ||
    }                                                                                                                // | || [B.2] EV_END    ||
}                                                                                                                    // | || [B.2] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// ||   + - [ B.3: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.3] CONTRACT  ||
// ||   : For Everyday Builders: Runs every Track manifest, paired table, build file, and code check in one pass.       : || [B.3] HUMAN     ||
// ||   : For Intermediate Developers: Houses `audit_track_dir_with_options`, `audit_track_dir_with_rules`,             : || [B.3] INTERMED  ||
// ||   :   `audit_track_dir`, `sweep_track_layers_with`, and `audit_cmake_modules_in_dir` cleanly out of `mod.rs`.     : || [B.3] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-8 Leaf `0x10` `rust_body.lib` emitting `DIAG_TRCK_SWEEP_0501..0504`: || [B.3] ENGINE    ||
// ||   : @body_contract class=rust_body.lib | zero_deps=true | zero_unsafe=true | sorted_sweep=true | no_leak=true     : || [B.3] CONTR_1   ||
// ||   : @body_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=2                                : || [B.3] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.3] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT BLOCK | [V-SPACE] +1 VERITAS | BODY --> AUDIT | Track Sweep Calipers & Proof Sheet   | [Z:+1] AUDIT  || [Z:+1] AUDIT    ||
// || Level 2 Proofs: [A.0] Index | [A.1] VERIFY | [A.2] VALIDATE | [A.3] ASSERT | [A.4] EMERGE | [A.5] PROOF | [A.6] WHY || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: AUDIT INDEX (class=rust_audit.lib | 4x4 Fractal DAR | BODY --> AUDIT) | Z=0 INDEX ]--------------------+ || [REQ] A.0 INDEX ||
// || | - [A.1] [VERIFY]   [MIN/REQ] Static Calipers  : 12B/16B PODs, Rev 5, bit `0x10`, 4 peer seals & DAR subcodes.   | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] [MIN/REQ] Self-Audit Probe : `sweep_self_audit()` checking policy defaults & peer seals O(1).| || [A.0] ITEM_2    ||
// || | - [A.3] [ASSERT]   [STD]     DAR Table & Laws : Quad-state DAR mapping (`E-TRCK-0501..0504` -> Tryte5).         | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   [STD]     Inline 4-Sec Mod : `#[cfg(test)]` 4-section suite incl. CMake dir sweep test.      | || [A.0] ITEM_4    ||
// || | - [A.5] [PROOF]    [STD]     16B Proof Sheet  : `track_sweep_proof_sheet()` synthesizing Leaf `0x10` baton.     | || [A.0] ITEM_5    ||
// || | - [A.6] [WHY]      [MIN/REQ] Audit Contract   : Tri-Audience WHY + `@audit_contract`.                           | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Compile-Time ABI, Bitmask & 4-Peer-Seal Calipers | Z=0 STATIC ]-------------------------------+ || [A.1] STATIC    ||
// || | DOC: WHAT - Pins 12B/16B PODs, Rev 5, bit `0x10`, peer seals (`0x01..0x08`) & `DIAG_TRCK_SWEEP_0501..0504`.     | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures `sweep` cannot compile if any lower Track leaf (`types..polyglot`) becomes unsealed.        | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - `const _: () = assert!(...)` calipers paired with `pub const fn track_sweep_static_proof()`.        | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static POD, Pin, 4-Leaf Seal & DAR Subcode Calipers ([MIN/REQ]) ]---------------------------------- | || [A.1.1] CALIPER ||
// || | - - [ Group A.1.1.a: `size_of`/`align_of`, `0x10` Bit, 4 Seals & `DIAG_TRCK_SWEEP_*` ] - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(core::mem::size_of::<TrackSweepFlightCard>() == 12);                                           // | || [A.1] SZ_FC     ||
const _: () = assert!(core::mem::align_of::<TrackSweepFlightCard>() == 4);                                           // | || [A.1] AL_FC     ||
const _: () = assert!(core::mem::size_of::<TrackSweepProofSheet>() == 16);                                           // | || [A.1] SZ_PS     ||
const _: () = assert!(core::mem::align_of::<TrackSweepProofSheet>() == 4);                                           // | || [A.1] AL_PS     ||
const _: () = assert!(TRACK_SWEEP_REV == 5 && TRACK_SWEEP_BATON_BIT == 0x10);                                        // | || [A.1] PIN_REV   ||
const _: () = assert!(                                                                                               // | || [A.1] PIN_DN0   ||
    TRACK_TYPES_SEALED == 1 && TRACK_DISCOVERY_SEALED == 1                                                           // | || [A.1] PIN_DN1   ||
        && TRACK_PAIRING_SEALED == 1 && TRACK_POLYGLOT_SEALED == 1                                                   // | || [A.1] PIN_DN2   ||
);                                                                                                                   // | || [A.1] PIN_DNE   ||
const _: () = assert!(                                                                                               // | || [A.1] PIN_D0    ||
    DIAG_TRCK_SWEEP_MANIFEST_MISSING.subcode == 501 && DIAG_TRCK_SWEEP_POLICY_PARITY.subcode == 502                  // | || [A.1] PIN_D1    ||
        && DIAG_TRCK_SWEEP_LAYER_FAULT.subcode == 503                                                                // | || [A.1] PIN_D2    ||
        && DIAG_TRCK_SWEEP_SELF_AUDIT_HALT.subcode == 504                                                            // | || [A.1] PIN_D3    ||
);                                                                                                                   // | || [A.1] PIN_DE    ||
/**
 * Compile-time `const` proof certifying `track::sweep` POD layouts, bit `0x10`, and 4 peer seals.
 *
 * # Arguments
 * None (evaluates compile-time ABI, revision, baton bit, and peer leaf seal constants).
 *
 * # Returns
 * `true` when every Leaf `0x10` static caliper holds, else `false`.
 *
 * # Panics & Invariants
 * Pure `const fn` with zero side effects; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-TRCK-0504 | Tryte5 243/0xF3 Halt]`: Failure withholds Leaf `0x10` baton.
 */                                                                                                                  // | || [A.1] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.1] MU_SP     ||
pub const fn track_sweep_static_proof() -> bool {                                                                    // | || [A.1] FN_SP     ||
    core::mem::size_of::<TrackSweepFlightCard>() == 12                                                               // | || [A.1] SP_FC     ||
        && core::mem::size_of::<TrackSweepProofSheet>() == 16                                                        // | || [A.1] SP_PS     ||
        && TRACK_SWEEP_REV == 5                                                                                      // | || [A.1] SP_REV    ||
        && TRACK_SWEEP_BATON_BIT == 0x10                                                                             // | || [A.1] SP_BIT    ||
        && TRACK_TYPES_SEALED == 1 && TRACK_DISCOVERY_SEALED == 1                                                    // | || [A.1] SP_DN1    ||
        && TRACK_PAIRING_SEALED == 1 && TRACK_POLYGLOT_SEALED == 1                                                 // ==| || [A.1] SP_DN2    ||
}                                                                                                                    // | || [A.1] FN_SPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Non-Destructive O(1) Track Sweep Self-Audit Probe | Z=0 VALIDATE ]--------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies static calipers and Rev-5 `TrackPolicy::defaults_from` baseline without touching disk.     | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Confirms whole-Track policy defaults remain valid before any live Track sweep executes.             | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Zero-disk-I/O check returning `Ok(())` or coded DAR tag (`"E-TRCK-0504"` / `"E-TRCK-0502"`).        | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: `sweep_self_audit` Runtime Probe ([MIN/REQ]) ]----------------------------------------------------- | || [A.2.1] SELF    ||
// || | - - [ Group A.2.1.a: `sweep_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * Runs O(1) non-destructive preflight verification for `auditors::track::sweep`.
 *
 * # Arguments
 * None (evaluates static proof and default `TrackPolicy` construction in memory).
 *
 * # Returns
 * `Ok(())` when calipers and default `TrackPolicy` manifest pins hold cleanly.
 *
 * # Errors
 * Returns `Err("E-TRCK-0504")` on caliper drift or `Err("E-TRCK-0502")` on policy default drift.
 *
 * # Panics & Invariants
 * Zero filesystem I/O; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-TRCK-0502 | 0504]`: Policy default or static caliper regression.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn sweep_self_audit() -> Result<(), &'static str> {                                                              // | || [A.2] FN_SA     ||
    if !track_sweep_static_proof() { return Err("E-TRCK-0504"); }                                                    // | || [A.2] SA_SP     ||
    let rules = RuleSet::builtin_rev5();                                                                             // | || [A.2] SA_RL     ||
    let pol = TrackPolicy::defaults_from(&rules);                                                                    // | || [A.2] SA_PL     ||
    if pol.cargo_manifest.is_empty() || pol.primary_doc.is_empty() || pol.max_line_cols == 0 {                       // | || [A.2] SA_C0     ||
        return Err("E-TRCK-0502");                                                                                   // | || [A.2] SA_ERR    ||
    }                                                                                                                // | || [A.2] SA_CE     ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Track Sweep Triad Laws & DAR Fault Routing Table | Z=0 ASSERT ]-------------------------------+ || [A.3] ASSERT    ||
// || | DOC: WHAT - Maps `TrackLeafStatus` verdicts onto `DIAG_TRCK_SWEEP_0501..0504` and Tryte5 sentinels.             | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Leaf `0x10` Proof Sheet and Block 5 projectors aligned to one DAR escalation table.           | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Static 4-row DAR table paired with `const fn track_sweep_dar_subcode`.                              | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: DAR Routing Matrix & Subcode Mapper ([STD]) ]------------------------------------------------------ | || [A.3.1] DAR_TBL ||
// || | - - [ Group A.3.1.a: `track_sweep_dar_subcode` & Four-Row DAR Matrix ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
// || | +1:PROCEED -> 0 (CLEAR) | 0:AWAIT -> 503 (E-TRCK-0503) | -1:ROLLBACK -> 502 (E-TRCK-0502) | NULL -> 504         | || [A.3] DAR_MAP   ||
/**
 * Maps a [`TrackLeafStatus`] verdict onto its canonical Leaf `0x10` DAR escalation subcode.
 *
 * # Arguments
 * - `st`: Observed [`TrackLeafStatus`] verdict from [`eval_track_sweep_status`].
 *
 * # Returns
 * `0` (`Proceed`), `503` (`Await`), `502` (`Rollback`), or `504` (`Halt`).
 *
 * # Panics & Invariants
 * Pure total `const fn` over all 4 enum variants; never panics.
 *
 * # Diagnostic & DAR Codes
 * Maps directly onto `DIAG_TRCK_SWEEP_0502..0504`.
 */                                                                                                                  // | || [A.3] DOC_DC    ||
#[must_use]                                                                                                          // | || [A.3] MU_DC     ||
pub const fn track_sweep_dar_subcode(st: TrackLeafStatus) -> u16 {                                                   // | || [A.3] FN_DC     ||
    match st {                                                                                                       // | || [A.3] DC_M0     ||
        TrackLeafStatus::Proceed => 0,                                                                               // | || [A.3] DC_P      ||
        TrackLeafStatus::Await => DIAG_TRCK_SWEEP_LAYER_FAULT.subcode,                                               // | || [A.3] DC_A      ||
        TrackLeafStatus::Rollback => DIAG_TRCK_SWEEP_POLICY_PARITY.subcode,                                          // | || [A.3] DC_R      ||
        TrackLeafStatus::Halt => DIAG_TRCK_SWEEP_SELF_AUDIT_HALT.subcode,                                            // | || [A.3] DC_H      ||
    }                                                                                                              // ==| || [A.3] DC_ME     ||
}                                                                                                                    // | || [A.3] FN_DCE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Inline Four-Section Ontological Unit Tests | Z=0 TESTS ]--------------------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Verifies Sec 1 CMake dir sweep, Sec 2 missing Track errors, Sec 3 ABI & Sec 4 baton release.        | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Preserves exact CMake directory sweep test migrated from `track/mod.rs` plus DAR fault checks.      | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Four thin `#[test]` hooks (`Sec 1..Sec 4`) exercising temp CMake dirs, missing dirs, & Proof Sheet. | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: `#[cfg(test)] mod tests` Four-Section Suite ([STD]) ]---------------------------------------------- | || [A.4.1] TESTS   ||
// || | - - [ Group A.4.1.a: Sec 1 CMake Sweep, Sec 2 Faults, Sec 3 Calipers & Sec 4 Proof Emergence ] - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TST   ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] ALLOW     ||
mod tests {                                                                                                          // | || [A.4] MOD_TST   ||
    use super::*;                                                                                                    // | || [A.4] USE_SUP   ||
    /**
     * Section 1 (Always Pass): Verifies `audit_cmake_modules_in_dir` cleans good modules and
     * flags disallowed `project(...)` inside child `track_0/` modules.
     *
     * # Invariants
     * Non-`.cmake` files are ignored; valid module produces `0` errors; bad module produces `>= 2`.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] ATTR_T1   ||
    fn test_track_sweep_sec1_cmake_modules_in_dir() {                                                                // | || [A.4] FN_T1     ||
        let pid = std::process::id();                                                                                // | || [A.4] T1_0      ||
        let tmp = std::env::temp_dir().join(format!("omnicheck_cmake_sweep_{pid}"));                                 // | || [A.4] T1_1      ||
        let sub = tmp.join("track_0");                                                                               // | || [A.4] T1_2      ||
        let _ = fs::remove_dir_all(&tmp);                                                                            // | || [A.4] T1_3      ||
        fs::create_dir_all(&sub).expect("create temp cmake dir");                                                    // | || [A.4] T1_4      ||
        let ok_cmk = concat!(                                                                                        // | || [A.4] T1_5A     ||
            "# BLOCK 1:\n# BLOCK 2:\ninclude_guard(GLOBAL)\n",                                                       // | || [A.4] T1_5B     ||
            "# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n",                                                                  // | || [A.4] T1_5C     ||
        );                                                                                                           // | || [A.4] T1_5D     ||
        let bad_cmk = concat!(                                                                                       // | || [A.4] T1_6A     ||
            "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n",                                                                  // | || [A.4] T1_6B     ||
            "# BLOCK 4:\n# BLOCK 5:\nproject(Disallowed)\n",                                                         // | || [A.4] T1_6C     ||
        );                                                                                                           // | || [A.4] T1_6D     ||
        fs::write(tmp.join("toolchain.cmake"), ok_cmk).expect("write ok cmake");                                     // | || [A.4] T1_7      ||
        fs::write(sub.join("bad_mod.cmake"), bad_cmk).expect("write bad cmake");                                     // | || [A.4] T1_8      ||
        fs::write(tmp.join("ignored.txt"), "not cmake").expect("write txt");                                         // | || [A.4] T1_9      ||
        let rules = RuleSet::builtin_rev5();                                                                         // | || [A.4] T1_10     ||
        let (mut docs, mut rep) = (Vec::new(), CheckReport::default());                                              // | || [A.4] T1_11     ||
        assert_eq!(audit_cmake_modules_in_dir(&tmp, &rules, &mut docs, &mut rep), 1);                                // | || [A.4] T1_12     ||
        assert_eq!(rep.error_count(), 0, "{:?}", rep.issues);                                                        // | || [A.4] T1_13     ||
        assert_eq!(audit_cmake_modules_in_dir(&sub, &rules, &mut docs, &mut rep), 1);                                // | || [A.4] T1_14     ||
        assert!(rep.error_count() >= 2, "{:?}", rep.issues);                                                         // | || [A.4] T1_15     ||
        let _ = fs::remove_dir_all(&tmp);                                                                            // | || [A.4] T1_16     ||
    }                                                                                                                // | || [A.4] FN_T1E    ||
    /**
     * Section 2 (Never Fail): Verifies absent Track directory records coded missing-file errors.
     *
     * # Invariants
     * `audit_track_dir_with_options` emits missing `track.toml`/`Cargo.toml`/`TRACK.adoc` cleanly.
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] ATTR_T2   ||
    fn test_track_sweep_sec2_missing_track_and_fault_inversion() {                                                   // | || [A.4] FN_T2     ||
        let missing = Path::new("/nonexistent_omnicheck_track_sweep_probe");                                         // | || [A.4] T2_1      ||
        let rules = RuleSet::builtin_rev5();                                                                         // | || [A.4] T2_2      ||
        let mut rep = CheckReport::default();                                                                        // | || [A.4] T2_3      ||
        audit_track_dir_with_options(missing, &rules, false, &mut rep);                                              // | || [A.4] T2_4      ||
        assert!(rep.error_count() >= 3);                                                                             // | || [A.4] T2_5      ||
        assert_eq!(eval_track_sweep_status(4, true), TrackLeafStatus::Halt);                                         // | || [A.4] T2_6      ||
        assert_eq!(eval_track_sweep_status(5, false), TrackLeafStatus::Rollback);                                    // | || [A.4] T2_7      ||
    }                                                                                                                // | || [A.4] FN_T2E    ||
    /**
     * Section 3 (Invariants): Verifies static calipers, DAR subcodes, and 12B/16B POD layouts.
     *
     * # Invariants
     * `track_sweep_static_proof()` holds; PODs remain `12` and `16` bytes.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] ATTR_T3   ||
    fn test_track_sweep_sec3_invariants_and_pod_sizes() {                                                            // | || [A.4] FN_T3     ||
        assert!(track_sweep_static_proof());                                                                         // | || [A.4] T3_1      ||
        assert_eq!(core::mem::size_of::<TrackSweepFlightCard>(), 12);                                                // | || [A.4] T3_2      ||
        assert_eq!(core::mem::size_of::<TrackSweepProofSheet>(), 16);                                                // | || [A.4] T3_3      ||
        assert_eq!(track_sweep_dar_subcode(TrackLeafStatus::Rollback), 502);                                         // | || [A.4] T3_4      ||
    }                                                                                                                // | || [A.4] FN_T3E    ||
    /**
     * Section 4 (Emergence): Verifies 1x Proof Sheet, Flight Card, and Leaf `0x10` baton commit.
     *
     * # Invariants
     * Proof Sheet earns `0x10`, `sweep_self_audit()` is `Ok`, and Commit Law releases `0x10`.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] ATTR_T4   ||
    fn test_track_sweep_sec4_emergence_proof_and_commit() {                                                          // | || [A.4] FN_T4     ||
        assert!(sweep_self_audit().is_ok());                                                                         // | || [A.4] T4_1      ||
        let ps = track_sweep_proof_sheet();                                                                          // | || [A.4] T4_2      ||
        assert_eq!(ps.criteria_mask, 0x000F);                                                                        // | || [A.4] T4_3      ||
        assert_ne!(ps.earned_baton, 0);                                                                              // | || [A.4] T4_4      ||
        let card = track_sweep_flight_card();                                                                        // | || [A.4] T4_5      ||
        assert_eq!(commit_track_sweep_baton(&card), Ok(TRACK_SWEEP_BATON_BIT));                                      // | || [A.4] T4_6      ||
    }                                                                                                                // | || [A.4] FN_T4E    ||
}                                                                                                                    // | || [A.4] MOD_TSTE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 16-Byte C-ABI Proof Sheet Synthesizer | Z=0 PROOF ]---------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16-byte `TrackSweepProofSheet` once (`1x`) packing Leaf `0x10` baton & T4 verdicts.     | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Gives `track/mod.rs` and `C.1` Flight Card single-pass verification with zero filesystem I/O.       | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates `A.1..A.3` once, computes `t4 = min(s1..s4)`, and releases `0x10 << 16` iff valid/sound.  | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: `track_sweep_proof_sheet` Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: 16B `TrackSweepProofSheet` Synthesis ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Synthesizes a 16-byte [`TrackSweepProofSheet`] for Leaf `0x10` in a single pass (`1x`).
 *
 * # Arguments
 * None (evaluates static proof, `sweep_self_audit()`, and status gate once).
 *
 * # Returns
 * Exact 16-byte `#[repr(C)]` [`TrackSweepProofSheet`] with `earned_baton != 0` iff valid/sound.
 *
 * # Panics & Invariants
 * Pure zero-I/O single-pass synthesis; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Clean -> `escalation_code = 0`; fault -> `502..=504` (`DIAG_TRCK_SWEEP_*`).
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn track_sweep_proof_sheet() -> TrackSweepProofSheet {                                                           // | || [A.5] FN_PS     ||
    let s1: i8 = if track_sweep_static_proof() { 1 } else { -2 };                                                    // | || [A.5] PS_S1     ||
    let ok = sweep_self_audit().is_ok();                                                                             // | || [A.5] PS_OK     ||
    let s2: i8 = if ok { 1 } else { -2 };                                                                            // | || [A.5] PS_S2     ||
    let st = eval_track_sweep_status(TRACK_SWEEP_REV, ok);                                                           // | || [A.5] PS_ST     ||
    let s3: i8 = if s1 > 0 { st as i8 } else { -2 };                                                                 // | || [A.5] PS_S3     ||
    let s4: i8 = if s1 == 1 && s2 == 1 && TRACK_SWEEP_SEALED == 1 { s3 } else { -2 };                                // | || [A.5] PS_S4     ||
    let t4 = s1.min(s2).min(s3).min(s4);                                                                             // | || [A.5] PS_T4     ||
    let validity: i8 = if s1 == 1 && s2 == 1 { 1 } else { -2 };                                                      // | || [A.5] PS_VAL    ||
    let soundness: i8 = if t4 >= 1 { 1 } else if t4 == 0 { 0 } else { -1 };                                          // | || [A.5] PS_SND    ||
    let mut mask: u16 = 0;                                                                                           // | || [A.5] PS_M0     ||
    if s1 >= 0 { mask |= 0x0001; }                                                                                   // | || [A.5] PS_M1     ||
    if s2 >= 0 { mask |= 0x0002; }                                                                                   // | || [A.5] PS_M2     ||
    if s3 >= 0 { mask |= 0x0004; }                                                                                   // | || [A.5] PS_M3     ||
    if s4 >= 0 { mask |= 0x0008; }                                                                                   // | || [A.5] PS_M4     ||
    let esc: u16 = if t4 >= 1 { 0 } else if t4 == 0 { 503 } else if t4 == -1 { 502 } else { 504 };                   // | || [A.5] PS_ESC    ||
    let earned: u32 = if validity > 0 && t4 >= 1 {                                                                   // | || [A.5] PS_E0     ||
        (TRACK_SWEEP_BATON_BIT << 16) | (u32::from(soundness > 0) << 8) | u32::from(mask)                            // | || [A.5] PS_E1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_EE     ||
    TrackSweepProofSheet {                                                                                           // | || [A.5] PS_RET0   ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_RET1   ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_RET2   ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_RET3   ||
    }                                                                                                              // ==| || [A.5] PS_RET    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Confirms whole-Track verification and CMake module sweeping stay dependable.           : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Certifies `sweep_self_audit()`, 12B/16B PODs & Leaf `0x10` baton cleanly.        : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-I/O `rust_audit.lib` bench anchoring `auditors::track` Leaf `0x10`.: || [A.6] ENGINE    ||
// ||   : @audit_contract class=rust_audit.lib | domain=toolchain | verify=true | validate=true                         : || [A.6] CONTR_1   ||
// ||   : @audit_contract+ four_sections=true | proof_sheet=true | dar_table=true | no_leak=true | audience=tri         : || [A.6] CONTR_2   ||
// ||   : @audit_contract+ schema_tier=standard | subsections=5 | groups=5                                              : || [A.6] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=rust_closing.lib | PLAY->PROJECT->RECORD->COMMIT->WITNESS) | Z=0 T4 PORT ]--------+ || [REQ] C.0 INDEX ||
// || | - [C.1] [PLAY]    Flight & Ready   : `track_sweep_flight_card`, `is_track_sweep_ready` & `track_sweep_status`.  | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] Leaf Projectors  : `project_track_sweep_{rail,diag_tag,tryte5}` zero-heap projectors.         | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  Identity & Seal  : `TRACK_SWEEP_MODULE_ID` & compile-time `TRACK_SWEEP_SEALED = 1`.           | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  Leaf 0x10 Gate   : `can_commit_track_sweep` & `commit_track_sweep_baton` (`0x10`).            | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] 4 Voices & 3rd   : Tri-Audience WHY, 4 witness states, `@closing_contract` & 3rd key.         | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Live 1x Flight Card & Readiness Probes | Z=0 PLAY ]--------------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 12B `TrackSweepFlightCard` from `track_sweep_proof_sheet` once (`1x`) & reports status. | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Gives `track/mod.rs` zero-I/O single-pass Leaf `0x10` readiness telemetry.                          | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Stack-only 12B POD constructor plus boolean readiness and `"READY"` / `"UNAVAILABLE"` labels.       | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: `track_sweep_flight_card`, `is_track_sweep_ready` & `track_sweep_status` ([MIN/REQ]) ]------------- | || [C.1.1] PLAY    ||
// || | - - [ Group C.1.1.a: 1x Leaf Flight Card & Readiness Probes ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Synthesizes the 12-byte [`TrackSweepFlightCard`] from [`track_sweep_proof_sheet`] in one pass.
 *
 * # Arguments
 * None (evaluates [`track_sweep_proof_sheet`] once cleanly).
 *
 * # Returns
 * Exact 12-byte `#[repr(C)]` [`TrackSweepFlightCard`] carrying Rev 5, baton `0x10`, rails & DAR.
 *
 * # Panics & Invariants
 * Pure zero-I/O single-pass synthesis; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Clean -> `dar_code = 0`; fault -> `501..=504` (`DIAG_TRCK_SWEEP_*`).
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn track_sweep_flight_card() -> TrackSweepFlightCard {                                                           // | || [C.1] FN_FC     ||
    let ps = track_sweep_proof_sheet();                                                                              // | || [C.1] FC_PS     ||
    TrackSweepFlightCard {                                                                                           // | || [C.1] FC_0      ||
        rev: TRACK_SWEEP_REV,                                                                                        // | || [C.1] FC_1      ||
        baton_mask: if ps.earned_baton != 0 { TRACK_SWEEP_BATON_BIT } else { 0 },                                    // | || [C.1] FC_2      ||
        macro_cpi: if ps.validity > 0 { 1 } else { -2 },                                                             // | || [C.1] FC_3      ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_4      ||
        dar_code: ps.escalation_code,                                                                                // | || [C.1] FC_5      ||
    }                                                                                                              // ==| || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when Leaf `0x10` (`auditors::track::sweep`) earns its baton cleanly.
 *
 * # Arguments
 * None (evaluates [`track_sweep_proof_sheet`] once).
 *
 * # Returns
 * `true` when `earned_baton != 0`, else `false`.
 *
 * # Panics & Invariants
 * Pure zero-I/O readiness check; never panics.
 *
 * # Diagnostic & DAR Codes
 * Returns `false` whenever Leaf `0x10` self-audit or calipers trip (`E-TRCK-0502/0504`).
 */                                                                                                                  // | || [C.1] DOC_RD    ||
#[must_use]                                                                                                          // | || [C.1] MU_RD     ||
pub fn is_track_sweep_ready() -> bool { track_sweep_proof_sheet().earned_baton != 0 }                              // ==| || [C.1] FN_RD     ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for `auditors::track::sweep` telemetry.
 *
 * # Arguments
 * None (queries [`is_track_sweep_ready`]).
 *
 * # Returns
 * `"READY"` when Leaf `0x10` passes cleanly, else `"UNAVAILABLE"`.
 *
 * # Panics & Invariants
 * Zero-allocation static label projection; never panics.
 *
 * # Diagnostic & DAR Codes
 * `"UNAVAILABLE"` signals Leaf `0x10` baton is withheld (`E-TRCK-0501..0504`).
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn track_sweep_status() -> &'static str {                                                                        // | || [C.1] FN_STS    ||
    if is_track_sweep_ready() { "READY" } else { "UNAVAILABLE" }                                                   // ==| || [C.1] STS_RET   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Zero-Heap Double-Rail, DAR Tag & Tryte5 Projectors | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `TrackSweepFlightCard` onto Double-Rail label, DAR tag & Tryte5 sentinel byte.             | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Lets callers inspect Leaf `0x10` outcome in O(1) without heap allocation.                           | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Const projectors reverse-walk `Closing <-- Audit` grounded on `crate::error::Tryte5Trunk`.          | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Double-Rail, DAR Tag & Tryte5 Projectors ([STD]) ]------------------------------------------------- | || [C.2.1] PROJ    ||
// || | - - [ Group C.2.1.a: `project_track_sweep_{rail,diag_tag,tryte5}` ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.2.1.a   ||
/**
 * Projects [`TrackSweepFlightCard`] onto its CPI-/SI Double-Rail status label.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`TrackSweepFlightCard`].
 *
 * # Returns
 * `"CLEAR:PROCEED"`, `"CLEAR:AWAIT"`, `"THROW:ROLLBACK"`, or `"TRIPWIRE:HALT"`.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Maps `-2` -> `E-TRCK-0504`, `-1` -> `E-TRCK-0502`, `0` -> `E-TRCK-0503`, `+1` -> `CLEAR`.
 */                                                                                                                  // | || [C.2] DOC_RL    ||
#[must_use]                                                                                                          // | || [C.2] MU_RL     ||
pub const fn project_track_sweep_rail(card: &TrackSweepFlightCard) -> &'static str {                                 // | || [C.2] FN_RL     ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { "TRIPWIRE:HALT" }                                                // | || [C.2] RL_H      ||
    else if card.micro_si == -1 { "THROW:ROLLBACK" }                                                                 // | || [C.2] RL_R      ||
    else if card.micro_si == 0 { "CLEAR:AWAIT" }                                                                     // | || [C.2] RL_A      ||
    else { "CLEAR:PROCEED" }                                                                                       // ==| || [C.2] RL_P      ||
}                                                                                                                    // | || [C.2] FN_RLE    ||
/**
 * Maps [`TrackSweepFlightCard`] onto its canonical static DAR diagnostic tag string.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`TrackSweepFlightCard`].
 *
 * # Returns
 * `"E-TRCK-0504"`, `"E-TRCK-0502"`, `"E-TRCK-0503"`, or `"CLEAR"`.
 *
 * # Panics & Invariants
 * Pure `const fn` with zero allocation; never panics.
 *
 * # Diagnostic & DAR Codes
 * Maps directly onto `DIAG_TRCK_SWEEP_0502..0504`.
 */                                                                                                                  // | || [C.2] DOC_TAG   ||
#[must_use]                                                                                                          // | || [C.2] MU_TAG    ||
pub const fn project_track_sweep_diag_tag(card: &TrackSweepFlightCard) -> &'static str {                             // | || [C.2] FN_TAG    ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 || card.rev != TRACK_SWEEP_REV {                                   // | || [C.2] TAG_H0    ||
        "E-TRCK-0504"                                                                                                // | || [C.2] TAG_H1    ||
    } else if card.micro_si == -1 || card.baton_mask == 0 {                                                          // | || [C.2] TAG_R0    ||
        "E-TRCK-0502"                                                                                                // | || [C.2] TAG_R1    ||
    } else if card.micro_si == 0 {                                                                                   // | || [C.2] TAG_A0    ||
        "E-TRCK-0503"                                                                                                // | || [C.2] TAG_A1    ||
    } else {                                                                                                         // | || [C.2] TAG_P0    ||
        "CLEAR"                                                                                                      // | || [C.2] TAG_P1    ||
    }                                                                                                              // ==| || [C.2] TAG_END   ||
}                                                                                                                    // | || [C.2] FN_TAGE   ||
/**
 * Projects [`TrackSweepFlightCard`] onto its Track 0 Tryte5 sentinel byte (`243..=246`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`TrackSweepFlightCard`].
 *
 * # Returns
 * `246` (`Proceed`), `245` (`Await`), `244` (`Rollback`), or `243` (`Halt`).
 *
 * # Panics & Invariants
 * Pure `const fn` grounded on `crate::error::Tryte5Trunk::as_u8`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Maps directly onto Track 0 Tryte5 sentinels (`243/0xF3` through `246/0xF6`).
 */                                                                                                                  // | || [C.2] DOC_T5    ||
#[must_use]                                                                                                          // | || [C.2] MU_T5     ||
pub const fn project_track_sweep_tryte5(card: &TrackSweepFlightCard) -> u8 {                                         // | || [C.2] FN_T5     ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { crate::error::Tryte5Trunk::Halt.as_u8() }                        // | || [C.2] T5_H      ||
    else if card.micro_si == -1 { crate::error::Tryte5Trunk::Rollback.as_u8() }                                      // | || [C.2] T5_R      ||
    else if card.micro_si == 0 { crate::error::Tryte5Trunk::Await.as_u8() }                                          // | || [C.2] T5_A      ||
    else { crate::error::Tryte5Trunk::Proceed.as_u8() }                                                            // ==| || [C.2] T5_P      ||
}                                                                                                                    // | || [C.2] FN_T5E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Leaf Identity & Compile-Time Joint Baton | Z=0 RECORD ]-----------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Seals `TRACK_SWEEP_MODULE_ID` and `TRACK_SWEEP_SEALED = 1` for `track/mod.rs`.                      | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives `track/mod.rs` O(1) compile-time proof of Leaf `0x10` closure.                                | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Exports `TRACK_SWEEP_MODULE_ID` matching Block 1 `@id` alongside `TRACK_SWEEP_SEALED = 1`.          | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Identity & Compile-Time Seal ([MIN/REQ]) ]-------------------------------------------------- | || [C.3.1] BATON   ||
// || | - - [ Group C.3.1.a: `TRACK_SWEEP_MODULE_ID` & `TRACK_SWEEP_SEALED` ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Canonical dot-separated module identity for `auditors::track::sweep`.
 *
 * # Value & Invariants
 * Matches Block 1 `@id` verbatim; registered at slot `4` of `track::TRACK_SUBMODULES`.
 *
 * # Diagnostic & DAR Codes
 * Empty identity trips `[E-TRCK-0604 | Tryte5 251/0xFB TrapParityCrc]`.
 */                                                                                                                  // | || [C.3] DOC_ID    ||
pub const TRACK_SWEEP_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.auditors.track.sweep";                // ==| || [C.3] SEAL_ID   ||
/**
 * Earned compile-time joint baton certifying `auditors::track::sweep` Leaf `0x10` closure (`1`).
 *
 * # Value & Invariants
 * Fixed at `1`; asserted statically by `track/mod.rs`.
 *
 * # Diagnostic & DAR Codes
 * Any non-`1` drift halts downstream compile-time assertions (`E-TRCK-0504`).
 */                                                                                                                  // | || [C.3] DOC_SL    ||
pub const TRACK_SWEEP_SEALED: u32 = 1;                                                                             // ==| || [PIN] SEALED=1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Leaf 0x10 Commit Law Gate | Z=0 COMMIT ]-----------------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Releases `TRACK_SWEEP_BATON_BIT` (`0x10`) strictly when `card` clears Commit Law invariants.        | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Refuses Leaf `0x10` promotion on any revision, rail, or DAR fault.                                  | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_track_sweep` pure predicate gating `commit_track_sweep_baton`.                          | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Baton Release ([MIN/REQ]) ]------------------------------------------------- | || [C.4.1] COMMIT  ||
// || | - - [ Group C.4.1.a: `can_commit_track_sweep` & `commit_track_sweep_baton` ] - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release Leaf `0x10` baton.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`TrackSweepFlightCard`].
 *
 * # Returns
 * `true` strictly when `TRACK_SWEEP_SEALED == 1`, `rev == 5`, `baton_mask == 0x10`,
 * `macro_cpi > 0`, `micro_si == +1`, and `dar_code == 0`.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal routes onto `project_track_sweep_diag_tag(card)`.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_track_sweep(card: &TrackSweepFlightCard) -> bool {                                           // | || [C.4] FN_CAN    ||
    TRACK_SWEEP_SEALED == 1                                                                                          // | || [C.4] CAN_1     ||
        && !TRACK_SWEEP_MODULE_ID.is_empty()                                                                         // | || [C.4] CAN_2     ||
        && card.rev == TRACK_SWEEP_REV                                                                               // | || [C.4] CAN_3     ||
        && card.baton_mask == TRACK_SWEEP_BATON_BIT                                                                  // | || [C.4] CAN_4     ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_5     ||
        && card.micro_si == (TrackLeafStatus::Proceed as i8)                                                         // | || [C.4] CAN_6     ||
        && card.dar_code == 0                                                                                      // ==| || [C.4] CAN_RET   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_track_sweep`] before releasing Leaf `0x10` baton bit.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`TrackSweepFlightCard`] seeking baton release.
 *
 * # Returns
 * `Ok(TRACK_SWEEP_BATON_BIT)` (`0x10`) when Commit Law clears cleanly.
 *
 * # Errors
 * Returns `Err("E-TRCK-0504")`, `Err("E-TRCK-0502")`, or `Err("E-TRCK-0503")` on refusal.
 *
 * # Panics & Invariants
 * Pure `const fn` atomic gate; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal routes cleanly onto `DIAG_TRCK_SWEEP_*`.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_track_sweep_baton(card: &TrackSweepFlightCard) -> Result<u32, &'static str> {                    // | || [C.4] FN_CMT    ||
    if can_commit_track_sweep(card) { Ok(TRACK_SWEEP_BATON_BIT) }                                                    // | || [C.4] CMT_OK    ||
    else { Err(project_track_sweep_diag_tag(card)) }                                                               // ==| || [C.4] CMT_ERR   ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness States, Contract & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Closes whole-Track contract, data-pair, CMake & header sweeping in one honest room.    : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes `TRACK_SWEEP_MODULE_ID`, `TRACK_SWEEP_SEALED = 1` & Leaf `0x10` gate.  : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-8 Leaf `0x10` closing port feeding `track/mod.rs` (`0x1F`).        : || [C.5] ENGINE    ||
// ||   : @closing_contract class=rust_closing.lib | archetype=rust_closing_port | t4_state=+1:PROCEED                  : || [C.5] CONTRACT  ||
// ||   : @closing_contract+ t4_positions=4 | double_rail=true | proof_bound=true | commit_mode=pass_on | no_leak=true  : || [C.5] CONTRACT+ ||
// ||   : @closing_contract+ witness_states=4 | audience=tri | schema_tier=standard | third_key=true                    : || [C.5] CONTR_3   ||
// ||   : @closing_contract+ subsections=4 | groups=4                                                                   : || [C.5] CONTR_4   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Whole-Track sweep engine & policy defaults earn Leaf `0x10` cleanly.       : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Staged 0-byte Track source/header placeholders rest calmly at `0:AWAIT`.   : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Missing manifests, policy parity, or layer faults (`0501..0503`) caught.   : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : ABI or peer seal drift (`E-TRCK-0504`) locks closed.                       : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Habakkuk 1:9 (open:WEB) [C93.148[0+000]]                                                 : || [C.5] 3RD_KEY   ||
// ||   :   "All of them come for violence. Their hordes face the desert. He gathers prisoners like sand."              : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+