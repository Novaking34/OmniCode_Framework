// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 7 Rung 2B Path Classifiers        | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/common/paths.rs                                                          | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.common.paths                                                 | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung 2B - Pure Path, Manifest, Template & Sub-Orchestrator Classifiers                   | || [M.2] LAYER     ||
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
// || | @role          Centralize Path, Extension, Manifest, Template & Sub-Orchestrator Predicates                     | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-2B Paths Leaf)                               | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(P) over path component count P (bounded by PATHS_MAX_REL_DEPTH = 64)                           | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=1 Comp | IDEAL=<=16 Comps | MAX=64 Comps                                    | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: common/mod.rs | below: error/mod.rs (0x0002) | consumers: core, fmt, rules, auditors     | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Zero upward imports (`std::path` + `crate::error` only; parallel with Rung-2A `ascii.rs`).    | || [M.6] INVAR 2   ||
// || |                3. Refuses parent `..` traversal (0601), empty targets (0602) & depth > 64 (0603) fail-closed.   | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Psalms 27:11                                                                                   : || [Z:-1] KJV (0)  ||
// ||   :   "Teach me thy way, O LORD, and lead me in a plain path, because of mine enemies."                           : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Mark 1:3                                                                                       : || [Z:-1] WEB (+1) ||
// ||   :   "The voice of one crying in the wilderness, 'Make ready the way of the Lord! Make his paths straight!'\""   : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C58.202[+0000]] (Psalms 27:11) | [C99.169[+--+0]] (Mark 1:3) dual-witness coordinates         : || [Z:-1] ANCHOR   ||
// ||   : @principle     Straight, well-guarded paths classify manifests and refuse parent-directory traversal          : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:fd6d1602a521919c78cb624d:57fadf7690dbe97ab080112d5e9380a357d5deb223bf3b78      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Ensures every inspector recognizes Cargo, CMake, Makefile, template, and C header    : || [M.8] HUMAN     ||
// ||   :     sub-orchestrator paths identically without subtle disagreements across tools.                             : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Consolidates `lower_extension`, Cargo/CMake/Makefile predicates, template dir  : || [M.8] INTERMED  ||
// ||   :     detection, and `is_c_sub_orchestrator_path` at Rung 2B (`0x02`) so `fmt` never reaches into `auditors`.   : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Zero-dep parallel Rung-2B leaf chaining Rung-1 `ERROR_SEALED` in O(1),: || [M.8] ENGINE    ||
// ||   :     emitting 20B `PathsFlightCard` + 16B `PathsProofSheet` PODs & `E-CORE-0601..0604` Tryte5 DAR tags.        : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, bounded Rust ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.      : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Path & Manifest Classifier Axioms | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Mod Doc | O.2 Firewall | O.3 Pins | O.4 Types & PODs | O.5 Model | O.6 Gate     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Rung-2B Paths Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-------------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Zero-dep Rung-2B path, manifest & template classifier ontology (`O.1..O.6`).      | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc       : Multi-line `/*! ... */` docs mapping `E-CORE-0601..0604` codes.     | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Downward Firewall    : Strictly `std::path` + sealed Rung-1 `crate::error` imports only.   | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Immutable Depth Pins : Rev 5, `PATHS_MAX_REL_DEPTH = 64` & leaf baton bit `0x02`.          | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Types, PODs & Codes  : `PathsStatus`, 20B Card, 16B ProofSheet & `DIAG_PATHS_*` presets.   | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Documentation & Rung-2B Diagnostic Charter | Z=0 THRESHOLD ]------------------------------------+ || [O.1] CRATE_DOC ||
// || | DOC: WHAT - Documents shared path classifiers, traversal guards, and `E-CORE-0601..0604` DAR diagnostic codes.  | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates sideways `fmt -> auditors::opening` and duplicate path checks across every crate rung.   | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Uses Option A multi-line docstring window (`/*!` .. ` */` on rail) keeping `cargo doc` clean.       | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Option A Module Rustdoc ([MIN/REQ]) ]------------------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Inner Module Documentation & Rung-2B Diagnostic Map ] - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Shared Rung-2B path, extension, manifest, template, and sub-orchestrator classifiers.
 *
 * ### For Everyday Builders & Non-Programmers
 * Gives every validator and formatter one shared way to recognize Cargo manifests, CMake modules,
 * Makefile forwarders, C/C++ sub-orchestrators, and living templates cleanly.
 *
 * ### For Systems Programmers & CPI-SI DAR Agents
 * Runs in parallel with Rung `2A` (`ascii.rs`) as leaf baton `0x02` inside `src/common/`. Depends
 * strictly downward on `std::path` and sealed Rung `1` (`crate::error`), eliminating sideways
 * helper dependencies out of `fmt/` and sibling auditors.
 *
 * ### Module Diagnostic & DAR Codes
 * - `[E-CORE-0601 | Tryte5 255/0xFF NullSentinel | NULL:HALT]`: Parent `..` traversal component.
 * - `[E-CORE-0602 | Tryte5 248/0xF8 TrapBus      | -1:ROLLBACK]`: Empty path target string.
 * - `[E-CORE-0603 | Tryte5 249/0xF9 TrapBounds   | -1:ROLLBACK]`: Depth exceeds `64` components.
 * - `[E-CORE-0604 | Tryte5 243/0xF3 Halt         | NULL:HALT]`: Rung-1 seal or self-audit trip.
 */                                                                                                                  // | || [O.1] MOD_DOC   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Downward-Only Import Firewall | Z=0 FIREWALL ]---------------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits strictly `std::path::{Component, Path}` and sealed Rung-1 `crate::error` bindings.           | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Rung 2B parallel with Rung 2A with zero upward imports from `core`, `rules`, `fmt`, or `cli`. | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports inside `O.2.1` with zero leakage into Blocks 3, 4, or 5.                     | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard Path & Sealed Rung-1 Imports ([MIN/REQ]) ]------------------------------------------------ | || [O.2.1] CORE_FW ||
// || | - - [ Group O.2.1.a: Std Path & Rung-1 Diagnostic Bindings ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
use std::path::{Component, Path};                                                                                    // | || [O.2] USE_PTH   ||
use crate::error::{                                                                                                  // | || [O.2] USE_E1    ||
    ERROR_SEALED, Tryte5Trunk, codes_static_proof,                                                                   // | || [O.2] USE_E2    ||
};                                                                                                                 // ==| || [O.2] USE_EE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Revision, Path Depth & Baton Pins | Z=0 PINS ]-----------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks `PATHS_REV = 5`, leaf baton `0x02`, and maximum component depth `PATHS_MAX_REL_DEPTH = 64`.   | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Prevents runaway path nesting and guarantees disjoint leaf batons (`0x02`) inside `src/common/`.    | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Verified compile-time in Block 4 `A.1` const assertions alongside `ERROR_SEALED == 1`.              | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Revision, Depth Ceiling & Baton Bit ([MIN/REQ]) ]-------------------------------------------------- | || [O.3.1] ABI_PIN ||
// || | - - [ Group O.3.1.a: Rev 5, Baton 0x02 & 64-Component Path Depth Ceiling ] - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * Interface revision pin for `common::paths` (`Rev 5`).
 *
 * # Value & Invariants
 * - Fixed at `5` (`u32`), checked compile-time in Block 4 `A.1` and stamped onto every
 *   [`PathsFlightCard::rev`] before Block 5 `C.4` [`can_commit_paths_card`] clears commit.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0604 | Tryte5 243/0xF3 Halt | NULL:HALT]`: stamped rev drift or self-audit trip.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const PATHS_REV: u32 = 5;                                                                                      // ==| || [PIN] REV=5     ||
/**
 * Earned child baton bit assigned to Rung-2B `common::paths` inside `src/common/mod.rs` (`0x02`).
 *
 * # Value & Invariants
 * - Single-bit power-of-two mask (`0x02`), disjoint from sibling Rung-2A/2C..2E leaf bits
 *   and released only when [`PathsProofSheet`] certifies validity.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0604 | Tryte5 243/0xF3 Halt | NULL:HALT]`: withheld to `0` on self-audit fault.
 */                                                                                                                  // | || [O.3] DOC_BTN   ||
pub const PATHS_BATON_BIT: u32 = 0x02;                                                                             // ==| || [PIN] BATON=02  ||
/**
 * Maximum permitted path component count before tripping depth-overflow rollback (`64`).
 *
 * # Value & Invariants
 * - Fixed at `64` (`usize`), strictly `>= 1`; enforced in [`eval_path_target_status`] to
 *   prevent pathological or cyclic symlink paths from exhausting recursive tooling.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0603 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: path depth exceeds `64`.
 */                                                                                                                  // | || [O.3] DOC_DEP   ||
pub const PATHS_MAX_REL_DEPTH: usize = 64;                                                                         // ==| || [PIN] DEP=64    ||
/**
 * Bitflag (`0x01`) set on [`PathsFlightCard::kind_flags`] for Cargo-strict TOML manifests.
 *
 * # Value & Invariants
 * - Single-bit flag (`1 << 0`), disjoint from `PATHS_FLAG_CMAKE..PATHS_FLAG_JSONC`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0604 | Tryte5 243/0xF3 Halt | NULL:HALT]`: verified in `paths_self_audit`.
 */                                                                                                                  // | || [O.3] DOC_F01   ||
pub const PATHS_FLAG_CARGO: u8 = 0x01;                                                                               // | || [PIN] FLG_01    ||
/**
 * Bitflag (`0x02`) set on [`PathsFlightCard::kind_flags`] for reusable `*.cmake` modules.
 *
 * # Value & Invariants
 * - Single-bit flag (`1 << 1`), disjoint from sibling `PATHS_FLAG_*` bit positions.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0604 | Tryte5 243/0xF3 Halt | NULL:HALT]`: verified in `paths_self_audit`.
 */                                                                                                                  // | || [O.3] DOC_F02   ||
pub const PATHS_FLAG_CMAKE: u8 = 0x02;                                                                               // | || [PIN] FLG_02    ||
/**
 * Bitflag (`0x04`) set on [`PathsFlightCard::kind_flags`] for `validator/templates/` paths.
 *
 * # Value & Invariants
 * - Single-bit flag (`1 << 2`), set whenever [`is_templates_dir_path`] returns `true`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0604 | Tryte5 243/0xF3 Halt | NULL:HALT]`: verified in `paths_self_audit`.
 */                                                                                                                  // | || [O.3] DOC_F04   ||
pub const PATHS_FLAG_TEMPLATES: u8 = 0x04;                                                                           // | || [PIN] FLG_04    ||
/**
 * Bitflag (`0x08`) set on [`PathsFlightCard::kind_flags`] for C/C++ sub-orchestrator headers.
 *
 * # Value & Invariants
 * - Single-bit flag (`1 << 3`), set whenever [`is_c_sub_orchestrator_path`] returns `true`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0604 | Tryte5 243/0xF3 Halt | NULL:HALT]`: verified in `paths_self_audit`.
 */                                                                                                                  // | || [O.3] DOC_F08   ||
pub const PATHS_FLAG_C_SUB_ORCH: u8 = 0x08;                                                                          // | || [PIN] FLG_08    ||
/**
 * Bitflag (`0x10`) set on [`PathsFlightCard::kind_flags`] for POSIX/Bash `.sh`/`.bash` scripts.
 *
 * # Value & Invariants
 * - Single-bit flag (`1 << 4`), set whenever [`is_shell_script_path`] returns `true`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0604 | Tryte5 243/0xF3 Halt | NULL:HALT]`: verified in `paths_self_audit`.
 */                                                                                                                  // | || [O.3] DOC_F10   ||
pub const PATHS_FLAG_SHELL: u8 = 0x10;                                                                               // | || [PIN] FLG_10    ||
/**
 * Bitflag (`0x20`) set on [`PathsFlightCard::kind_flags`] for strict RFC-8259 `.json` files.
 *
 * # Value & Invariants
 * - Single-bit flag (`1 << 5`), set whenever [`is_json_path`] returns `true`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0604 | Tryte5 243/0xF3 Halt | NULL:HALT]`: verified in `paths_self_audit`.
 */                                                                                                                  // | || [O.3] DOC_F20   ||
pub const PATHS_FLAG_JSON: u8 = 0x20;                                                                                // | || [PIN] FLG_20    ||
/**
 * Bitflag (`0x40`) set on [`PathsFlightCard::kind_flags`] for JSONC configuration targets.
 *
 * # Value & Invariants
 * - Single-bit flag (`1 << 6`), set whenever [`is_jsonc_path`] returns `true`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0604 | Tryte5 243/0xF3 Halt | NULL:HALT]`: verified in `paths_self_audit`.
 */                                                                                                                  // | || [O.3] DOC_F40   ||
pub const PATHS_FLAG_JSONC: u8 = 0x40;                                                                             // ==| || [PIN] FLG_40    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Quad-State Status, 20B Flight Card, 16B Proof Sheet & Diagnostic Presets | Z=0 ONTOLOGY ]--------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `PathsStatus`, 20B `PathsFlightCard`, 16B `PathsProofSheet` & `DIAG_PATHS_*` re-exports.    | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Binds deterministic path-kind flags and traversal rejection onto fixed stack PODs & DAR codes.      | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `O.4.1` defines enum & 20B/16B PODs; `O.4.2` re-exports `E-CORE-0601..0604` from `crate::error`.    | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Quad-State PathsStatus, 20B Flight Card & 16B Proof Sheet ([MIN/REQ]) ]---------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: PathsStatus Enum & 20B PathsFlightCard POD ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
/**
 * Quad-state T4 outcome governing `common::paths` classification and safety guards.
 *
 * # Variants
 * - `Proceed (+1)`: well-formed path within depth bounds and zero parent `..` traversal.
 * - `Await (0)`: optional path absent (`None`) resting calmly at `Tryte5 245`.
 * - `Rollback (-1)`: empty path or component depth exceeding `64`.
 * - `Halt (-2)`: parent `..` traversal or downward seal/self-audit trip.
 *
 * # ABI & Memory Layout
 * - `#[repr(i8)]`, exact size `1` byte, alignment `1` (pinned in Block 4 `A.1`).
 *
 * # Invariants
 * - Discriminants match the universal Track 0 T4 lattice (`+1`, `0`, `-1`, `-2`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0601 | Tryte5 255/0xFF NullSentinel | NULL:HALT]`: parent `..` traversal.
 * - `[E-CORE-0602 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: empty path target string.
 * - `[E-CORE-0603 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: depth exceeds `64`.
 * - `[E-CORE-0604 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Rung-1 seal or self-audit trip.
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum PathsStatus {                                                                                               // | || [O.4] ST_DEF    ||
    /**
     * Well-formed path cleared for downstream auditing (`+1:PROCEED`).
     */                                                                                                              // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /**
     * Optional path slot absent resting calmly at standby (`0:AWAIT`).
     */                                                                                                              // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /**
     * Empty path (`0602`) or component depth overflow (`0603`) (`-1:ROLLBACK`).
     */                                                                                                              // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /**
     * Parent `..` traversal (`0601`) or self-audit trip (`0604`) (`NULL:HALT`).
     */                                                                                                              // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/**
 * Fixed 20-byte `#[repr(C)]` zero-padding Flight Card POD emitted by Block 5 `C.1`.
 *
 * # Fields
 * - `rev`, `baton_mask`, `comp_count`: ABI rev (`5`), earned baton (`0x02`), component count.
 * - `dar_code`, `kind_flags`, `tryte5_trunk`: DAR subcode (`0 | 601..=604`), class bitmask, tag.
 * - `macro_cpi`, `micro_si`, `has_ext`, `reserved`: dual-rail T4 verdicts, extension flag, pad.
 *
 * # ABI & Memory Layout
 * - `#[repr(C)]`, exact size `20` bytes, alignment `4`, zero hidden padding:
 *   `4 + 4 + 4 + 2 + 1 + 1 + 1 + 1 + 1 + 1 = 20` bytes (pinned statically in Block 4 `A.1`).
 *
 * # Invariants
 * - `baton_mask == PATHS_BATON_BIT` iff `macro_cpi == 1 && micro_si >= 0 && dar_code == 0`.
 * - `reserved` is always `0`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0601..0604 | Tryte5 243..255]`: carried in `dar_code` and `tryte5_trunk`.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct PathsFlightCard {                                                                                         // | || [O.4] FC_DEF    ||
    /**
     * Interface revision stamped by preflight (`PATHS_REV == 5`).
     */                                                                                                              // | || [O.4] FC_F1     ||
    pub rev: u32,                                                                                                    // | || [POD] REV       ||
    /**
     * Earned Rung-2B baton (`PATHS_BATON_BIT = 0x02`) when `>= 0:AWAIT`, else `0x00`.
     */                                                                                                              // | || [O.4] FC_F2     ||
    pub baton_mask: u32,                                                                                             // | || [POD] BATON     ||
    /**
     * Observed path component count (`0` when absent or empty).
     */                                                                                                              // | || [O.4] FC_F3     ||
    pub comp_count: u32,                                                                                             // | || [POD] COMPS     ||
    /**
     * Module DAR subcode (`0` when clean, or `601..=604` matching `E-CORE-0601..0604`).
     */                                                                                                              // | || [O.4] FC_F4     ||
    pub dar_code: u16,                                                                                               // | || [POD] DAR_CODE  ||
    /**
     * Bitmask of matched path classes (`0x01` Cargo, `0x02` CMake, `0x04` Templates,
     * `0x08` CSubOrch, `0x10` Shell, `0x20` Json, `0x40` Jsonc).
     */                                                                                                              // | || [O.4] FC_F5     ||
    pub kind_flags: u8,                                                                                              // | || [POD] FLAGS     ||
    /**
     * Active Track 0 Tryte5 sentinel trunk byte (`243..=255`).
     */                                                                                                              // | || [O.4] FC_F6     ||
    pub tryte5_trunk: u8,                                                                                            // | || [POD] TRYTE5    ||
    /**
     * Macro `CPI-` ground clarity (`+1` clear, `-2` tripwire).
     */                                                                                                              // | || [O.4] FC_F7     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /**
     * Micro `-SI` verdict (`+1/0/-1/-2` matching [`PathsStatus`]).
     */                                                                                                              // | || [O.4] FC_F8     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /**
     * Extension presence indicator (`1` when path carries a non-empty extension, else `0`).
     */                                                                                                              // | || [O.4] FC_F9     ||
    pub has_ext: u8,                                                                                                 // | || [POD] HAS_EXT   ||
    /**
     * Explicit zero alignment pad byte locking exact 20-byte C-ABI size (`0`).
     */                                                                                                              // | || [O.4] FC_F10    ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
// || | - - [ Group O.4.1.b: 16-Byte Zero-Padding Rung-2B Proof Sheet POD ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.b   ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Rung-2B Proof Sheet POD synthesized in Block 4 `A.5`.
 *
 * Interlocks downward on sealed Rung 1 (`ERROR_SEALED == 1 && codes_static_proof()`) and
 * synthesizes Sec 1..Sec 4 verdicts once (`1x`) to release or withhold `earned_baton`.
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
 * - `[E-CORE-0601..0604 | Tryte5 243..255]`: surfaced in `escalation_code` on fault.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct PathsProofSheet {                                                                                         // | || [O.4] PS_DEF    ||
    /**
     * Earned Rung-2B baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
     */                                                                                                              // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /**
     * Four-bit pass mask across Sec 1..Sec 4 (`0x000F` when all 4 sections hold).
     */                                                                                                              // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /**
     * Zero when clean, else Rung-2B DAR subcode (`601`, `602`, `603`, or `604`).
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
     * Section 3 live path guard verdict (`+1`, `0`, `-1`, or `-2`).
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
// || | ---[ O.4.2: Canonical Rung-2B Diagnostic Code Re-Exports ([STD]) ]--------------------------------------------  | || [O.4.2] PRESETS ||
// || | - - [ Group O.4.2.a: Traversal, Empty-Path, Depth & Self-Audit Diagnostic Constants ] - - - - - - - - - - - -   | || [GRP] O.4.2.a   ||
/**
 * Re-exports the canonical Rung-2B `common::paths` diagnostic codes from Rung 1 `crate::error`.
 *
 * # Diagnostic & DAR Codes
 * - `DIAG_PATHS_TRAVERSAL`: `[E-CORE-0601 | Tryte5 255/0xFF NullSentinel | NULL:HALT]`
 * - `DIAG_PATHS_EMPTY`: `[E-CORE-0602 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`
 * - `DIAG_PATHS_DEPTH_OVER`: `[E-CORE-0603 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`
 * - `DIAG_PATHS_SELF_AUDIT`: `[E-CORE-0604 | Tryte5 243/0xF3 Halt | NULL:HALT]`
 */                                                                                                                  // | || [O.4] DOC_601   ||
pub use crate::error::{                                                                                              // | || [O.4] D601_1    ||
    DIAG_PATHS_DEPTH_OVER, DIAG_PATHS_EMPTY, DIAG_PATHS_SELF_AUDIT, DIAG_PATHS_TRAVERSAL,                            // | || [O.4] D601_2    ||
};                                                                                                                 // ==| || [O.4] D604_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Keeps file-kind detection uniform so tools never confuse manifests with code modules.  : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Houses extension, Cargo, CMake, Makefile forwarder, C/C++ sub-orchestrator, and  : || [O.5] INTERMED  ||
// ||   :   template directory predicates cleanly in Rung 2B (`0x02`) alongside 20B/16B PODs & `E-CORE-0601..0604`.     : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep parallel Rung-2B leaf interlocking downward on `ERROR_SEALED`  : || [O.5] ENGINE    ||
// ||   :   with zero upward dependencies and fail-closed `Component::ParentDir` traversal rejection.                   : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | repr_c=true | zero_unsafe=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=5 | groups=6                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Path, Manifest & Template Classifiers     | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Ext & Tpl | [B.2] Manifests | [B.3] Status Eval | [B.4] WHY & Contract        || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]-----+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] Ext & Templates : `lower_extension`, `has_parent_traversal` & template predicates. | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Manifests/Orchs : Cargo, CMake, Makefile forwarder & C/C++ sub-orchestrator rules. | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Path Evaluator  : `eval_path_target_status` mapping paths onto `PathsStatus`.      | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate: Pure Y-Space path classifier free of disk I/O or tests.          | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Extension Normalization, Traversal Guard & Template Detection | Z=0 PATH_CORE ]---------------+ || [B.1] PATH_CORE ||
// || | DOC: WHAT - Normalizes file extensions, rejects parent `..` segments, and detects `validator/templates/` paths. | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Shared normalization and template-dir detection keep scope routing and bundle discovery consistent. | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Inspects `Path::extension` and `Path::components` without touching the OS filesystem.               | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Extension, Traversal & Template Buffer Predicates ([MIN/REQ]) ]------------------------------------ | || [B.1.1] CORE_FN ||
// || | - - [ Group B.1.1.a: Lowercase Extension, ParentDir Guard & Living Template Rules ] - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
/**
 * Returns the lowercase file extension (without leading dot), or `""` when absent.
 *
 * # Arguments
 * - `path`: Filesystem path whose trailing extension is normalized.
 *
 * # Returns
 * - Owned ASCII-lowercased extension `String`, or an empty `String` if `path` has no UTF-8
 *   extension.
 *
 * # Panics & Invariants
 * - Never panics; performs zero filesystem I/O.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0604 | Tryte5 243/0xF3 Halt | NULL:HALT]`: normalization verified in self-audit.
 */                                                                                                                  // | || [B.1] DOC_EXT   ||
#[must_use]                                                                                                          // | || [B.1] MU_EXT    ||
pub fn lower_extension(path: &Path) -> String {                                                                      // | || [B.1] FN_EXT    ||
    path.extension()                                                                                                 // | || [B.1] EXT_1     ||
        .and_then(|s| s.to_str())                                                                                    // | || [B.1] EXT_2     ||
        .map(str::to_ascii_lowercase)                                                                                // | || [B.1] EXT_3     ||
        .unwrap_or_default()                                                                                       // ==| || [B.1] EXT_RET   ||
}                                                                                                                    // | || [B.1] FN_EXTE   ||
/**
 * Returns `true` when `path` contains a `..` (`Component::ParentDir`) traversal segment.
 *
 * # Arguments
 * - `path`: Candidate relative or absolute filesystem path to inspect.
 *
 * # Returns
 * - `true` iff any path component equals `Component::ParentDir`; otherwise `false`.
 *
 * # Panics & Invariants
 * - Never panics; zero disk I/O, linear over `path.components()`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0601 | Tryte5 255/0xFF NullSentinel | NULL:HALT]`: `true` triggers traversal halt.
 */                                                                                                                  // | || [B.1] DOC_TRV   ||
#[must_use]                                                                                                          // | || [B.1] MU_TRV    ||
pub fn has_parent_traversal(path: &Path) -> bool {                                                                   // | || [B.1] FN_TRV    ||
    path.components().any(|c| matches!(c, Component::ParentDir))                                                   // ==| || [B.1] TRV_RET   ||
}                                                                                                                    // | || [B.1] FN_TRVE   ||
/**
 * Returns `true` when `path` resides inside a `validator/templates/` directory tree.
 *
 * # Arguments
 * - `path`: Target path checked for ordered `validator` followed by `templates` components.
 *
 * # Returns
 * - `true` when case-insensitive `"validator"` precedes `"templates"` in `path`; else `false`.
 *
 * # Panics & Invariants
 * - Never panics; pure in-memory component scan setting [`PATHS_FLAG_TEMPLATES`].
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0604 | Tryte5 243/0xF3 Halt | NULL:HALT]`: template routing checked in self-audit.
 */                                                                                                                  // | || [B.1] DOC_TPL   ||
#[must_use]                                                                                                          // | || [B.1] MU_TPL    ||
pub fn is_templates_dir_path(path: &Path) -> bool {                                                                  // | || [B.1] FN_TPL    ||
    let mut saw_validator = false;                                                                                   // | || [B.1] TPL_V     ||
    for comp in path.components() {                                                                                  // | || [B.1] TPL_LP    ||
        let name = comp.as_os_str().to_str().unwrap_or("");                                                          // | || [B.1] TPL_NM    ||
        if name.eq_ignore_ascii_case("validator") {                                                                  // | || [B.1] TPL_IF1   ||
            saw_validator = true;                                                                                    // | || [B.1] TPL_SET   ||
        } else if name.eq_ignore_ascii_case("templates") && saw_validator {                                          // | || [B.1] TPL_IF2   ||
            return true;                                                                                             // | || [B.1] TPL_HIT   ||
        }                                                                                                            // | || [B.1] TPL_IE    ||
    }                                                                                                                // | || [B.1] TPL_LPE   ||
    false                                                                                                          // ==| || [B.1] TPL_RET   ||
}                                                                                                                    // | || [B.1] FN_TPLE   ||
/**
 * Returns `true` when `path` or `text` identifies a living `v0.2.0` template schema buffer.
 *
 * # Arguments
 * - `path`: Target file path checked via [`is_templates_dir_path`].
 * - `text`: Raw file text inspected for `schema_tier=template_schema`.
 *
 * # Returns
 * - `true` when either `text` declares `schema_tier=template_schema` or `path` sits inside
 *   `validator/templates/`; otherwise `false`.
 *
 * # Panics & Invariants
 * - Never panics; zero heap allocation.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0604 | Tryte5 243/0xF3 Halt | NULL:HALT]`: template detection checked in audit.
 */                                                                                                                  // | || [B.1] DOC_TSB   ||
#[must_use]                                                                                                          // | || [B.1] MU_TSB    ||
pub fn is_template_schema_buffer(path: &Path, text: &str) -> bool {                                                  // | || [B.1] FN_TSB    ||
    text.contains("schema_tier=template_schema") || is_templates_dir_path(path)                                    // ==| || [B.1] TSB_RET   ||
}                                                                                                                    // | || [B.1] FN_TSBE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Cargo, CMake, Makefile Forwarder & C/C++ Sub-Orchestrator Predicates | Z=0 CLASSIFIERS ]----+ || [B.2] MANIFESTS ||
// || | DOC: WHAT - Classifies Cargo manifests/configs, CMake modules, Makefile forwarders & C/C++ sub-orchestrators.   | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Single source of truth for `fmt/profiles.rs`, `core.rs`, and every language/framework auditor.      | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Case-insensitive filename and contract-marker checks with zero disk I/O or upward imports.          | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Format & Class-B Subclass Path Recognizers ([MIN/REQ]) ]------------------------------------------- | || [B.2.1] CLS_FNS ||
// || | - - [ Group B.2.1.a: Cargo, CMake, Makefile Forwarder & C/C++ Sub-Orchestrator Rules ] - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
/**
 * Returns `true` for a Cargo workspace configuration manifest (`.cargo/config.toml` or templates).
 *
 * # Arguments
 * - `path`: Target path inspected for `.cargo/config.toml` or `*_cargo_config.toml` templates.
 *
 * # Returns
 * - `true` when `path` matches a Cargo workspace configuration manifest; otherwise `false`.
 *
 * # Panics & Invariants
 * - Never panics; case-insensitive ASCII filename and component check with zero disk I/O.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0604 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Cargo config match verified in audit.
 */                                                                                                                  // | || [B.2] DOC_CFG   ||
#[must_use]                                                                                                          // | || [B.2] MU_CFG    ||
pub fn is_cargo_config_toml_path(path: &Path) -> bool {                                                              // | || [B.2] FN_CFG    ||
    let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");                                              // | || [B.2] CFG_NM    ||
    if name.eq_ignore_ascii_case("opening_block_cargo_config.toml")                                                  // | || [B.2] CFG_T1    ||
        || name.eq_ignore_ascii_case("body_block_cargo_config.toml")                                                 // | || [B.2] CFG_T2    ||
        || name.eq_ignore_ascii_case("audit_block_cargo_config.toml")                                                // | || [B.2] CFG_T3    ||
        || name.eq_ignore_ascii_case("closing_block_cargo_config.toml")                                              // | || [B.2] CFG_T4    ||
    {                                                                                                                // | || [B.2] CFG_OB    ||
        return true;                                                                                                 // | || [B.2] CFG_HIT   ||
    }                                                                                                                // | || [B.2] CFG_OE    ||
    let has_dot_cargo = path.components().any(|c| {                                                                  // | || [B.2] CFG_DC1   ||
        c.as_os_str()                                                                                                // | || [B.2] CFG_DC2   ||
            .to_str()                                                                                                // | || [B.2] CFG_DC3   ||
            .is_some_and(|s| s.eq_ignore_ascii_case(".cargo"))                                                       // | || [B.2] CFG_DC4   ||
    });                                                                                                              // | || [B.2] CFG_DCE   ||
    has_dot_cargo && name.eq_ignore_ascii_case("config.toml")                                                      // ==| || [B.2] CFG_RET   ||
}                                                                                                                    // | || [B.2] FN_CFGE   ||
/**
 * Returns `true` for a Cargo crate manifest (`Cargo.toml` or Cargo manifest templates).
 *
 * # Arguments
 * - `path`: Target path whose filename is checked against `Cargo.toml` and `*_cargo.toml`.
 *
 * # Returns
 * - `true` for Cargo crate manifests and their living templates; otherwise `false`.
 *
 * # Panics & Invariants
 * - Never panics; zero heap allocation, case-insensitive ASCII filename match.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0604 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Cargo manifest check verified in audit.
 */                                                                                                                  // | || [B.2] DOC_MAN   ||
#[must_use]                                                                                                          // | || [B.2] MU_MAN    ||
pub fn is_cargo_manifest_toml_path(path: &Path) -> bool {                                                            // | || [B.2] FN_MAN    ||
    let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");                                              // | || [B.2] MAN_NM    ||
    name.eq_ignore_ascii_case("Cargo.toml")                                                                          // | || [B.2] MAN_1     ||
        || name.eq_ignore_ascii_case("opening_block_cargo.toml")                                                     // | || [B.2] MAN_2     ||
        || name.eq_ignore_ascii_case("body_block_cargo.toml")                                                        // | || [B.2] MAN_3     ||
        || name.eq_ignore_ascii_case("audit_block_cargo.toml")                                                       // | || [B.2] MAN_4     ||
        || name.eq_ignore_ascii_case("closing_block_cargo.toml")                                                   // ==| || [B.2] MAN_RET   ||
}                                                                                                                    // | || [B.2] FN_MANE   ||
/**
 * Returns `true` when `path` uses Cargo-strict manifest or workspace config TOML syntax.
 *
 * # Arguments
 * - `path`: Target path checked via [`is_cargo_manifest_toml_path`] and
 *   [`is_cargo_config_toml_path`].
 *
 * # Returns
 * - `true` if `path` is any Cargo-strict TOML file (`PATHS_FLAG_CARGO`); otherwise `false`.
 *
 * # Panics & Invariants
 * - Never panics; pure boolean disjunction over in-memory path checks.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0604 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Cargo strict routing checked in audit.
 */                                                                                                                  // | || [B.2] DOC_STR   ||
#[must_use]                                                                                                          // | || [B.2] MU_STR    ||
pub fn is_cargo_strict_toml_path(path: &Path) -> bool {                                                              // | || [B.2] FN_STR    ||
    is_cargo_manifest_toml_path(path) || is_cargo_config_toml_path(path)                                           // ==| || [B.2] STR_RET   ||
}                                                                                                                    // | || [B.2] FN_STRE   ||
/**
 * Returns `true` for reusable CMake modules (`*.cmake`, excluding root orchestrator templates).
 *
 * # Arguments
 * - `path`: Target path inspected for reusable `.cmake` module filenames.
 *
 * # Returns
 * - `true` for reusable `*.cmake` modules (`PATHS_FLAG_CMAKE`); `false` for `CMakeLists.txt`,
 *   `cmake.slate`, and root single-block `.cmake` orchestrator templates.
 *
 * # Panics & Invariants
 * - Never panics; zero heap allocation, case-insensitive ASCII check.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0604 | Tryte5 243/0xF3 Halt | NULL:HALT]`: CMake module routing checked in audit.
 */                                                                                                                  // | || [B.2] DOC_CMK   ||
#[must_use]                                                                                                          // | || [B.2] MU_CMK    ||
pub fn is_cmake_module_path(path: &Path) -> bool {                                                                   // | || [B.2] FN_CMK    ||
    let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");                                              // | || [B.2] CMK_NM    ||
    if name.eq_ignore_ascii_case("CMakeLists.txt")                                                                   // | || [B.2] CMK_1     ||
        || name.eq_ignore_ascii_case("cmake.slate")                                                                  // | || [B.2] CMK_2     ||
        || name.eq_ignore_ascii_case("metadata_block.cmake")                                                         // | || [B.2] CMK_3     ||
        || name.eq_ignore_ascii_case("opening_block.cmake")                                                          // | || [B.2] CMK_4     ||
        || name.eq_ignore_ascii_case("body_block.cmake")                                                             // | || [B.2] CMK_5     ||
        || name.eq_ignore_ascii_case("audit_block.cmake")                                                            // | || [B.2] CMK_6     ||
        || name.eq_ignore_ascii_case("closing_block.cmake")                                                          // | || [B.2] CMK_7     ||
    {                                                                                                                // | || [B.2] CMK_OB    ||
        return false;                                                                                                // | || [B.2] CMK_NO    ||
    }                                                                                                                // | || [B.2] CMK_OE    ||
    path.extension()                                                                                                 // | || [B.2] CMK_E1    ||
        .and_then(|s| s.to_str())                                                                                    // | || [B.2] CMK_E2    ||
        .is_some_and(|e| e.eq_ignore_ascii_case("cmake"))                                                          // ==| || [B.2] CMK_RET   ||
}                                                                                                                    // | || [B.2] FN_CMKE   ||
/**
 * Returns `true` when `path` or `text` represents a Class B root Makefile forwarder.
 *
 * # Arguments
 * - `path`: Target Makefile path checked for `"forwarder"` in its filename.
 * - `text`: Raw file content checked for `makefile_*.forwarder` or `gnu_makefile_forwarder`.
 *
 * # Returns
 * - `true` when `path` or `text` identifies a root Makefile forwarder; otherwise `false`.
 *
 * # Panics & Invariants
 * - Never panics; zero filesystem I/O.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0604 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Makefile forwarder checked in audit.
 */                                                                                                                  // | || [B.2] DOC_MK    ||
#[must_use]                                                                                                          // | || [B.2] MU_MK     ||
pub fn is_makefile_forwarder_path(path: &Path, text: &str) -> bool {                                                 // | || [B.2] FN_MK     ||
    let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");                                              // | || [B.2] MK_NM     ||
    name.to_ascii_lowercase().contains("forwarder")                                                                  // | || [B.2] MK_1      ||
        || text.contains("makefile_opening.forwarder")                                                               // | || [B.2] MK_2      ||
        || text.contains("makefile_body.forwarder")                                                                  // | || [B.2] MK_3      ||
        || text.contains("makefile_audit.forwarder")                                                                 // | || [B.2] MK_4      ||
        || text.contains("makefile_closing.forwarder")                                                               // | || [B.2] MK_5      ||
        || text.contains("gnu_makefile_forwarder")                                                                 // ==| || [B.2] MK_RET    ||
}                                                                                                                    // | || [B.2] FN_MKE    ||
/**
 * Returns `true` when `path` or `text` represents a Class B C/C++ split-guard sub-orchestrator.
 *
 * Matches `*_sub_orchestrator.{h,hpp}` filenames and `c_*.sub_orchestrator` /
 * `cpp_*.sub_orchestrator` / `class=c_sub_orchestrator` contract declarations.
 *
 * # Arguments
 * - `path`: Target header path checked for `_sub_orchestrator.` in its filename.
 * - `text`: Raw header content checked for C/C++ sub-orchestrator class contracts.
 *
 * # Returns
 * - `true` when `path` or `text` denotes a C/C++ sub-orchestrator (`PATHS_FLAG_C_SUB_ORCH`);
 *   otherwise `false`.
 *
 * # Panics & Invariants
 * - Never panics; pure in-memory ASCII substring inspection.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0604 | Tryte5 243/0xF3 Halt | NULL:HALT]`: sub-orchestrator checked in audit.
 */                                                                                                                  // | || [B.2] DOC_CSO   ||
#[must_use]                                                                                                          // | || [B.2] MU_CSO    ||
pub fn is_c_sub_orchestrator_path(path: &Path, text: &str) -> bool {                                                 // | || [B.2] FN_CSO    ||
    let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");                                              // | || [B.2] CSO_NM    ||
    let low = name.to_ascii_lowercase();                                                                             // | || [B.2] CSO_LO    ||
    low.contains("_sub_orchestrator.")                                                                               // | || [B.2] CSO_1     ||
        || text.contains("c_opening.sub_orchestrator")                                                               // | || [B.2] CSO_2     ||
        || text.contains("c_body.sub_orchestrator")                                                                  // | || [B.2] CSO_3     ||
        || text.contains("c_audit.sub_orchestrator")                                                                 // | || [B.2] CSO_4     ||
        || text.contains("c_closing.sub_orchestrator")                                                               // | || [B.2] CSO_5     ||
        || text.contains("cpp_opening.sub_orchestrator")                                                             // | || [B.2] CSO_6     ||
        || text.contains("cpp_body.sub_orchestrator")                                                                // | || [B.2] CSO_7     ||
        || text.contains("cpp_audit.sub_orchestrator")                                                               // | || [B.2] CSO_8     ||
        || text.contains("cpp_closing.sub_orchestrator")                                                             // | || [B.2] CSO_9     ||
        || text.contains("class=c_sub_orchestrator")                                                                 // | || [B.2] CSO_10    ||
        || text.contains("class=cpp_sub_orchestrator")                                                             // ==| || [B.2] CSO_RET   ||
}                                                                                                                    // | || [B.2] FN_CSOE   ||
/**
 * Returns `true` when `path` uses a POSIX/Bash shell script extension (`.sh` or `.bash`).
 *
 * Routes executable shell scripts to `MetadataFileKind::Shell` (`ClosedOptionAVault` with bare
 * Line-1 `#!/usr/bin/env bash` shebang support) and sets [`PATHS_FLAG_SHELL`] (`0x10`).
 *
 * # Arguments
 * - `path`: Target path whose lowercase extension is tested against `"sh"` and `"bash"`.
 *
 * # Returns
 * - `true` iff `lower_extension(path)` equals `"sh"` or `"bash"`; otherwise `false`.
 *
 * # Panics & Invariants
 * - Never panics; zero disk I/O.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0601 | Tryte5 255/0xFF NullSentinel | NULL:HALT]`: parent `..` still halts.
 * - `[E-META-0104 | Tryte5 243/0xF3 Halt | NULL:HALT]`: shell files bypass passive W^X `#!`.
 */                                                                                                                  // | || [B.2] DOC_SH    ||
#[must_use]                                                                                                          // | || [B.2] MU_SH     ||
pub fn is_shell_script_path(path: &Path) -> bool {                                                                   // | || [B.2] FN_SH     ||
    matches!(lower_extension(path).as_str(), "sh" | "bash")                                                        // ==| || [B.2] SH_RET    ||
}                                                                                                                    // | || [B.2] FN_SHE    ||
/**
 * Returns `true` when `path` targets a JSONC configuration file (`.jsonc`, `devcontainer.json`,
 * `tsconfig.json`, `jsconfig.json`, or `.vscode/<file>.json`).
 *
 * Routes comment-bearing JSON configurations to `MetadataFileKind::Jsonc` (`OpenTaggedBorder`
 * using inside-root `100`-col `//` beams) and sets [`PATHS_FLAG_JSONC`] (`0x40`).
 *
 * # Arguments
 * - `path`: Target path inspected for `.jsonc` or known JSONC configuration filenames/folders.
 *
 * # Returns
 * - `true` when `path` is classified as JSONC; otherwise `false`.
 *
 * # Panics & Invariants
 * - Never panics; mutually exclusive with [`is_json_path`].
 *
 * # Diagnostic & DAR Codes
 * - `[E-META-0102 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: pre-root or block comments.
 */                                                                                                                  // | || [B.2] DOC_JC    ||
#[must_use]                                                                                                          // | || [B.2] MU_JC     ||
pub fn is_jsonc_path(path: &Path) -> bool {                                                                          // | || [B.2] FN_JC     ||
    if lower_extension(path) == "jsonc" {                                                                            // | || [B.2] JC_EXT    ||
        return true;                                                                                                 // | || [B.2] JC_T1     ||
    }                                                                                                                // | || [B.2] JC_E1     ||
    let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");                                              // | || [B.2] JC_NM     ||
    let low = name.to_ascii_lowercase();                                                                             // | || [B.2] JC_LO     ||
    if matches!(low.as_str(), "devcontainer.json" | "tsconfig.json" | "jsconfig.json") {                             // | || [B.2] JC_KN     ||
        return true;                                                                                                 // | || [B.2] JC_T2     ||
    }                                                                                                                // | || [B.2] JC_E2     ||
    let has_vscode = path.components().any(|c| {                                                                     // | || [B.2] JC_VS0    ||
        c.as_os_str().to_str().is_some_and(|s| s.eq_ignore_ascii_case(".vscode"))                                    // | || [B.2] JC_VS1    ||
    });                                                                                                              // | || [B.2] JC_VS2    ||
    has_vscode && lower_extension(path) == "json"                                                                  // ==| || [B.2] JC_RET    ||
}                                                                                                                    // | || [B.2] FN_JCE    ||
/**
 * Returns `true` when `path` targets a strict RFC-8259 `.json` file (excluding JSONC targets).
 *
 * Routes commentless JSON contracts and SSOT registries to `MetadataFileKind::Json`
 * (`StructuredJsonObject` with `"block_1_metadata".."block_5_closing"`) and sets
 * [`PATHS_FLAG_JSON`] (`0x20`).
 *
 * # Arguments
 * - `path`: Target path checked for `.json` extension with `!is_jsonc_path(path)`.
 *
 * # Returns
 * - `true` iff `path` is a strict RFC-8259 `.json` file; otherwise `false`.
 *
 * # Panics & Invariants
 * - Never panics; strictly disjoint from [`is_jsonc_path`].
 *
 * # Diagnostic & DAR Codes
 * - `[E-META-0102 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: comments inside pure JSON.
 * - `[E-META-0104 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `#!` shebang on pure JSON Line 1.
 */                                                                                                                  // | || [B.2] DOC_JS    ||
#[must_use]                                                                                                          // | || [B.2] MU_JS     ||
pub fn is_json_path(path: &Path) -> bool {                                                                           // | || [B.2] FN_JS     ||
    lower_extension(path) == "json" && !is_jsonc_path(path)                                                        // ==| || [B.2] JS_RET    ||
}                                                                                                                    // | || [B.2] FN_JSE    ||
/**
 * Returns `true` when `path` targets a NASM/Intel assembly source or include (`.asm`, `.nasm`,
 * `.inc`).
 *
 * # Arguments
 * - `path`: Target path whose lowercase extension is tested.
 *
 * # Returns
 * - `true` iff `lower_extension(path)` is `"asm"`, `"nasm"`, or `"inc"`.
 *
 * # Panics & Invariants
 * - Never panics; zero disk I/O; disjoint from [`is_gas_asm_path`].
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1301 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: NASM assembly routing.
 */                                                                                                                  // | || [B.2] DOC_NASM  ||
#[must_use]                                                                                                          // | || [B.2] MU_NASM   ||
pub fn is_nasm_asm_path(path: &Path) -> bool {                                                                       // | || [B.2] FN_NASM   ||
    matches!(lower_extension(path).as_str(), "asm" | "nasm" | "inc")                                               // ==| || [B.2] NASM_RET  ||
}                                                                                                                    // | || [B.2] FN_NASME  ||
/**
 * Returns `true` when `path` targets a GNU Assembler source (`.s` or `.S`).
 *
 * # Arguments
 * - `path`: Target path whose lowercase extension is tested.
 *
 * # Returns
 * - `true` iff `lower_extension(path)` equals `"s"`.
 *
 * # Panics & Invariants
 * - Never panics; zero disk I/O; disjoint from [`is_nasm_asm_path`].
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1301 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: GNU GAS assembly routing.
 */                                                                                                                  // | || [B.2] DOC_GAS   ||
#[must_use]                                                                                                          // | || [B.2] MU_GAS    ||
pub fn is_gas_asm_path(path: &Path) -> bool {                                                                        // | || [B.2] FN_GAS    ||
    lower_extension(path) == "s"                                                                                   // ==| || [B.2] GAS_RET   ||
}                                                                                                                    // | || [B.2] FN_GASE   ||
/**
 * Returns `true` when `path` targets any supported assembly source (`.asm`, `.nasm`, `.inc`,
 * `.s`, or `.S`).
 *
 * # Arguments
 * - `path`: Target path classified via [`is_nasm_asm_path`] or [`is_gas_asm_path`].
 *
 * # Returns
 * - `true` iff `path` is a NASM or GNU GAS assembly file.
 *
 * # Panics & Invariants
 * - Never panics; zero disk I/O.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1301 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: unified assembly routing.
 */                                                                                                                  // | || [B.2] DOC_ASM   ||
#[must_use]                                                                                                          // | || [B.2] MU_ASM    ||
pub fn is_asm_path(path: &Path) -> bool {                                                                            // | || [B.2] FN_ASM    ||
    is_nasm_asm_path(path) || is_gas_asm_path(path)                                                                // ==| || [B.2] ASM_RET   ||
}                                                                                                                    // | || [B.2] FN_ASME   ||
/**
 * Returns `true` when `path` targets a GNU `ld` / LLVM `lld` linker script (`.ld` or `.lds`).
 *
 * # Arguments
 * - `path`: Target path whose lowercase extension is tested.
 *
 * # Returns
 * - `true` iff `lower_extension(path)` is `"ld"` or `"lds"`.
 *
 * # Panics & Invariants
 * - Never panics; zero disk I/O.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1401 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: linker script routing.
 */                                                                                                                  // | || [B.2] DOC_LD    ||
#[must_use]                                                                                                          // | || [B.2] MU_LD     ||
pub fn is_linker_script_path(path: &Path) -> bool {                                                                  // | || [B.2] FN_LD     ||
    matches!(lower_extension(path).as_str(), "ld" | "lds")                                                         // ==| || [B.2] LD_RET    ||
}                                                                                                                    // | || [B.2] FN_LDE    ||
/**
 * Returns `true` when `path` targets a systemd unit file (`.service`, `.timer`, `.socket`,
 * `.target`, `.path`, or `.mount`).
 *
 * # Arguments
 * - `path`: Target path whose lowercase extension is tested.
 *
 * # Returns
 * - `true` iff `lower_extension(path)` matches a supported systemd unit suffix.
 *
 * # Panics & Invariants
 * - Never panics; zero disk I/O.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1501 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: systemd unit routing.
 */                                                                                                                  // | || [B.2] DOC_SYS   ||
#[must_use]                                                                                                          // | || [B.2] MU_SYS    ||
pub fn is_systemd_unit_path(path: &Path) -> bool {                                                                   // | || [B.2] FN_SYS    ||
    matches!(                                                                                                        // | || [B.2] SYS_M0    ||
        lower_extension(path).as_str(),                                                                              // | || [B.2] SYS_M1    ||
        "service" | "timer" | "socket" | "target" | "path" | "mount"                                                 // | || [B.2] SYS_M2    ||
    )                                                                                                              // ==| || [B.2] SYS_RET   ||
}                                                                                                                    // | || [B.2] FN_SYSE   ||
/**
 * Returns `true` when `path` targets a YAML configuration or workflow file (`.yaml` or `.yml`).
 *
 * # Arguments
 * - `path`: Target path whose lowercase extension is tested.
 *
 * # Returns
 * - `true` iff `lower_extension(path)` is `"yaml"` or `"yml"`.
 *
 * # Panics & Invariants
 * - Never panics; zero disk I/O.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1601 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: YAML routing.
 */                                                                                                                  // | || [B.2] DOC_YML   ||
#[must_use]                                                                                                          // | || [B.2] MU_YML    ||
pub fn is_yaml_path(path: &Path) -> bool {                                                                           // | || [B.2] FN_YML    ||
    matches!(lower_extension(path).as_str(), "yaml" | "yml")                                                       // ==| || [B.2] YML_RET   ||
}                                                                                                                    // | || [B.2] FN_YMLE   ||
/**
 * Returns `true` when `path` targets an Ollama Modelfile (`.modelfile` or filename `Modelfile*`).
 *
 * # Arguments
 * - `path`: Target path inspected for `.modelfile` suffix or `modelfile` filename prefix.
 *
 * # Returns
 * - `true` iff `path` is an Ollama Modelfile; otherwise `false`.
 *
 * # Panics & Invariants
 * - Never panics; zero disk I/O; case-insensitive ASCII matching.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1701 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Modelfile routing.
 */                                                                                                                  // | || [B.2] DOC_MDF   ||
#[must_use]                                                                                                          // | || [B.2] MU_MDF    ||
pub fn is_modelfile_path(path: &Path) -> bool {                                                                      // | || [B.2] FN_MDF    ||
    if lower_extension(path) == "modelfile" {                                                                        // | || [B.2] MDF_EXT   ||
        return true;                                                                                                 // | || [B.2] MDF_T1    ||
    }                                                                                                                // | || [B.2] MDF_E1    ||
    let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");                                              // | || [B.2] MDF_NM    ||
    let low = name.to_ascii_lowercase();                                                                             // | || [B.2] MDF_LO    ||
    low == "modelfile" || low.starts_with("modelfile.") || low.starts_with("modelfile_")                           // ==| || [B.2] MDF_RET   ||
}                                                                                                                    // | || [B.2] FN_MDFE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Quad-State Path Target Evaluator | Z=0 PROTOCOL SURFACE ]--------------------------------+ || [B.3] DISPATCH  ||
// || | DOC: WHAT - Classifies `Option<&Path>` into `(PathsStatus, comp_count, kind_flags, dar_code)` without disk I/O. | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Separates pure Y-Space path validation from Block 4 Proof Sheets and Block 5 commit gates.          | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Rejects `..` (`0601`), empty paths (`0602`), and depth > 64 (`0603`), returning class flags cleanly.| || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Stack-Only Path Target Evaluator ([STD]) ]--------------------------------------------------------- | || [B.3.1] EVAL_FN ||
// || | - - [ Group B.3.1.a: Traversal-First, Empty & Depth Quad-State Evaluation ] - - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
/**
 * Evaluates an optional [`Path`] into `(PathsStatus, comp_count, kind_flags, dar_code)`.
 *
 * # Arguments
 * - `path`: Optional target path (`None` enters calm standby `0:AWAIT`).
 *
 * # Returns
 * - `(PathsStatus::Await, 0, 0, 0)` on `None`.
 * - `(PathsStatus::Rollback, 0, 0, 602)` on empty path.
 * - `(PathsStatus::Halt, count, 0, 601)` on parent `..` traversal component.
 * - `(PathsStatus::Rollback, count, 0, 603)` when `count > PATHS_MAX_REL_DEPTH` (`64`).
 * - `(PathsStatus::Proceed, count, kind_flags, 0)` on clean paths with matched class flags.
 *
 * # Panics & Invariants
 * - Never panics; clamps component counts via `u32::try_from(...).unwrap_or(u32::MAX)`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0601 | Tryte5 255/0xFF NullSentinel | NULL:HALT]`: parent `..` traversal.
 * - `[E-CORE-0602 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: empty path target string.
 * - `[E-CORE-0603 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: component depth `> 64`.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub fn eval_path_target_status(path: Option<&Path>) -> (PathsStatus, u32, u8, u16) {                                 // | || [B.3] FN_EV     ||
    let Some(p) = path else {                                                                                        // | || [B.3] EV_NONE   ||
        return (PathsStatus::Await, 0, 0, 0);                                                                        // | || [B.3] EV_AW     ||
    };                                                                                                               // | || [B.3] EV_NE     ||
    if p.as_os_str().is_empty() {                                                                                    // | || [B.3] EV_EMP    ||
        return (PathsStatus::Rollback, 0, 0, 602);                                                                   // | || [B.3] EV_602    ||
    }                                                                                                                // | || [B.3] EV_EE     ||
    let count = p.components().count();                                                                              // | || [B.3] EV_CNT    ||
    let count_u32 = u32::try_from(count).unwrap_or(u32::MAX);                                                        // | || [B.3] EV_U32    ||
    if has_parent_traversal(p) {                                                                                     // | || [B.3] EV_TRV    ||
        return (PathsStatus::Halt, count_u32, 0, 601);                                                               // | || [B.3] EV_601    ||
    }                                                                                                                // | || [B.3] EV_TE     ||
    if count > PATHS_MAX_REL_DEPTH {                                                                                 // | || [B.3] EV_DEP    ||
        return (PathsStatus::Rollback, count_u32, 0, 603);                                                           // | || [B.3] EV_603    ||
    }                                                                                                                // | || [B.3] EV_DE     ||
    let mut flags: u8 = 0;                                                                                           // | || [B.3] EV_FL0    ||
    if is_cargo_strict_toml_path(p) { flags |= PATHS_FLAG_CARGO; }                                                   // | || [B.3] EV_FL1    ||
    if is_cmake_module_path(p) { flags |= PATHS_FLAG_CMAKE; }                                                        // | || [B.3] EV_FL2    ||
    if is_templates_dir_path(p) { flags |= PATHS_FLAG_TEMPLATES; }                                                   // | || [B.3] EV_FL3    ||
    if is_c_sub_orchestrator_path(p, "") { flags |= PATHS_FLAG_C_SUB_ORCH; }                                         // | || [B.3] EV_FL4    ||
    if is_shell_script_path(p) { flags |= PATHS_FLAG_SHELL; }                                                        // | || [B.3] EV_FL5    ||
    if is_json_path(p) { flags |= PATHS_FLAG_JSON; }                                                                 // | || [B.3] EV_FL6    ||
    if is_jsonc_path(p) { flags |= PATHS_FLAG_JSONC; }                                                               // | || [B.3] EV_FL7    ||
    (PathsStatus::Proceed, count_u32, flags, 0)                                                                    // ==| || [B.3] EV_OK     ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Keeps Cargo, CMake, Makefile, template, and C header recognition consistent everywhere.: || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Consolidates 10 pure path predicates under Rung 2B (`0x02`) so `fmt/profiles.rs` : || [B.4] INTERMED  ||
// ||   :   and language auditors stop reaching sideways into `auditors/framework/opening` for path classification.     : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-2B `rust_body.lib` boundary (`no_leak=true`) enforcing    : || [B.4] ENGINE    ||
// ||   :   `Component::ParentDir` traversal lockouts (`E-CORE-0601`) and 64-component bounds (`E-CORE-0603`).          : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | archetype=operational | subsystems=3 | zero_deps=true                    : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri | schema_tier=standard                         : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ subsections=3 | groups=3                                                                      : || [B.4] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Rung-2B Paths 4x4 Bench | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Rung-2B Paths DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]-------------------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.lib : Rung-2B path calipers, self-audit, Signal Triad, unit tests & 16B Proof Sheet.       | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 6 compile-time calipers pinning Rung-1 seal, Rev 5, depth 64 & 20B/16B PODs. | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `paths_self_audit` proving all manifest, template & traversal traps.         | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `paths_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP` pointers.        | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Unit Suite  : 4-section `#[cfg(test)]` suite verifying C.2 projection & C.4 commit gates.  | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `paths_static_proof` & `paths_proof_sheet` (16B POD, 1x eval).    | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`AUDIT --> CLOSING`).                  | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED (Clean) | 0:AWAIT (None) | -1:ROLLBACK (0602..0603) | NULL:HALT (0601, 0604).          | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (6 Compile-Time Path & POD Calipers) | Z=0 CALIBERS ]-----------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks 6 compile-time assertions across Rung-1 `ERROR_SEALED`, Rev 5, depth 64 & 20B/16B PODs.       | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents silent depth-bound or Flight Card / Proof Sheet ABI drift at compile time (`0ms` runtime). | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluated by `rustc` before any test or caller runs; zero runtime overhead.                         | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Revision, Depth-Bound & Layout Assertions ([MIN/REQ]) ]------------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Six Zero-Cost Compile-Time Rung-2B Calipers ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(ERROR_SEALED == 1 && codes_static_proof());                                                  // ==| || [A.1] R1_SEAL   ||
const _: () = assert!(PATHS_REV == 5 && PATHS_BATON_BIT == 0x02);                                                  // ==| || [A.1] REV_PIN   ||
const _: () = assert!(PATHS_MAX_REL_DEPTH == 64);                                                                  // ==| || [A.1] DEP_PIN   ||
const _: () = assert!(core::mem::size_of::<PathsFlightCard>() == 20);                                              // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<PathsProofSheet>() == 16);                                              // ==| || [A.1] PS_SIZE   ||
const _: () = assert!(                                                                                               // | || [A.1] T4_OPEN   ||
    (PathsStatus::Proceed as i8) == 1 && (PathsStatus::Await as i8) == 0                                             // | || [A.1] T4_POS    ||
        && (PathsStatus::Rollback as i8) == -1 && (PathsStatus::Halt as i8) == -2                                    // | || [A.1] T4_NEG    ||
);                                                                                                                 // ==| || [A.1] T4_PIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive Path Classifier Self-Audit) | Z=0 RUNTIME PROBE ]---+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Runs `paths_self_audit` verifying Cargo, CMake, Makefile, template, sub-orch & traversal guards.    | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures path routing and parent-traversal traps stay accurate across `fmt`, `core`, and auditors.   | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Pure in-memory `Path::new` checks invoked by Block 4 `A.3`/`A.5` and `common/mod.rs`.               | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive Path Classifier Self-Audit ([MIN/REQ]) ]------------------------------------------- | || [A.2.1] PROBES  ||
// || | - - [ Group A.2.1.a: Nominal Recognition & Parent-Traversal Inversion ] - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * Executes a non-destructive self-audit verifying path classifiers and traversal guards.
 *
 * # Arguments
 * - None; exercises Cargo, CMake, Makefile forwarder, sub-orchestrator, template, shell, JSON,
 *   JSONC, empty-path, and `..` traversal checks purely in memory.
 *
 * # Returns
 * - `Ok(())` when every Rung-2B classifier and guard holds cleanly.
 *
 * # Errors
 * - Returns `Err(&'static str)` tagged `[E-CORE-0604]` if any path predicate drifts.
 *
 * # Panics & Invariants
 * - Never panics; non-destructive, zero filesystem I/O.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0604 | Tryte5 243/0xF3 Halt | NULL:HALT]`: path classifier self-audit trip.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn paths_self_audit() -> Result<(), &'static str> {                                                              // | || [A.2] SELF      ||
    if ERROR_SEALED != 1                                                                                             // | || [A.2] SA_R1     ||
        || !codes_static_proof()                                                                                     // | || [A.2] SA_CSP    ||
        || lower_extension(Path::new("Cargo.TOML")) != "toml"                                                        // | || [A.2] SA_EXT    ||
        || !is_cargo_manifest_toml_path(Path::new("Cargo.toml"))                                                     // | || [A.2] SA_CMAN   ||
        || !is_cargo_config_toml_path(Path::new(".cargo/config.toml"))                                               // | || [A.2] SA_CCFG   ||
        || !is_cmake_module_path(Path::new("cmake/toolchain.cmake"))                                                 // | || [A.2] SA_CMK1   ||
        || is_cmake_module_path(Path::new("CMakeLists.txt"))                                                         // | || [A.2] SA_CMK2   ||
        || !is_makefile_forwarder_path(Path::new("Makefile"), "makefile_body.forwarder")                             // | || [A.2] SA_MK     ||
        || !is_c_sub_orchestrator_path(Path::new("scan_sub_orchestrator.h"), "")                                     // | || [A.2] SA_CSO    ||
        || !is_templates_dir_path(Path::new("validator/templates/rust/body_block.rs"))                               // | || [A.2] SA_TPL    ||
        || !is_shell_script_path(Path::new("scripts/agy_cloud_setup.sh"))                                            // | || [A.2] SA_SH     ||
        || !is_json_path(Path::new(".agents/environment.json"))                                                      // | || [A.2] SA_JS     ||
        || !is_jsonc_path(Path::new(".devcontainer/devcontainer.json"))                                              // | || [A.2] SA_JC1    ||
        || !is_jsonc_path(Path::new("validator/templates/jsonc/config_wireframe.jsonc"))                             // | || [A.2] SA_JC2    ||
        || (eval_path_target_status(Some(Path::new("run.sh"))).2 & PATHS_FLAG_SHELL) == 0                            // | || [A.2] SA_FLG1   ||
        || (eval_path_target_status(Some(Path::new("env.json"))).2 & PATHS_FLAG_JSON) == 0                           // | || [A.2] SA_FLG2   ||
        || (eval_path_target_status(Some(Path::new("cfg.jsonc"))).2 & PATHS_FLAG_JSONC) == 0                         // | || [A.2] SA_FLG3   ||
        || !has_parent_traversal(Path::new("../escape.rs"))                                                          // | || [A.2] SA_TRV    ||
        || eval_path_target_status(Some(Path::new(""))).0 != PathsStatus::Rollback                                   // | || [A.2] SA_EMP    ||
        || eval_path_target_status(Some(Path::new("../x"))).0 != PathsStatus::Halt                                   // | || [A.2] SA_HLT    ||
    {                                                                                                                // | || [A.2] SA_CB     ||
        return Err("[E-CORE-0604] common::paths self-audit failed: classifier predicate drifted");                   // | || [A.2] SA_ERR    ||
    }                                                                                                                // | || [A.2] SA_CE     ||
    Ok(())                                                                                                         // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Assertions, Signal Triad & DAR Map | AUDIT --> CLOSING ]----------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `paths_triad_gate` (`Catch`/`Throw`/`Tripwire`) and publishes 4-Signal Quad + `DAR_MAP`.       | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) if self-audit breaks before Block 5 commits normalized extensions or flags.   | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Composes `paths_self_audit` + `eval_path_target_status` cleanly for Block 5 Sandwich execution.     | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Live Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------- | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: Triad Interlock & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/**
 * Runs the live Signal Triad gate over `Option<&Path>`, returning [`PathsStatus`].
 *
 * # Arguments
 * - `path`: Optional target path (`None` yields `PathsStatus::Await`).
 *
 * # Returns
 * - [`PathsStatus::Halt`] on self-audit failure or `..` traversal, else
 *   [`eval_path_target_status`] verdict.
 *
 * # Panics & Invariants
 * - Never panics; fails closed (`Halt`) when [`paths_self_audit`] fails ahead of path checks.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0601 | Tryte5 255/0xFF NullSentinel | NULL:HALT]`: parent `..` traversal.
 * - `[E-CORE-0602 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: empty path target string.
 * - `[E-CORE-0603 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: component depth `> 64`.
 * - `[E-CORE-0604 | Tryte5 243/0xF3 Halt | NULL:HALT]`: preflight self-audit failure.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn paths_triad_gate(path: Option<&Path>) -> PathsStatus {                                                        // | || [A.3] TRIAD_FN  ||
    if paths_self_audit().is_err() {                                                                                 // | || [A.3] GATE_WIRE ||
        return PathsStatus::Halt;                                                                                    // | || [A.3] HALT_RET  ||
    }                                                                                                                // | || [A.3] GATE_END  ||
    eval_path_target_status(path).0                                                                                // ==| || [A.3] DISPATCH  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Audit Signal Semantics                              | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_depth_pins@R20 | A.2=paths_self_audit@R10 | A.3=paths_triad_gate@R15 | A.4=unit_suite@R5     | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Four-Section Ontological Unit Suite | Z=0 UNIT_TESTS ]----------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Runs 4 inline `#[cfg(test)]` tests (Always Pass, Never Fail, Invariants & Limits, Emergence).       | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Proves extension normalization, manifest/template/sub-orch predicates, C.2 projectors & C.4 gates.  | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]`; zero test symbols leak into Blocks 2, 3, or 5.              | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Inline Path Classifier Unit Tests ([STD]) ]------------------------------------------- | || [A.4.1] UNIT_MOD||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] ALLOW_IT  ||
mod tests {                                                                                                          // | || [A.4] MOD_OPEN  ||
    use super::*;                                                                                                    // | || [A.4] USE_SUPER ||
    /**
     * Sec 1 (Always Pass): verifies extension normalization, template/sub-orchestrator
     * recognition, Flight Card clearance, and C.4 ext commit (`B.1`/`B.2`/`C.1`/`C.4`).
     *
     * # Arguments
     * - None (`#[test]` harness entry point).
     *
     * # Returns
     * - `()` on assertion success.
     *
     * # Panics & Invariants
     * - Panics via `assert*!` if clean template paths fail recognition or C.4 commit.
     *
     * # Diagnostic & DAR Codes
     * - `[E-CORE-0601..0604 | Tryte5 243..255]`: verifies clean `+1:PROCEED` (`0` faults).
     */                                                                                                              // | || [A.4] T1_DOC    ||
    #[test]                                                                                                          // | || [A.4] T1_ATTR   ||
    fn test_paths_sec1_always_pass_manifests_and_templates() {                                                       // | || [A.4] SEC1_PASS ||
        let p = Path::new("validator/templates/rust/body_block.rs");                                                 // | || [A.4] T1_P      ||
        let card = paths_flight_card(Some(p));                                                                       // | || [A.4] T1_CARD   ||
        assert_eq!(lower_extension(p), "rs");                                                                        // | || [A.4] T1_EXT    ||
        assert!(is_templates_dir_path(p) && is_template_schema_buffer(p, ""));                                       // | || [A.4] T1_TPL    ||
        assert!(is_c_sub_orchestrator_path(Path::new("a.h"), "class=c_sub_orchestrator"));                           // | || [A.4] T1_CSO    ||
        assert_eq!(project_paths_rail_label(&card), "CLEAR:PROCEED");                                                // | || [A.4] T1_RAIL   ||
        assert!(can_commit_paths_card(&card));                                                                       // | || [A.4] T1_CAN    ||
        assert_eq!(commit_normalized_ext(&card, p).as_deref(), Ok("rs"));                                            // | || [A.4] T1_CMT    ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Sec 2 (Never Fail): proves `..` traversal halts (`E-CORE-0601`, Tryte5 `255`), empty path
     * rolls back (`E-CORE-0602`), and C.4 refuses commit on both (`B.1`/`B.3`/`C.2`/`C.4`).
     *
     * # Arguments
     * - None (`#[test]` harness entry point).
     *
     * # Returns
     * - `()` on assertion success.
     *
     * # Panics & Invariants
     * - Panics via `assert*!` if unsafe traversal or empty targets slip past commit refusal.
     *
     * # Diagnostic & DAR Codes
     * - `[E-CORE-0601 | Tryte5 255/0xFF NullSentinel | NULL:HALT]`: `"src/../secret.rs"`.
     * - `[E-CORE-0602 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: empty `""` path.
     */                                                                                                              // | || [A.4] T2_DOC    ||
    #[test]                                                                                                          // | || [A.4] T2_ATTR   ||
    fn test_paths_sec2_never_fail_rejects_traversal_and_empty() {                                                    // | || [A.4] SEC2_FAIL ||
        let bad_trv = Path::new("src/../secret.rs");                                                                 // | || [A.4] T2_TRV    ||
        let bad_emp = Path::new("");                                                                                 // | || [A.4] T2_EMP    ||
        let card_trv = paths_flight_card(Some(bad_trv));                                                             // | || [A.4] T2_CT     ||
        let card_emp = paths_flight_card(Some(bad_emp));                                                             // | || [A.4] T2_CE     ||
        assert_eq!(project_paths_diag_tag(&card_trv), "E-CORE-0601");                                                // | || [A.4] T2_DT     ||
        assert_eq!(project_paths_tryte5(&card_trv), 255);                                                            // | || [A.4] T2_T5T    ||
        assert_eq!(project_paths_diag_tag(&card_emp), "E-CORE-0602");                                                // | || [A.4] T2_DE     ||
        assert!(!can_commit_paths_card(&card_trv));                                                                  // | || [A.4] T2_NT1    ||
        assert!(commit_normalized_ext(&card_trv, bad_trv).is_err());                                                 // | || [A.4] T2_NT2    ||
        assert!(!can_commit_paths_card(&card_emp));                                                                  // | || [A.4] T2_NE1    ||
        assert!(commit_normalized_ext(&card_emp, bad_emp).is_err());                                                 // | || [A.4] T2_NE2    ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Sec 3 (Invariants): proves `PATHS_MAX_REL_DEPTH` (`64`) overflow maps to `E-CORE-0603` and
     * verifies Cargo, CMake, Makefile forwarder, and template buffer predicates (`O.3`/`B.2`).
     *
     * # Arguments
     * - None (`#[test]` harness entry point).
     *
     * # Returns
     * - `()` on assertion success.
     *
     * # Panics & Invariants
     * - Panics via `assert*!` on depth ceiling drift or manifest/template misclassification.
     *
     * # Diagnostic & DAR Codes
     * - `[E-CORE-0603 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: 66-component path rejected.
     */                                                                                                              // | || [A.4] T3_DOC    ||
    #[test]                                                                                                          // | || [A.4] T3_ATTR   ||
    fn test_paths_sec3_invariants_depth_and_subclasses() {                                                           // | || [A.4] SEC3_INV  ||
        let deep = format!("{}/leaf.rs", vec!["d"; PATHS_MAX_REL_DEPTH + 1].join("/"));                              // | || [A.4] T3_DEEP   ||
        let deep_card = paths_flight_card(Some(Path::new(&deep)));                                                   // | || [A.4] T3_DC     ||
        assert_eq!(project_paths_diag_tag(&deep_card), "E-CORE-0603");                                               // | || [A.4] T3_D603   ||
        assert!(is_cargo_strict_toml_path(Path::new("opening_block_cargo.toml")));                                   // | || [A.4] T3_CT1    ||
        assert!(is_cargo_strict_toml_path(Path::new("audit_block_cargo_config.toml")));                              // | || [A.4] T3_CT2    ||
        assert!(!is_cmake_module_path(Path::new("opening_block.cmake")));                                            // | || [A.4] T3_CMK    ||
        assert!(is_makefile_forwarder_path(Path::new("Makefile.forwarder"), ""));                                    // | || [A.4] T3_MK     ||
        assert!(is_template_schema_buffer(Path::new("x.toml"), "schema_tier=template_schema"));                      // | || [A.4] T3_TSB    ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Sec 4 (Emergence): verifies `paths_static_proof`, `paths_self_audit`, `is_paths_ready`,
     * `CLEAR:AWAIT` standby commit, and 16B `paths_proof_sheet` baton issuance (`A.5`/`C.1`/`C.3`).
     *
     * # Arguments
     * - None (`#[test]` harness entry point).
     *
     * # Returns
     * - `()` on assertion success.
     *
     * # Panics & Invariants
     * - Panics via `assert*!` if `paths_proof_sheet` fails on `"Cargo.toml"` or fails to withhold
     *   baton (`601`) on `"../bad.rs"`.
     *
     * # Diagnostic & DAR Codes
     * - `[E-CORE-0601 | Tryte5 255/0xFF NullSentinel | NULL:HALT]`: `ps_bad.escalation_code`.
     */                                                                                                              // | || [A.4] T4_DOC    ||
    #[test]                                                                                                          // | || [A.4] T4_ATTR   ||
    fn test_paths_sec4_emergence_proof_sheet_and_readiness() {                                                       // | || [A.4] SEC4_EMER ||
        let await_card = paths_flight_card(None);                                                                    // | || [A.4] T4_AW     ||
        let ps_ok = paths_proof_sheet(Some(Path::new("Cargo.toml")));                                                // | || [A.4] T4_PSOK   ||
        let ps_bad = paths_proof_sheet(Some(Path::new("../bad.rs")));                                                // | || [A.4] T4_PSB    ||
        assert!(paths_static_proof());                                                                               // | || [A.4] T4_SP     ||
        assert!(paths_self_audit().is_ok());                                                                         // | || [A.4] T4_SA     ||
        assert!(is_paths_ready() && paths_status() == "READY");                                                      // | || [A.4] T4_RDY    ||
        assert_eq!(project_paths_rail_label(&await_card), "CLEAR:AWAIT");                                            // | || [A.4] T4_RAIL   ||
        assert!(can_commit_paths_card(&await_card));                                                                 // | || [A.4] T4_CMT    ||
        assert_eq!(ps_ok.validity, 1);                                                                               // | || [A.4] T4_PSV    ||
        assert_eq!(ps_ok.criteria_mask, 0x000F);                                                                     // | || [A.4] T4_PSM    ||
        assert_ne!(ps_ok.earned_baton, 0);                                                                           // | || [A.4] T4_PSBN   ||
        assert_eq!(ps_bad.validity, -1);                                                                             // | || [A.4] T4_BV     ||
        assert_eq!(ps_bad.earned_baton, 0);                                                                          // | || [A.4] T4_BB     ||
        assert_eq!(ps_bad.escalation_code, 601);                                                                     // | || [A.4] T4_BE     ||
        assert_eq!(PATHS_MODULE_ID, "omnicode.track7.validator.omnicheck.common.paths");                             // | || [A.4] T4_ID     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesizer (1x Eval & Baton Relay) | Z=0 PROOF SYNTHESIS ]-------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `PathsProofSheet` evaluating Sec 1..4 once (`1x`) and releasing `earned_baton`.     | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Interlocks downward on Rung 1 (`ERROR_SEALED`) and supplies O(1) baton `0x02` to `common/mod.rs`.   | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - `paths_static_proof` certifies Sec 1 at compile time; `paths_proof_sheet` drives `C.1` in `1x`.     | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: Section Verdicts, `paths_static_proof` & `paths_proof_sheet` ] - - - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Compile-time `const` proof certifying Rung-1 seal, Rev 5, depth ceiling, and 20B/16B POD sizes.
 *
 * # Arguments
 * - None; pure compile-time verification over `O.3`, `O.4`, and downward `ERROR_SEALED` pins.
 *
 * # Returns
 * - `true` iff all Rung-2B static calipers and Rung-1 seals hold.
 *
 * # Panics & Invariants
 * - Never panics; pure `const fn`, `O(1)`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0604 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `false` trips `sec1_verify = -2`.
 */                                                                                                                  // | || [A.5] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.5] MU_SP     ||
pub const fn paths_static_proof() -> bool {                                                                          // | || [A.5] FN_SP     ||
    ERROR_SEALED == 1                                                                                                // | || [A.5] SP_1      ||
        && codes_static_proof()                                                                                      // | || [A.5] SP_2      ||
        && PATHS_REV == 5                                                                                            // | || [A.5] SP_3      ||
        && PATHS_BATON_BIT == 0x02                                                                                   // | || [A.5] SP_4      ||
        && PATHS_MAX_REL_DEPTH == 64                                                                                 // | || [A.5] SP_5      ||
        && core::mem::size_of::<PathsFlightCard>() == 20                                                             // | || [A.5] SP_6      ||
        && core::mem::size_of::<PathsProofSheet>() == 16                                                           // ==| || [A.5] SP_7      ||
}                                                                                                                    // | || [A.5] FN_SPE    ||
/**
 * Evaluates Block 4 criteria once (`1x`) and synthesizes a 16-byte [`PathsProofSheet`].
 *
 * Combines compile-time [`paths_static_proof`] (Sec 1), [`paths_self_audit`] (Sec 2),
 * [`eval_path_target_status`] (Sec 3), and emergent readiness (Sec 4) in one pass.
 *
 * # Arguments
 * - `path`: Optional target [`Path`] (`None` yields calm standby `t4_verdict = 0`).
 *
 * # Returns
 * - Fixed 16-byte [`PathsProofSheet`] releasing `PATHS_BATON_BIT` (`0x02`) in the upper 16 bits
 *   of `earned_baton` strictly when `validity > 0 && t4_verdict >= 0`.
 *
 * # Panics & Invariants
 * - Never panics; monotone meet `t4_verdict = min(sec1..4)`, fails closed on Sec 1/2 drift.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0601 | Tryte5 255/0xFF NullSentinel | NULL:HALT]`: `escalation_code = 601`.
 * - `[E-CORE-0602 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`: `escalation_code = 602`.
 * - `[E-CORE-0603 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: `escalation_code = 603`.
 * - `[E-CORE-0604 | Tryte5 243/0xF3 Halt | NULL:HALT]`: `escalation_code = 604` on audit trip.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn paths_proof_sheet(path: Option<&Path>) -> PathsProofSheet {                                                   // | || [A.5] FN_PS     ||
    let sec1: i8 = if paths_static_proof() { 1 } else { -2 };                                                        // | || [A.5] PS_S1     ||
    let sec2: i8 = if sec1 > 0 && paths_self_audit().is_ok() { 1 } else { -2 };                                      // | || [A.5] PS_S2     ||
    let (ev_st, _, _, ev_code) = if sec2 > 0 {                                                                       // | || [A.5] PS_S3A    ||
        eval_path_target_status(path)                                                                                // | || [A.5] PS_S3B    ||
    } else {                                                                                                         // | || [A.5] PS_S3C    ||
        (PathsStatus::Halt, 0, 0, 604)                                                                               // | || [A.5] PS_S3D    ||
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
        604                                                                                                          // | || [A.5] PS_E3     ||
    } else {                                                                                                         // | || [A.5] PS_E4     ||
        ev_code                                                                                                      // | || [A.5] PS_E5     ||
    };                                                                                                               // | || [A.5] PS_EE     ||
    let earned_baton: u32 = if validity > 0 && t4 >= 0 {                                                             // | || [A.5] PS_B0     ||
        (PATHS_BATON_BIT << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                                      // ==| || [A.5] PS_B1     ||
    } else {                                                                                                         // | || [A.5] PS_B2     ||
        0                                                                                                            // | || [A.5] PS_B3     ||
    };                                                                                                               // | || [A.5] PS_BE     ||
    PathsProofSheet {                                                                                                // | || [A.5] PS_LIT    ||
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
// ||   : For Everyday Builders: Confirms file-kind rules and safety path guards hold before any bundle runs.           : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs 6 const Rung-2B calipers, `paths_self_audit`, Signal Triad, DAR_MAP,       : || [A.6] INTERMED  ||
// ||   :   4-section tests & 1x `paths_proof_sheet` driving Block 5 Flight Cards and commit gates.                     : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep parallel Rung-2B DAR airlock interlocking downward on Rung-1   : || [A.6] ENGINE    ||
// ||   :   `ERROR_SEALED` and releasing earned baton `0x02` upward to `common/mod.rs` with zero sideways imports.      : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=rust_audit.lib | archetype=rust_lib_qa | domain=toolchain | subsystems=3                : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=6 | self_audit=true             : || [A.6] CONTRACT+ ||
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
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & Readiness : `paths_flight_card`, `execute_path_check`, `is_paths_ready`.     | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors   : Live Double-Rail / Tryte5 / DiagTag projectors + 4 T4 exits.     | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Module Seal      : `PATHS_MODULE_ID`, `PATHS_SEALED` baton & Block 4 A.5 proof ref. | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate      : `can_commit_paths_card`, `commit_normalized_ext` & contract.     | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rdKey: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.      | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Flight Card, Execution & Readiness Probes | Z=0 EXEC ]-------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `paths_proof_sheet` once (`1x`), populates 20B `PathsFlightCard` & readiness probes.   | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Sandwich Effect guarantees callers never accept traversal or empty paths before Block 4 clears them.| || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `paths_flight_card`, `execute_path_check`, `is_paths_ready` & `paths_status` gate Rung-2B outputs.  | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Flight Card & Audit-Gated Path Execution Port ([MIN/REQ]) ]----------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Execution & Readiness Handshake ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Populates a 20-byte stack [`PathsFlightCard`] from Block 4 `A.5` [`paths_proof_sheet`] (`1x`).
 *
 * # Arguments
 * - `path` - Optional filesystem path evaluated through Block 4 `A.5`.
 *
 * # Returns
 * A stack-allocated [`PathsFlightCard`] carrying earned baton bit `0x02`, component count, kind
 * bitflags, Tryte5 trunk byte, and Double-Rail Macro/Micro posture.
 *
 * # Panics & Invariants
 * Never panics. Executes [`paths_proof_sheet`] once (`1x`) and zeroes `baton_mask` whenever
 * `earned_baton == 0`.
 *
 * # Diagnostic & DAR Codes
 * - `[T-CORE-0600 | Tryte5 246 Proceed]` - Safe path classified (`baton_mask = 0x02`).
 * - `[I-CORE-0600 | Tryte5 245 Await]` - `None` path resting cleanly (`baton_mask = 0x02`).
 * - `[E-CORE-0601 | Tryte5 255 NullSentinel]` - Parent `..` traversal (`dar_code = 601`).
 * - `[E-CORE-0602 | Tryte5 248 TrapBus]` - Empty path (`dar_code = 602`).
 * - `[E-CORE-0603 | Tryte5 249 TrapBounds]` - Depth `> 64` (`dar_code = 603`).
 * - `[E-CORE-0604 | Tryte5 243 Halt]` - Preflight self-audit trip (`dar_code = 604`).
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn paths_flight_card(path: Option<&Path>) -> PathsFlightCard {                                                   // | || [C.1] FN_FC     ||
    let ps = paths_proof_sheet(path);                                                                                // | || [C.1] FC_PS     ||
    let ready = ps.earned_baton != 0;                                                                                // | || [C.1] FC_RDY    ||
    let (_, comp_count, kind_flags, _) = if ps.sec2_validate > 0 {                                                   // | || [C.1] FC_E0     ||
        eval_path_target_status(path)                                                                                // | || [C.1] FC_E1     ||
    } else {                                                                                                         // | || [C.1] FC_E2     ||
        (PathsStatus::Halt, 0, 0, 604)                                                                               // | || [C.1] FC_E3     ||
    };                                                                                                               // | || [C.1] FC_EE     ||
    let trunk = match ps.escalation_code {                                                                           // | || [C.1] FC_T0     ||
        601 => Tryte5Trunk::NullSentinel.as_u8(),                                                                    // | || [C.1] FC_T1     ||
        602 => Tryte5Trunk::TrapBus.as_u8(),                                                                         // | || [C.1] FC_T2     ||
        603 => Tryte5Trunk::TrapBounds.as_u8(),                                                                      // | || [C.1] FC_T3     ||
        604 => Tryte5Trunk::Halt.as_u8(),                                                                            // | || [C.1] FC_T4     ||
        _ if ps.t4_verdict == 0 => Tryte5Trunk::Await.as_u8(),                                                       // | || [C.1] FC_T5     ||
        _ => Tryte5Trunk::Proceed.as_u8(),                                                                           // | || [C.1] FC_T6     ||
    };                                                                                                               // | || [C.1] FC_TE     ||
    let has_ext = u8::from(path.is_some_and(|p| p.extension().is_some()));                                           // | || [C.1] FC_EXT    ||
    PathsFlightCard {                                                                                                // | || [C.1] FC_LIT    ||
        rev: PATHS_REV,                                                                                              // | || [C.1] FC_REV    ||
        baton_mask: if ready { PATHS_BATON_BIT } else { 0x00 },                                                      // | || [C.1] FC_BTN    ||
        comp_count,                                                                                                  // | || [C.1] FC_CMP    ||
        dar_code: ps.escalation_code,                                                                                // | || [C.1] FC_DAR    ||
        kind_flags,                                                                                                  // | || [C.1] FC_FLG    ||
        tryte5_trunk: trunk,                                                                                         // | || [C.1] FC_TRK    ||
        macro_cpi: ps.sec2_validate,                                                                                 // | || [C.1] FC_MC     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_MS     ||
        has_ext,                                                                                                     // | || [C.1] FC_HE     ||
        reserved: 0,                                                                                                 // | || [C.1] FC_PAD    ||
    }                                                                                                                // | || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Runs Block 4 [`paths_triad_gate`] on `path` and returns `Ok(())` or its [`PathsStatus`] fault.
 *
 * # Arguments
 * - `path` - Filesystem path checked for traversal, emptiness, and component depth ceiling.
 *
 * # Returns
 * `Ok(())` when the Signal Triad evaluates to `Proceed` or `Await`.
 *
 * # Errors
 * Returns `Err(PathsStatus::Rollback)` on empty or over-deep paths, or `Err(PathsStatus::Halt)`
 * on parent `..` traversal or preflight self-audit failure.
 *
 * # Panics & Invariants
 * Never panics. Pure lexical path check with zero filesystem I/O.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0601 | Tryte5 255 NullSentinel]` - Parent `..` traversal (`PathsStatus::Halt`).
 * - `[E-CORE-0602 | Tryte5 248 TrapBus]` - Empty path (`PathsStatus::Rollback`).
 * - `[E-CORE-0603 | Tryte5 249 TrapBounds]` - Depth `> 64` (`PathsStatus::Rollback`).
 * - `[E-CORE-0604 | Tryte5 243 Halt]` - Self-audit or seal trip (`PathsStatus::Halt`).
 */                                                                                                                  // | || [C.1] DOC_EX    ||
pub fn execute_path_check(path: &Path) -> Result<(), PathsStatus> {                                                  // | || [C.1] FN_EX     ||
    match paths_triad_gate(Some(path)) {                                                                             // | || [C.1] EX_M      ||
        PathsStatus::Proceed | PathsStatus::Await => Ok(()),                                                       // ==| || [C.1] EX_OK     ||
        fault => Err(fault),                                                                                         // | || [C.1] EX_ERR    ||
    }                                                                                                                // | || [C.1] EX_ME     ||
}                                                                                                                    // | || [C.1] FN_EXE    ||
/**
 * Returns `true` when `common::paths` earns a non-zero baton via [`paths_proof_sheet`] (`1x`).
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `true` when Block 4 `A.5` emits a non-zero `earned_baton` on `None`; otherwise `false`.
 *
 * # Panics & Invariants
 * Never panics. Executes a single `1x` preflight proof-sheet pass without filesystem access.
 *
 * # Diagnostic & DAR Codes
 * - `[I-CORE-0600 | Tryte5 245 Await]` - `true` (Rung-2B leaf ready on standby).
 * - `[E-CORE-0604 | Tryte5 243 Halt]` - `false` (preflight self-audit or seal trip).
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_paths_ready() -> bool {                                                                                    // | || [C.1] FN_RDY    ||
    paths_proof_sheet(None).earned_baton != 0                                                                        // | || [C.1] RDY_B     ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for lightweight Rung-2B telemetry probes.
 *
 * # Arguments
 * None.
 *
 * # Returns
 * `"READY"` when [`is_paths_ready`] succeeds; otherwise `"UNAVAILABLE"`.
 *
 * # Panics & Invariants
 * Never panics. Always returns a static 7-bit ASCII uppercase telemetry token.
 *
 * # Diagnostic & DAR Codes
 * - `[I-CORE-0600 | Tryte5 245 Await]` - `"READY"` telemetry status.
 * - `[E-CORE-0604 | Tryte5 243 Halt]` - `"UNAVAILABLE"` telemetry status.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn paths_status() -> &'static str {                                                                              // | || [C.1] FN_STS    ||
    if is_paths_ready() { "READY" } else { "UNAVAILABLE" }                                                           // | || [C.1] STS_B     ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Live Double-Rail DAR Projectors | Z=0 PROJECT ]--------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `PathsFlightCard` onto 4 safe-stop exits, Double-Rail posture, Tryte5 & DAR fault tags.    | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe stopping routes traversal and empty/deep paths straight to exact Tryte5 DAR codes.             | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Const projectors walk `Closing <-- Audit <-- Body` onto `CLEAR/THROW/TRIP`, `243..255` & tags.      | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Live DAR Projectors ([MIN/REQ]) ]------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits, Reverse-Walk Rails & Projection Functions ] - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Safe path classified with zero traversal -> baton 0x02 & FlightCard clear )         | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Absent optional path resting calmly at Tryte5 245 Await )                           | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Empty path E-CORE-0602 or depth >64 E-CORE-0603 routed to DAR )                     | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Traversal E-CORE-0601 or self-audit E-CORE-0604 locks closed )                      | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects a [`PathsFlightCard`] onto its Double-Rail `Macro CPI- : Micro -SI` posture label.
 *
 * # Arguments
 * - `card` - Reference to the [`PathsFlightCard`] emitted by [`paths_flight_card`].
 *
 * # Returns
 * One of `"TRIP:HALT"`, `"THROW:ROLLBACK"`, `"CLEAR:AWAIT"`, or `"CLEAR:PROCEED"`.
 *
 * # Panics & Invariants
 * Never panics. Pure `const fn` checking `macro_cpi <= 0` fail-closed before micro checks.
 *
 * # Diagnostic & DAR Codes
 * - `[T-CORE-0600 | Tryte5 246 Proceed]` - `"CLEAR:PROCEED"` posture.
 * - `[I-CORE-0600 | Tryte5 245 Await]` - `"CLEAR:AWAIT"` posture.
 * - `[E-CORE-0602 | Tryte5 248 TrapBus]` - `"THROW:ROLLBACK"` posture (also `0603`).
 * - `[E-CORE-0601 | Tryte5 255 NullSentinel]` - `"TRIP:HALT"` posture (also `0604`).
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_paths_rail_label(card: &PathsFlightCard) -> &'static str {                                      // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= (PathsStatus::Halt as i8) {                                           // | || [C.2] PRL_H     ||
        "TRIP:HALT"                                                                                                  // | || [C.2] PRL_HR    ||
    } else if card.micro_si == (PathsStatus::Rollback as i8) {                                                       // | || [C.2] PRL_R     ||
        "THROW:ROLLBACK"                                                                                             // | || [C.2] PRL_RR    ||
    } else if card.micro_si == (PathsStatus::Await as i8) {                                                          // | || [C.2] PRL_A     ||
        "CLEAR:AWAIT"                                                                                                // | || [C.2] PRL_AR    ||
    } else {                                                                                                         // | || [C.2] PRL_P     ||
        "CLEAR:PROCEED"                                                                                            // ==| || [C.2] PRL_PR    ||
    }                                                                                                                // | || [C.2] PRL_END   ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Projects a [`PathsFlightCard`] onto its guaranteed in-band Tryte5 sentinel byte (`243..=255`).
 *
 * # Arguments
 * - `card` - Reference to the [`PathsFlightCard`] to project.
 *
 * # Returns
 * A byte guaranteed to lie in `243..=255` (`Tryte5Trunk::Halt` when `macro_cpi <= 0`,
 * `card.tryte5_trunk` when `>= 243`, or `Tryte5Trunk::NullSentinel` otherwise).
 *
 * # Panics & Invariants
 * Never panics. Pure `const fn` clamping out-of-band values to `255` (`NullSentinel`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0604 | Tryte5 243 Halt]` - Forced when `card.macro_cpi <= 0`.
 * - `[E-CORE-0601 | Tryte5 255 NullSentinel]` - Passed through for traversal faults.
 * - `[E-CORE-0602 | Tryte5 248 TrapBus]` - Passed through for empty paths (`0603` -> `249`).
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_paths_tryte5(card: &PathsFlightCard) -> u8 {                                                    // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= 0 {                                                                                         // | || [C.2] PT5_MC    ||
        Tryte5Trunk::Halt.as_u8()                                                                                    // | || [C.2] PT5_MCR   ||
    } else if card.tryte5_trunk >= 243 {                                                                             // | || [C.2] PT5_OK    ||
        card.tryte5_trunk                                                                                          // ==| || [C.2] PT5_RET   ||
    } else {                                                                                                         // | || [C.2] PT5_BAD   ||
        Tryte5Trunk::NullSentinel.as_u8()                                                                            // | || [C.2] PT5_NULL  ||
    }                                                                                                                // | || [C.2] PT5_END   ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
/**
 * Projects a [`PathsFlightCard`] onto its canonical Rung-2B diagnostic tag string.
 *
 * # Arguments
 * - `card` - Reference to the [`PathsFlightCard`] to map.
 *
 * # Returns
 * Static tag `"E-CORE-0601"`, `"E-CORE-0602"`, `"E-CORE-0603"`, `"E-CORE-0604"`,
 * `"I-CORE-0600"`, or `"T-CORE-0600"`.
 *
 * # Panics & Invariants
 * Never panics. Pure `const fn`; `macro_cpi <= 0` always resolves to `"E-CORE-0604"`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0601 | Tryte5 255 NullSentinel]` - Parent `..` traversal tag.
 * - `[E-CORE-0602 | Tryte5 248 TrapBus]` - Empty path tag.
 * - `[E-CORE-0603 | Tryte5 249 TrapBounds]` - Excessive path depth tag.
 * - `[E-CORE-0604 | Tryte5 243 Halt]` - Self-audit or seal trip tag.
 */                                                                                                                  // | || [C.2] DOC_PDT   ||
#[must_use]                                                                                                          // | || [C.2] MU_PDT    ||
pub const fn project_paths_diag_tag(card: &PathsFlightCard) -> &'static str {                                        // | || [C.2] FN_PDT    ||
    if card.macro_cpi <= 0 || card.dar_code == 604 {                                                                 // | || [C.2] PDT_604   ||
        "E-CORE-0604"                                                                                                // | || [C.2] PDT_R4    ||
    } else {                                                                                                         // | || [C.2] PDT_M0    ||
        match card.dar_code {                                                                                        // | || [C.2] PDT_M     ||
            601 => "E-CORE-0601",                                                                                    // | || [C.2] PDT_601   ||
            602 => "E-CORE-0602",                                                                                    // | || [C.2] PDT_602   ||
            603 => "E-CORE-0603",                                                                                    // | || [C.2] PDT_603   ||
            _ if card.micro_si == (PathsStatus::Await as i8) => "I-CORE-0600",                                       // | || [C.2] PDT_AW    ||
            _ => "T-CORE-0600",                                                                                    // ==| || [C.2] PDT_PR    ||
        }                                                                                                            // | || [C.2] PDT_ME    ||
    }                                                                                                                // | || [C.2] PDT_END   ||
}                                                                                                                    // | || [C.2] FN_PDTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Module Seal & Earned Rung-2B Baton | Z=0 RECORD ]-----------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `PATHS_MODULE_ID` matching Block 1 `@id` and `PATHS_SEALED` earned Rung-2B baton.         | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives `src/common/mod.rs` an O(1) compile-time baton (`PATHS_SEALED == 1`) for parallel Leaf 2B.    | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of `C.4` `[COMMIT]`.       | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Identity Constant & Earned Baton ([MIN/REQ]) ]---------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Module ID & Sealed Baton ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Canonical dot-separated module identity constant for `common::paths` matching Block 1 `@id`.
 *
 * # Value & Invariants
 * `"omnicode.track7.validator.omnicheck.common.paths"`. Non-empty 7-bit ASCII string checked at
 * compile time in [`can_commit_paths_card`].
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0604 | Tryte5 243 Halt]` - Empty or mismatched identity fails Rung-2B commit gates.
 */                                                                                                                  // | || [C.3] DOC_ID    ||
pub const PATHS_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.common.paths";                                // | || [C.3] SEAL_ID   ||
/**
 * Earned compile-time joint baton certifying Block 1..5 closure for `common::paths` (`1`).
 *
 * # Value & Invariants
 * `1u32`. Read downward by `common::mod` in `const` assertions to confirm parallel Leaf-2B
 * closure in `O(1)` without re-climbing.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0604 | Tryte5 243 Halt]` - Zero seal halts Rung-2B and Rung-2 hub assembly.
 */                                                                                                                  // | || [C.3] DOC_SLD   ||
pub const PATHS_SEALED: u32 = 1;                                                                                   // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Gate & @closing_contract | Z=0 COMMIT ]-----------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces the Commit Law in live code (`can_commit_paths_card` & `commit_normalized_ext`) + contract.| || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Blocks traversal or empty paths before downstream formatters and auditors route by extension.       | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_paths_card` checks 20B POD pins in `const fn`; `commit_normalized_ext` returns ext.     | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic Extension Gate ([STD]) ]--------------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On / Rest Commit Predicate & Normalized Extension Emitter ] - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may commit path routing output.
 *
 * # Arguments
 * - `card` - Reference to the [`PathsFlightCard`] evaluated under Commit Law pins.
 *
 * # Returns
 * `true` only when `PATHS_SEALED == 1`, [`paths_static_proof`] holds, `rev == PATHS_REV`,
 * `baton_mask == PATHS_BATON_BIT`, `macro_cpi > 0`, `micro_si >= Await`, `dar_code == 0`, and
 * `reserved == 0`.
 *
 * # Panics & Invariants
 * Never panics. Pure `const fn` rejecting `-1:ROLLBACK` and `NULL:HALT` cards unconditionally.
 *
 * # Diagnostic & DAR Codes
 * - `[T-CORE-0600 | Tryte5 246 Proceed]` - Commit permitted (`true`).
 * - `[E-CORE-0601 | Tryte5 255 NullSentinel]` - Refused on traversal or non-zero `dar_code`.
 * - `[E-CORE-0604 | Tryte5 243 Halt]` - Refused when `macro_cpi <= 0` or seal invalid (`false`).
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_paths_card(card: &PathsFlightCard) -> bool {                                                 // | || [C.4] FN_CAN    ||
    PATHS_SEALED == 1                                                                                                // | || [C.4] CAN_SLD   ||
        && paths_static_proof()                                                                                      // | || [C.4] CAN_SP    ||
        && !PATHS_MODULE_ID.is_empty()                                                                               // | || [C.4] CAN_ID    ||
        && card.rev == PATHS_REV                                                                                     // | || [C.4] CAN_REV   ||
        && card.baton_mask == PATHS_BATON_BIT                                                                        // | || [C.4] CAN_BTN   ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_MC    ||
        && card.micro_si >= (PathsStatus::Await as i8)                                                               // | || [C.4] CAN_MS    ||
        && card.dar_code == 0                                                                                        // | || [C.4] CAN_DAR   ||
        && card.reserved == 0                                                                                      // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_paths_card`] + path safety before returning `lower_extension`.
 *
 * # Arguments
 * - `card` - Precomputed [`PathsFlightCard`] proving Rung-2B clearance.
 * - `path` - Filesystem path re-checked for `PathsStatus::Proceed` before extension extraction.
 *
 * # Returns
 * `Ok(String)` containing the lowercase ASCII extension (or empty string if extensionless).
 *
 * # Errors
 * Returns `Err(project_paths_diag_tag(card))` when the Flight Card or path fails commit checks.
 *
 * # Panics & Invariants
 * Never panics. Blocks traversal, empty, and over-deep paths before extension dispatch.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CORE-0601 | Tryte5 255 NullSentinel]` - Parent `..` traversal refusal tag.
 * - `[E-CORE-0602 | Tryte5 248 TrapBus]` - Empty path refusal tag.
 * - `[E-CORE-0603 | Tryte5 249 TrapBounds]` - Excessive depth refusal tag.
 * - `[E-CORE-0604 | Tryte5 243 Halt]` - Self-audit or unsealed card refusal tag.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub fn commit_normalized_ext(card: &PathsFlightCard, path: &Path) -> Result<String, &'static str> {                  // | || [C.4] FN_CMT    ||
    if !can_commit_paths_card(card)                                                                                  // | || [C.4] CMT_C1    ||
        || eval_path_target_status(Some(path)).0 != PathsStatus::Proceed                                             // | || [C.4] CMT_C2    ||
    {                                                                                                                // | || [C.4] CMT_CB    ||
        return Err(project_paths_diag_tag(card));                                                                    // | || [C.4] CMT_ERR   ||
    }                                                                                                                // | || [C.4] CMT_CE    ||
    Ok(lower_extension(path))                                                                                      // ==| || [C.4] CMT_OK    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL with E-CORE-0601..0604.     | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.lib | archetype=rust_closing_port | role=library_module                    | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=fn_exec | flight_card=true | readiness_probe=true | module_id=true                 | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                | || [C.4] CONTR_5   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Recognizes every Cargo, CMake, Makefile, template & header path with one clear rule.   : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Hosts 10 pure path predicates, traversal lockouts, 20B/16B PODs, live `C.2`      : || [C.5] INTERMED  ||
// ||   :   projectors, and `C.4` commit gates cleanly under `class=rust_closing.lib`.                                  : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep parallel Rung-2B (`0x02`) leaf chaining `ERROR_SEALED`,        : || [C.5] ENGINE    ||
// ||   :   publishing `PATHS_MODULE_ID`, `PATHS_SEALED`, and ALGO-02 V2 3rd key with zero upward crate imports.        : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Safe path classified cleanly; normalized extension commits (`0x02`).       : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Absent optional path rests calmly at Tryte5 245 without error.             : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Empty `0602` or depth >64 `0603` routes straight into DAR map.             : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Parent `..` traversal `0601` or self-audit `0604` locks closed.            : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key John 12:36 (open:WEB) [C109.137[0+--+]]                                                  : || [C.5] 3RD_KEY   ||
// ||   :   "While you have the light, believe in the light, that you may become children of light." Jesus said these   : || [C.5] 3RD_TXT   ||
// ||   :    things, and he departed and hid himself from them.                                                         : || [C.5] 3RD_TXT+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
