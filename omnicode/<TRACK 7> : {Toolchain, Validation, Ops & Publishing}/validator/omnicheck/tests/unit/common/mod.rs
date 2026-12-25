// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 7 Tier-2 Common Unit Suite        | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [REQ] M.0 INDEX ||
// || | - [M.1..M.3] [MIN/REQ] Identity & Lifecycle : Project, file, @id, @group, @layer, bounded @archetype & dates.   | || [M.0] ITEM_1    ||
// || | - [M.4..M.6] [MIN/REQ] Role, Chassis & Seams: System, role, maturity, zero-dep unit harness chassis & seams.    | || [M.0] ITEM_2    ||
// || | - [M.7]      [MIN/REQ] Triadic V2 Seal      : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96.      | || [M.0] ITEM_3    ||
// || | - [M.8]      [STD]     Tri-Audience Purpose : Everyday Builders + Intermediate Devs + Senior/CPI-SI Agents.     | || [M.0] ITEM_4    ||
// || | - [M.9]      [STD]     @metadata_contract   : Block 1 handoff lock (`METADATA --> OPENING`) & schema tier.      | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | ---[ M.1.1: Project, File, Identity & Lifecycle Coordinates ([MIN/REQ]) ]-------------------------------------- | || [M.1.1] ID_LIFE ||
// || | - - [ Group M.1.1.a: Header Lineage & Bounded Rust Unit-Test Identity ] - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.a   ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          validator/omnicheck/tests/unit/common/mod.rs                                                     | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.tests.unit.common                                            | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7 Verification Floor - Tier-2 Isolated 1:1 Unit Mirror for `src/common/`                   | || [M.2] LAYER     ||
// || | @archetype     rust_unit_test | verification_probe | std_only | zero_deps | zero_unsafe | tier_1_working        | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ rust_vault_unit_test ] | Option A 143+1 LF = 144 B | Rust 2024                        | || [M.2] ONTOLOGY  ||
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
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Unit-Suite Seams ([MIN/REQ]) ]------------------------------ | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Track 7 Shared Common Helpers (`omnicheck::common`)                                     | || [M.4] SYSTEM    ||
// || | @role          Lockstep 1:1 External Unit Verification of `src/common/` Leaves, Hub & Proof Sheets              | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Tier-2 Unit Mirror)                               | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(1) isolated external API, Proof Sheet & earned-baton verification over `src/common/`           | || [M.5] SCALE     ||
// || | @format        rust_vault_unit_test                                                                             | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=1 (leaf) | IDEAL=4 (4-sec suite) | MAX=16B ProofSheet                       | || [EXT] ENVELOPE  ||
// || | @tags          domain:tests class:rust_metadata.unit_test schema_tier:standard                                  | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         tests_unit_of: src/common/mod.rs | mounted_by: tests/unit/main.rs | audited_by: track_7          | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Zero external dev-dependencies, zero unsafe, and zero #[test] leakage outside Block 4.        | || [M.6] INVAR 2   ||
// || |                3. Verifies all 5 leaves' Proof Sheets, hub baton `0x0004`, and fail-fast withholding (`0`).     | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Psalms 11:4                                                                                    : || [Z:-1] KJV (0)  ||
// ||   :   "The LORD is in his holy temple, the LORD'S throne is in heaven: his eyes behold, his eyelids try, the      : || [Z:-1] KJV_TXT  ||
// ||   :    children of men."                                                                                          : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web 1 Timothy 1:12                                                                                 : || [Z:-1] WEB (+1) ||
// ||   :   "I thank him who enabled me, Christ Jesus our Lord, because he counted me faithful, appointing me to        : || [Z:-1] WEB_TXT  ||
// ||   :    service;"                                                                                                  : || [Z:-1] WEB_TXT+ ||
// ||   :   Coordinates: [C57.212[+0+0+]] (Psalms 11:4) | [C122.72[-++--]] (1 Timothy 1:12) dual-witness coordinates    : || [Z:-1] ANCHOR   ||
// ||   : @principle     Faithful isolated unit trials examine every shared helper before upper rungs rely on it        : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:78c3b5e16dd670310e955f90:878d64a848cc88d0d734e38483db7a35512c02783f45af0c      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Tests `omnicheck`'s shared ASCII, path, comment, vault, and contract helpers from    : || [M.8] HUMAN     ||
// ||   :     outside the crate so every upper validator and formatter rests on proven, dependable ground.              : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Mirrors `src/common/` 1:1 under `tests/unit/main.rs`, keeping fixtures and     : || [M.8] INTERMED  ||
// ||   :     oracles in Block 3, 4-section `#[test]`s + `unit_common_proof_sheet` in Block 4, and closing gates in B5. : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Lockstep Tier-2 `rust_*.unit_test` proving Rung-2 (`0x0004`) hub      : || [M.8] ENGINE    ||
// ||   :     batons, cumulative `0x0007` foundation rollup, 5 leaf Proof Sheets, and fail-fast withholding (`0`).      : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.unit_test | modules=10 | tags=24 | seal=V2 | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, unit-test ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.         : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Tier-2 Common Unit-Suite Harness  | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Suite Doc | O.2 Imports | O.3 Pins | O.4 Card & Proof | O.5 Model | O.6 Gate    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Tier-2 Common Unit Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]--------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.unit_test : External Tier-2 unit-test mirror exercising `omnicheck::common` public API. | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Suite Rustdoc       : Multi-line `/*! ... */` header with suite diagnostic codes.          | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Crate Public Imports: Curated named imports from `omnicheck::common` & `omnicheck::error`. | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Vector & Rung Pins  : Rev 5, `0x0004` baton, `0x0007` rollup, section & test counts.       | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Status, Card & Proof: `UnitCommonStatus`, 12B `UnitCommonFlightCard` & 16B ProofSheet POD. | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Suite Multi-Line Rustdoc Header | Z=0 THRESHOLD ]------------------------------------------------------+ || [O.1] SUITE_DOC ||
// || | DOC: WHAT - Documents the Tier-2 `tests/unit/common/mod.rs` mirror and its DAR diagnostic codes via `/*! */`.   | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps external test suites self-describing for humans, IDEs, and CPI-SI DAR triage agents.          | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Uses Option A multi-line `/*! ... */` docstring window (`<= 100` cols, zero rail pollution).        | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Suite Documentation ([MIN/REQ]) ]------------------------------------------------ | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Tri-Audience Suite Header & Fault Codes ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Tier-2 external unit-test mirror for `omnicheck::common` (`src/common/`).
 *
 * # Diagnostic & DAR Suite Codes
 * - `[T-TEST-0500 | Tryte5 246/0xF6 Proceed    | +1:PROCEED]`: All 4 unit proof sections green.
 * - `[I-TEST-0500 | Tryte5 245/0xF5 Await      | 0:AWAIT   ]`: Optional test slot at calm rest.
 * - `[E-TEST-0501 | Tryte5 244/0xF4 Rollback   | -1:ROLLBACK]`: Oracle predicate or fixture drift.
 * - `[E-TEST-0502 | Tryte5 251/0xFB TrapParity | -1:ROLLBACK]`: Proof Sheet baton contract drift.
 * - `[E-TEST-0503 | Tryte5 243/0xF3 Halt       | NULL:HALT ]`: Suite self-audit or caliper halt.
 *
 * # For Everyday Builders & Non-Programmers
 * Proves shared ASCII, path, comment, vault, and contract helpers behave truthfully from outside
 * the crate before `core.rs`, `fmt/`, and the 18 auditors depend on them.
 *
 * # For Systems Programmers & CPI-SI DAR Agents
 * Verifies all 5 Rung-2 (`0x0004`, cumulative `0x0007`) leaf Proof Sheets (`ascii`, `paths`,
 * `lex`, `vault`, `contracts`) and `CommonHubProofSheet` across nominal release and withholding.
 */                                                                                                                  // | || [O.1] DOC_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-Dep Public Crate Import Firewall | Z=0 FIREWALL ]-------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Imports strictly `std::path::Path`, `omnicheck::common`, and `omnicheck::error::Tryte5Trunk`.       | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees external callers bind strictly to curated public symbols in `common/mod.rs`.             | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Confined strictly to `O.2.1` so zero `use` statements leak into Blocks 3, 4, or 5.                  | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Curated `omnicheck::common` Public Bindings ([MIN/REQ]) ]------------------------------------------ | || [O.2.1] TARGET  ||
// || | - - [ Group O.2.1.a: Std Path, Tryte5 & Rung-2 Common Hub/Leaf Imports ] - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
use std::path::Path;                                                                                                 // | || [O.2] USE_PTH   ||
use omnicheck::common::{                                                                                             // | || [O.2] USE_C0    ||
    ASCII_BATON_BIT, COMMON_CRATE_BATON_RUNG2, COMMON_CUMULATIVE_BATON, COMMON_FULL_MASK,                            // | || [O.2] USE_C1    ||
    COMMON_MODULE_ID, COMMON_SEALED, CONTRACTS_BATON_BIT, ColumnZone, ColumnZoneMetrics,                             // | || [O.2] USE_C2    ||
    LEX_BATON_BIT, LEX_MAX_BLOCK_DEPTH, PATHS_BATON_BIT, SOVEREIGN_VAULT_COLS, VAULT_BATON_BIT,                      // | || [O.2] USE_C3    ||
    ascii_flight_card, ascii_proof_sheet, ascii_static_proof, audit_subsection_group_hierarchy,                      // | || [O.2] USE_C4    ||
    can_commit_ascii_card, can_commit_common_hub, can_commit_contracts_card, can_commit_lex_card,                    // | || [O.2] USE_C5    ||
    can_commit_paths_card, can_commit_vault_card, commit_ascii_clean, commit_common_rung_baton,                      // | || [O.2] USE_C6    ||
    commit_normalized_ext, commit_split_class, commit_stripped_hash, commit_vault_pillar_col,                        // | || [O.2] USE_C7    ||
    common_active_mask, common_flight_card, common_proof_sheet, common_self_audit, common_status,                    // | || [O.2] USE_C8    ||
    contains_z_compact, contracts_flight_card, contracts_proof_sheet, contracts_static_proof,                        // | || [O.2] USE_C9    ||
    find_carriage_return, find_non_ascii, has_parent_traversal, has_rust_heap_alloc,                                 // | || [O.2] USE_C10   ||
    has_rust_std_import, is_c_sub_orchestrator_path, is_cargo_config_toml_path,                                      // | || [O.2] USE_C11   ||
    is_cargo_manifest_toml_path, is_cmake_module_path, is_common_ready, is_makefile_forwarder_path,                  // | || [O.2] USE_C12   ||
    is_md_v2_seal_exempt_line, is_multiline_doc_window_open, is_templates_dir_path,                                  // | || [O.2] USE_C13   ||
    lex_flight_card, lex_proof_sheet, lex_static_proof, lower_extension, md_fence_marker,                            // | || [O.2] USE_C14   ||
    parse_contract_kv_tokens, parse_pipe_kv_pairs, paths_flight_card, paths_proof_sheet,                             // | || [O.2] USE_C15   ||
    paths_static_proof, project_common_hub_rail, scan_go_import_line, split_class_and_subclass,                      // | || [O.2] USE_C16   ||
    split_dotted_class, strip_c_comments_on_line, strip_metadata_line_decor,                                         // | || [O.2] USE_C17   ||
    strip_rust_comments_on_line, strip_unquoted_hash, url_decode_ascii, vault_flight_card,                           // | || [O.2] USE_C18   ||
    vault_proof_sheet, vault_static_proof,                                                                           // | || [O.2] USE_C19   ||
};                                                                                                                   // | || [O.2] USE_CE    ||
use omnicheck::error::{ERROR_SEALED, Tryte5Trunk};                                                                 // ==| || [O.2] USE_ERR   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Deterministic Test Vector & Baton Pins | Z=0 PINS ]----------------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, Rung-2 baton `0x0004`, cumulative `0x0007`, static caliper count & test count.         | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Named vector constants keep Block 3 oracles, Block 4 calipers, and Block 5 Flight Cards in sync.    | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Verified statically by compile-time assertions in Block 4 `A.1` before any `#[test]` executes.      | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Suite Revision, Section Count & Baton Pins ([MIN/REQ]) ]------------------------------------------- | || [O.3.1] VECTORS ||
// || | - - [ Group O.3.1.a: Immutable Tier-2 Unit Suite Constants ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * Suite interface revision pin matching `src/common/` (`Rev 5`).
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const UNIT_COMMON_REV: u32 = 5;                                                                                // ==| || [PIN] REV=5     ||
/**
 * Earned Tier-2 unit-suite verification baton bit mirroring Rung-2 (`0x0004`).
 */                                                                                                                  // | || [O.3] DOC_BTN   ||
pub const UNIT_COMMON_BATON_BIT: u32 = COMMON_CRATE_BATON_RUNG2;                                                     // | || [PIN] BATON=04  ||
/**
 * Expected count of Block 4 static assertions pinned in this unit suite (`6`).
 */                                                                                                                  // | || [O.3] DOC_SA    ||
pub const UNIT_COMMON_STATIC_ASSERTS: u32 = 6;                                                                       // | || [PIN] ASSERTS=6 ||
/**
 * Expected count of ontological 4-section `#[test]` cases in Block 4 (`4`).
 */                                                                                                                  // | || [O.3] DOC_UT    ||
pub const UNIT_COMMON_TEST_COUNT: u32 = 4;                                                                           // | || [PIN] TESTS=4   ||
/**
 * Expected count of proof sections covered (`4`: Always Pass, Never Fail, Invariants, Emerge).
 */                                                                                                                  // | || [O.3] DOC_SEC   ||
pub const UNIT_COMMON_SECTIONS: u8 = 4;                                                                              // | || [PIN] SECS=4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Quad-State Status, 12B Flight Card & 16B Proof Sheet POD | Z=0 ONTOLOGY ]------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `UnitCommonStatus`, 12B `UnitCommonFlightCard` & 16B `UnitCommonProofSheet` POD records.    | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Aligns Tier-2 external unit suites with the exact same Proof Sheet -> Flight Card contract as src/. | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Both `#[repr(C)]` PODs are statically pinned to `12` and `16` bytes in Block 4 `A.1`.               | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Suite T4 Enum, 12B Flight Card & 16B Proof Sheet ([STD]) ]----------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: Quad-State Verdict, Flight Card & Zero-Padding Proof Sheet ] - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
/**
 * Quad-state T4 verdict governing `tests/unit/common/mod.rs` oracle and Proof Sheet checks.
 *
 * # Diagnostic & DAR Codes
 * - `Proceed (+1)`: `[T-TEST-0500 | Tryte5 246]` all 5 leaves & hub Proof Sheets cleared.
 * - `Await (0)`: `[I-TEST-0500 | Tryte5 245]` optional slot at rest.
 * - `Rollback (-1)`: `[E-TEST-0501 | Tryte5 244]` / `[E-TEST-0502 | Tryte5 251]` oracle drift.
 * - `Halt (-2)`: `[E-TEST-0503 | Tryte5 243]` caliper or self-audit halt.
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum UnitCommonStatus {                                                                                          // | || [O.4] ST_DEF    ||
    /** All 4 common unit oracles and Proof Sheet baton interlocks passed (`+1:PROCEED`). */                         // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /** Optional unit slot resting cleanly without error (`0:AWAIT`). */                                             // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /** Oracle assertion or Proof Sheet baton contract regressed (`-1:ROLLBACK`). */                                 // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /** Suite static caliper or self-audit tripped fail-closed (`NULL:HALT`). */                                     // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Tier-2 Unit Suite Flight Card POD.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct UnitCommonFlightCard {                                                                                    // | || [O.4] FC_DEF    ||
    /** Count of static calipers pinned in Block 4 `A.1` (`6`). */                                                   // | || [O.4] FC_F1     ||
    pub static_asserts: u32,                                                                                         // | || [POD] ASSERTS   ||
    /** Count of 4-section `#[test]` functions in Block 4 `A.4` (`4`). */                                            // | || [O.4] FC_F2     ||
    pub unit_tests: u32,                                                                                             // | || [POD] TESTS     ||
    /** Macro CPI- ground clarity from Block 4 `A.5` Proof Sheet (`+1` or `-2`). */                                  // | || [O.4] FC_F3     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /** Micro -SI suite verdict from Block 4 `A.5` Proof Sheet (`+1`, `0`, `-1`, or `-2`). */                        // | || [O.4] FC_F4     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /** Count of ontological proof sections verified (`4`). */                                                       // | || [O.4] FC_F5     ||
    pub sections: u8,                                                                                                // | || [POD] SECS      ||
    /** Explicit zero alignment tail locking exact 12-byte C-ABI size (`0`). */                                      // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Tier-2 Unit Proof Sheet POD synthesized in `A.5`.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct UnitCommonProofSheet {                                                                                    // | || [O.4] PS_DEF    ||
    /** Earned Tier-2 unit baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`). */                         // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /** Four-bit pass mask across Sec 1..Sec 4 (`0x000F` when all 4 sections hold). */                               // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /** Zero when clean, else suite DAR subcode (`501`, `502`, or `503`). */                                         // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /** Section 1 static seals and calipers T4 verdict (`+1` or `-2`). */                                            // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /** Section 2 suite self-audit oracle check T4 verdict (`+1` or `-2`). */                                        // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /** Section 3 triad oracle verdict (`+1`, `0`, `-1`, or `-2`). */                                                // | || [O.4] PS_F6     ||
    pub sec3_triad: i8,                                                                                              // | || [POD] PS_S3     ||
    /** Section 4 emergent hub baton interlock verdict (`+1`, `0`, `-1`, or `-2`). */                                // | || [O.4] PS_F7     ||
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
// ||   : For Everyday Builders: Sets up clean shared-helper test vectors upfront before any external unit check runs.  : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Keeps curated `omnicheck::common` imports, vector pins, 12B Flight Card & 16B    : || [O.5] INTERMED  ||
// ||   :   Proof Sheet strictly in Block 2 before Block 3 builds fixtures and cross-leaf Proof Sheet oracles.          : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep, zero-unsafe Tier-2 `rust_opening.unit_test` enforcing         : || [O.5] ENGINE    ||
// ||   :   lockstep 1:1 parity with sealed Rung-2 (`0x0004`) `src/common/{ascii,paths,lex,vault,contracts,mod}.rs`.    : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.unit_test | zero_deps=true | zero_unsafe=true | repr_c=true                : || [O.6] POSTURE   ||
// ||   : @intake_posture+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Common Suite Fixtures & Proof Oracles     | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] Fixtures | [B.2] Fault Vectors | [B.3] Proof Oracles | [B.4] WHY/Contract    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]---------+ || [B.0] ORG CHART ||
// || | - [class] rust_body.unit_test : Pure fixture helpers & oracle predicates (zero `#[test]` leaked in Block 3).    | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   build_canonical_hierarchy  : Builds clean 4-level subsection/group & ASCII sample slices.    | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> build_hostile_common_input : Builds non-ASCII, traversal, overflow & orphan-group vectors.   | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   verify_common_*_oracle     : Evaluates all 5 leaf Proof Sheets & hub `0x0004` baton release. | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Audience WHY           : Strict zero-`#[test]` Body boundary + `@body_contract`.         | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Canonical Nominal Common Fixture Builders | Z=0 FIXTURES ]------------------------------------+ || [B.1] FIXTURES  ||
// || | DOC: WHAT - Builds repeatable clean ASCII, path, lexer, vault, and 4-level hierarchy fixtures for Block 4.      | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Grounded nominal fixtures keep Always-Pass and Emergence tests synchronized without copy-paste.     | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Pure static slices and constructors calling only the public `omnicheck::common` API.                | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Nominal Hierarchy & Framed Sample Builders ([MIN/REQ]) ]------------------------------------------- | || [B.1.1] NOM_FNS ||
// || | - - [ Group B.1.1.a: Valid 4-Level Block Outline Slice ] - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
/**
 * Returns a canonical valid 4-level `Block B` subsection/group fixture slice.
 */                                                                                                                  // | || [B.1] DOC_HR    ||
#[must_use]                                                                                                          // | || [B.1] MU_HR     ||
pub const fn canonical_hierarchy_lines() -> [&'static str; 2] {                                                      // | || [B.1] FN_HR     ||
    [                                                                                                                // | || [B.1] HR_0      ||
        "// || | ---[ B.1.1: Shared Helpers ]--- | ||",                                                              // | || [B.1] HR_1      ||
        "// || | - - [ Group B.1.1.a: Primitives ] - - | ||",                                                        // | || [B.1] HR_2      ||
    ]                                                                                                              // ==| || [B.1] HR_E      ||
}                                                                                                                    // | || [B.1] FN_HRE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Adversarial Common Fault Vector Builders | Z=0 FAULT_VECTORS ]------------------------------+ || [B.2] FAULTS    ||
// || | DOC: WHAT - Supplies hostile non-ASCII, traversal, vault-overflow, and orphan-group vectors cleanly.            | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves every Rung-2 Proof Sheet withholds `earned_baton == 0` with exact `E-CORE-0501..0904` codes. | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Pure deterministic builders with zero filesystem mutation, consumed by Never-Fail & Proof oracles.  | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Negative Fault-Injection Builders ([MIN/REQ]) ]---------------------------------------------------- | || [B.2.1] FAULT_FN||
// || | - - [ Group B.2.1.a: High-Byte, Traversal, Overflow & Orphan-Group Fixtures ] - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
/**
 * Returns an oversized 145-byte string overflowing `SOVEREIGN_VAULT_COLS` (`E-CORE-0801`).
 */                                                                                                                  // | || [B.2] DOC_OV    ||
#[must_use]                                                                                                          // | || [B.2] MU_OV     ||
pub fn build_vault_overflow_line() -> String {                                                                       // | || [B.2] FN_OV     ||
    "x".repeat(SOVEREIGN_VAULT_COLS + 2)                                                                           // ==| || [B.2] OV_RET    ||
}                                                                                                                    // | || [B.2] FN_OVE    ||
/**
 * Returns an adversarial Block B slice carrying one orphan group and one wrong-block subsection.
 */                                                                                                                  // | || [B.2] DOC_BH    ||
#[must_use]                                                                                                          // | || [B.2] MU_BH     ||
pub const fn hostile_hierarchy_lines() -> [&'static str; 2] {                                                        // | || [B.2] FN_BH     ||
    [                                                                                                                // | || [B.2] BH_0      ||
        "// || | - - [ Group B.1.1.a: Orphan ] - - | ||",                                                            // | || [B.2] BH_1      ||
        "// || | ---[ M.1.1: Wrong Block ]--- | ||",                                                                 // | || [B.2] BH_2      ||
    ]                                                                                                              // ==| || [B.2] BH_E      ||
}                                                                                                                    // | || [B.2] FN_BHE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Deterministic Proof-Sheet & Baton Oracle Predicates | Z=0 ORACLE ]----------------------------+ || [B.3] ORACLE    ||
// || | DOC: WHAT - Verifies all 5 Rung-2 leaf Proof Sheets & `common_proof_sheet` across nominal and hostile vectors.  | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Concentrates verification predicates in Block 3 so Block 4 `#[test]`s and `A.5` share one oracle.   | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Returns `UnitCommonStatus::Proceed` only when every leaf baton releases cleanly and faults withhold.| || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Rung-2 Leaf & Hub Proof-Sheet Oracles ([MIN/REQ]) ]------------------------------------------------ | || [B.3.1] ORACLE_F||
// || | - - [ Group B.3.1.a: Five-Leaf Nominal Release & Fail-Fast Withholding Oracles ] - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/**
 * Verifies Rung-2A (`ascii`) and Rung-2B (`paths`) Proof Sheets across nominal and fault vectors.
 */                                                                                                                  // | || [B.3] DOC_O1    ||
#[must_use]                                                                                                          // | || [B.3] MU_O1     ||
pub fn verify_ascii_paths_proof_oracle() -> UnitCommonStatus {                                                       // | || [B.3] FN_O1     ||
    let a_ok = ascii_proof_sheet(Some(b"ok\n"));                                                                     // | || [B.3] O1_AOK    ||
    let a_bad = ascii_proof_sheet(Some(b"\xFF"));                                                                    // | || [B.3] O1_ABD    ||
    let p_ok = paths_proof_sheet(Some(Path::new("Cargo.toml")));                                                     // | || [B.3] O1_POK    ||
    let p_bad = paths_proof_sheet(Some(Path::new("../escape.rs")));                                                  // | || [B.3] O1_PBD    ||
    if !ascii_static_proof()                                                                                         // | || [B.3] O1_C1     ||
        || !paths_static_proof()                                                                                     // | || [B.3] O1_C2     ||
        || a_ok.earned_baton >> 16 != ASCII_BATON_BIT                                                                // | || [B.3] O1_C3     ||
        || a_bad.earned_baton != 0                                                                                   // | || [B.3] O1_C4     ||
        || a_bad.escalation_code != 501                                                                              // | || [B.3] O1_C5     ||
        || p_ok.earned_baton >> 16 != PATHS_BATON_BIT                                                                // | || [B.3] O1_C6     ||
        || p_bad.earned_baton != 0                                                                                   // | || [B.3] O1_C7     ||
        || p_bad.escalation_code != 601                                                                              // | || [B.3] O1_C8     ||
    {                                                                                                                // | || [B.3] O1_CB     ||
        return UnitCommonStatus::Rollback;                                                                           // | || [B.3] O1_RB     ||
    }                                                                                                                // | || [B.3] O1_CE     ||
    UnitCommonStatus::Proceed                                                                                      // ==| || [B.3] O1_OK     ||
}                                                                                                                    // | || [B.3] FN_O1E    ||
/**
 * Verifies Rung-2C (`lex`), Rung-2D (`vault`), Rung-2E (`contracts`), and Rung-2F hub Proof Sheets.
 */                                                                                                                  // | || [B.3] DOC_O2    ||
#[must_use]                                                                                                          // | || [B.3] MU_O2     ||
pub fn verify_lex_vault_contracts_hub_oracle() -> UnitCommonStatus {                                                 // | || [B.3] FN_O2     ||
    let over = build_vault_overflow_line();                                                                          // | || [B.3] O2_OV     ||
    let l_ok = lex_proof_sheet(false, 0, false);                                                                     // | || [B.3] O2_LOK    ||
    let l_bad = lex_proof_sheet(false, LEX_MAX_BLOCK_DEPTH + 1, false);                                              // | || [B.3] O2_LBD    ||
    let v_ok = vault_proof_sheet(Some("let x = 1;"), SOVEREIGN_VAULT_COLS);                                          // | || [B.3] O2_VOK    ||
    let v_bad = vault_proof_sheet(Some(&over), SOVEREIGN_VAULT_COLS);                                                // | || [B.3] O2_VBD    ||
    let c_ok = contracts_proof_sheet(Some("rust_body.lib"));                                                         // | || [B.3] O2_COK    ||
    let c_bad = contracts_proof_sheet(Some("BAD..TOKEN"));                                                           // | || [B.3] O2_CBD    ||
    let h_ok = common_proof_sheet(COMMON_FULL_MASK);                                                                 // | || [B.3] O2_HOK    ||
    let h_bad = common_proof_sheet(0);                                                                               // | || [B.3] O2_HBD    ||
    if !lex_static_proof()                                                                                           // | || [B.3] O2_C1     ||
        || !vault_static_proof()                                                                                     // | || [B.3] O2_C2     ||
        || !contracts_static_proof()                                                                                 // | || [B.3] O2_C3     ||
        || l_ok.earned_baton >> 16 != LEX_BATON_BIT                                                                  // | || [B.3] O2_C4     ||
        || l_bad.earned_baton != 0                                                                                   // | || [B.3] O2_C5     ||
        || l_bad.escalation_code != 702                                                                              // | || [B.3] O2_C6     ||
        || v_ok.earned_baton >> 16 != VAULT_BATON_BIT                                                                // | || [B.3] O2_C7     ||
        || v_bad.earned_baton != 0                                                                                   // | || [B.3] O2_C8     ||
        || v_bad.escalation_code != 801                                                                              // | || [B.3] O2_C9     ||
        || c_ok.earned_baton >> 16 != CONTRACTS_BATON_BIT                                                            // | || [B.3] O2_C10    ||
        || c_bad.earned_baton != 0                                                                                   // | || [B.3] O2_C11    ||
        || c_bad.escalation_code != 901                                                                              // | || [B.3] O2_C12    ||
        || h_ok.earned_baton >> 16 != COMMON_CRATE_BATON_RUNG2                                                       // | || [B.3] O2_C13    ||
        || h_bad.earned_baton != 0                                                                                   // | || [B.3] O2_C14    ||
        || h_bad.escalation_code != 401                                                                              // | || [B.3] O2_C15    ||
    {                                                                                                                // | || [B.3] O2_CB     ||
        return UnitCommonStatus::Rollback;                                                                           // | || [B.3] O2_RB     ||
    }                                                                                                                // | || [B.3] O2_CE     ||
    UnitCommonStatus::Proceed                                                                                      // ==| || [B.3] O2_OK     ||
}                                                                                                                    // | || [B.3] FN_O2E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Keeps test samples and expected outcomes neat so failures point straight to the bug.   : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Separates fixture builders and Proof Sheet oracles cleanly inside Block 3 so     : || [B.4] INTERMED  ||
// ||   :   Block 4 `#[test]` cases stay concise and readable with zero `#[test]` attributes leaked into Block 3.       : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Tier-2 `rust_body.unit_test` boundary proving all 5 Rung-2     : || [B.4] ENGINE    ||
// ||   :   leaves plus `common/mod.rs` release `0x0004` cleanly and withhold `0` on every injected failure mode.       : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.unit_test | archetype=verification_probe | subsystems=3 | zero_deps=true       : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri | schema_tier=standard                         : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ subsections=3 | groups=3                                                                      : || [B.4] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Common Tier-2 QA Bench  | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Tier-2 Common Unit DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]--------------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.unit_test : External 1:1 Tier-2 verification suite for `src/common/`.                      | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 6 static calipers pinning Rung 1/2 seals, `0x0007` & 12B/16B POD layouts.    | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `unit_common_self_audit` exercising `common_self_audit` + both oracles.      | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `unit_common_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP`.           | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Unit Suite  : 4 live `#[test]` functions covering all 5 leaves, commit gates & hub baton.  | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `unit_common_proof_sheet` synthesizing 16B baton POD (`1x`).      | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`AUDIT --> CLOSING`).                  | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED (All 4) | 0:AWAIT (Rest) | -1:ROLLBACK (0501/0502) | NULL:HALT (0503).                 | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (6 Compile-Time Suite & POD Calipers) | Z=0 CALIBERS ]----------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks Rung 1/2 seals, `0x0007`, suite counts, 12B Card, 16B ProofSheet & T4 enum discriminants.     | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero-cost compile-time assertions stop test-suite ABI or foundation-mask drift before runtime.      | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Six `const _: () = assert!(...)` expressions evaluated by `rustc` on every `cargo test` build.      | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Foundation Seal & Suite POD Assertions ([MIN/REQ]) ]---------------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Six Zero-Cost Compile-Time Tier-2 Calipers ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(UNIT_COMMON_REV == 5 && ERROR_SEALED == 1 && COMMON_SEALED == 1);                            // ==| || [A.1] SEAL_PIN  ||
const _: () = assert!(COMMON_FULL_MASK == 0x1F && COMMON_CUMULATIVE_BATON == 0x0007);                              // ==| || [A.1] BATON_PIN ||
const _: () = assert!(UNIT_COMMON_STATIC_ASSERTS == 6 && UNIT_COMMON_TEST_COUNT == 4);                             // ==| || [A.1] CNT_PIN   ||
const _: () = assert!(core::mem::size_of::<UnitCommonFlightCard>() == 12);                                         // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<UnitCommonProofSheet>() == 16);                                         // ==| || [A.1] PS_SIZE   ||
const _: () = assert!(                                                                                               // | || [A.1] T4_OPEN   ||
    (UnitCommonStatus::Proceed as i8) == 1 && (UnitCommonStatus::Await as i8) == 0                                   // | || [A.1] T4_POS    ||
        && (UnitCommonStatus::Rollback as i8) == -1 && (UnitCommonStatus::Halt as i8) == -2                          // | || [A.1] T4_NEG    ||
);                                                                                                                 // ==| || [A.1] T4_PIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive Suite Self-Audit) | Z=0 RUNTIME PROBE ]-------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Runs `unit_common_self_audit` verifying Rung-2 `common_self_audit` and Block 3 Proof oracles.       | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Guards against vacuous external tests that pass silently when Rung-2 baton interlocks break.        | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive check consumed 1x by `unit_common_proof_sheet` and Block 4 `#[test]` verification.  | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Suite Oracle & Rung-2 Self-Audit Probe ([MIN/REQ]) ]----------------------------------------------- | || [A.2.1] PROBE   ||
// || | - - [ Group A.2.1.a: External Rung-2 & Proof-Sheet Oracle Verification ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * Executes non-destructive Tier-2 suite self-audit across Rung-2 `common_self_audit` & oracles.
 *
 * # Errors
 * Returns `Err("[E-TEST-0503] ...")` if `common_self_audit()` fails, or `Err("[E-TEST-0502] ...")`
 * if either Proof Sheet baton oracle detects a contract mismatch.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn unit_common_self_audit() -> Result<(), &'static str> {                                                        // | || [A.2] SELF      ||
    if common_self_audit().is_err() {                                                                                // | || [A.2] SA_UP     ||
        return Err("[E-TEST-0503] unit::common self-audit failed: src/common self-audit failed");                    // | || [A.2] SA_E1     ||
    }                                                                                                                // | || [A.2] SA_UPE    ||
    if verify_ascii_paths_proof_oracle() != UnitCommonStatus::Proceed                                                // | || [A.2] SA_C1     ||
        || verify_lex_vault_contracts_hub_oracle() != UnitCommonStatus::Proceed                                      // | || [A.2] SA_C2     ||
    {                                                                                                                // | || [A.2] SA_CB     ||
        return Err("[E-TEST-0502] unit::common self-audit failed: Proof Sheet baton oracle drift");                  // | || [A.2] SA_E2     ||
    }                                                                                                                // | || [A.2] SA_CE     ||
    Ok(())                                                                                                         // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Assertions, Signal Triad & DAR Map | AUDIT --> CLOSING ]----------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `unit_common_triad_gate` (`Catch`/`Throw`/`Tripwire`) and maps 4-Signal Quad + `DAR_MAP`.      | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) when suite invariants drift before reporting Tier-2 unit readiness.           | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Runs `unit_common_self_audit()` and checks `common_proof_sheet(COMMON_FULL_MASK)` cleanly.          | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Suite Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------ | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: Triad Interlock & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/**
 * Runs the Tier-2 unit-suite Signal Triad gate returning [`UnitCommonStatus`].
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] TG_MU     ||
pub fn unit_common_triad_gate() -> UnitCommonStatus {                                                                // | || [A.3] TRIAD_FN  ||
    if unit_common_self_audit().is_err() {                                                                           // | || [A.3] GATE_WIRE ||
        return UnitCommonStatus::Halt;                                                                               // | || [A.3] HALT_RET  ||
    }                                                                                                                // | || [A.3] GATE_END  ||
    let hub_ps = common_proof_sheet(COMMON_FULL_MASK);                                                               // | || [A.3] HUB_PS    ||
    if hub_ps.earned_baton == 0 {                                                                                    // | || [A.3] HUB_CHK   ||
        return UnitCommonStatus::Rollback;                                                                           // | || [A.3] HUB_RB    ||
    }                                                                                                                // | || [A.3] HUB_END   ||
    UnitCommonStatus::Proceed                                                                                      // ==| || [A.3] EVAL_RET  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Unit-Suite Signal Semantics                         | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_seal_pins@R20 | A.2=proof_oracles@R10 | A.3=triad_gate@R15 | A.4=four_sec_tests@R5           | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Live Four-Section External Unit Tests | Z=0 UNIT_TESTS ]--------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Executes all 4 canonical `#[test]` sections covering all 5 common leaves, commits & hub baton.      | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Lockstep 1:1 external coverage ensures public API & Proof Sheet baton contracts hold under Cargo.   | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Executed directly by `cargo test --test unit_tests common::` with zero test leakage outside Block 4.| || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section External Unit Test Functions ([STD]) ]------------------------------------------------ | || [A.4.1] UNIT_FNS||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[test]                                                                                                              // | || [A.4] T1_ATTR   ||
fn test_unit_common_sec1_always_pass_leaves_and_commit_gates() {                                                     // | || [A.4] SEC1_PASS ||
    let a_card = ascii_flight_card(Some(b"ok\n"));                                                                   // | || [A.4] T1_AC     ||
    let p_card = paths_flight_card(Some(Path::new("Cargo.toml")));                                                   // | || [A.4] T1_PC     ||
    let l_card = lex_flight_card(false, 0, false);                                                                   // | || [A.4] T1_LC     ||
    let v_card = vault_flight_card(Some("let x = 1;"), SOVEREIGN_VAULT_COLS);                                        // | || [A.4] T1_VC     ||
    let c_card = contracts_flight_card(Some("rust_body.lib"));                                                       // | || [A.4] T1_CC     ||
    assert_eq!(url_decode_ascii("%3CT7%3E"), "<T7>");                                                                // | || [A.4] T1_URL    ||
    assert_eq!(lower_extension(Path::new("file.RS")), "rs");                                                         // | || [A.4] T1_EXT    ||
    assert!(is_cargo_manifest_toml_path(Path::new("Cargo.toml")));                                                   // | || [A.4] T1_CMAN   ||
    assert!(is_cargo_config_toml_path(Path::new(".cargo/config.toml")));                                             // | || [A.4] T1_CCFG   ||
    assert!(is_cmake_module_path(Path::new("cmake/foo.cmake")));                                                     // | || [A.4] T1_CMK    ||
    assert!(is_makefile_forwarder_path(Path::new("Makefile"), "makefile_body.forwarder"));                           // | || [A.4] T1_MK     ||
    assert!(is_c_sub_orchestrator_path(Path::new("x_sub_orchestrator.h"), ""));                                      // | || [A.4] T1_CSO    ||
    assert!(is_templates_dir_path(Path::new("validator/templates/rust/body_block.rs")));                             // | || [A.4] T1_TPL    ||
    assert_eq!(strip_unquoted_hash("v = \"a#b\" # comment").trim(), "v = \"a#b\"");                                  // | || [A.4] T1_HSH    ||
    assert!(can_commit_ascii_card(&a_card) && commit_ascii_clean(&a_card, b"ok\n") == Ok(3));                        // | || [A.4] T1_CA     ||
    assert!(can_commit_paths_card(&p_card));                                                                         // | || [A.4] T1_CP1    ||
    assert_eq!(commit_normalized_ext(&p_card, Path::new("a.RS")).as_deref(), Ok("rs"));                              // | || [A.4] T1_CP2    ||
    assert!(can_commit_lex_card(&l_card) && commit_stripped_hash(&l_card, "a=1 # x") == Ok("a=1 "));                 // | || [A.4] T1_CL     ||
    assert!(can_commit_vault_card(&v_card) && commit_vault_pillar_col(&v_card, 143) == Ok(122));                     // | || [A.4] T1_CV     ||
    assert!(can_commit_contracts_card(&c_card));                                                                     // | || [A.4] T1_CC2A   ||
    assert!(commit_split_class(&c_card, "rust_body.lib").is_ok());                                                   // | || [A.4] T1_CC2B   ||
}                                                                                                                    // | || [A.4] T1_END    ||
#[test]                                                                                                              // | || [A.4] T2_ATTR   ||
fn test_unit_common_sec2_never_fail_rejects_faults_and_withholds_batons() {                                          // | || [A.4] SEC2_FAIL ||
    let mut c_blk = false;                                                                                           // | || [A.4] T2_CB     ||
    let mut r_dep = 0usize;                                                                                          // | || [A.4] T2_RD     ||
    let mut g_blk = false;                                                                                           // | || [A.4] T2_GB     ||
    assert_eq!(find_non_ascii(b"ok\n\xFE"), Some((2, 0xFE)));                                                        // | || [A.4] T2_NA     ||
    assert_eq!(find_carriage_return(b"a\r\n"), Some(1));                                                             // | || [A.4] T2_CR     ||
    assert!(has_parent_traversal(Path::new("../escape")));                                                           // | || [A.4] T2_TRV    ||
    assert_eq!(strip_c_comments_on_line("int x; /* c */ // tail", &mut c_blk).trim(), "int x;");                     // | || [A.4] T2_CC     ||
    let rc_out = strip_rust_comments_on_line("let a = 1; /* o /* i */ e */", &mut r_dep);                            // | || [A.4] T2_RC1    ||
    assert_eq!(rc_out.trim(), "let a = 1;");                                                                         // | || [A.4] T2_RC2    ||
    assert_eq!(r_dep, 0);                                                                                            // | || [A.4] T2_RD0    ||
    assert!(!has_rust_std_import("let s = \"use std::fs;\";"));                                                      // | || [A.4] T2_RS     ||
    assert!(!has_rust_heap_alloc("let s = \"Vec::new()\";"));                                                        // | || [A.4] T2_RH     ||
    assert_eq!(scan_go_import_line("import \"C\"", &mut g_blk), (true, false));                                      // | || [A.4] T2_GO     ||
    assert!(!is_md_v2_seal_exempt_line("normal markdown line"));                                                     // | || [A.4] T2_MD     ||
    assert!(parse_contract_kv_tokens("k=v | | a=b").is_none());                                                      // | || [A.4] T2_KV     ||
    let (_, _, errs) = audit_subsection_group_hierarchy('B', &hostile_hierarchy_lines(), 1);                         // | || [A.4] T2_HR     ||
    assert_eq!(errs.len(), 2);                                                                                       // | || [A.4] T2_HE     ||
}                                                                                                                    // | || [A.4] T2_END    ||
#[test]                                                                                                              // | || [A.4] T3_ATTR   ||
fn test_unit_common_sec3_invariants_decor_zones_contracts_and_id() {                                                 // | || [A.4] SEC3_INV  ||
    let mut zm = ColumnZoneMetrics::default();                                                                       // | || [A.4] T3_ZM     ||
    zm.record(ColumnZone::Golden);                                                                                   // | || [A.4] T3_ZG     ||
    assert_eq!(zm.asymmetric_score_100(), 100);                                                                      // | || [A.4] T3_ZS     ||
    assert!(is_multiline_doc_window_open("/*!"));                                                                    // | || [A.4] T3_MDW    ||
    assert_eq!(md_fence_marker("```rust"), Some((b'`', 3)));                                                         // | || [A.4] T3_FNC    ||
    assert!(contains_z_compact("[Z:+1] META", "Z=+1"));                                                              // | || [A.4] T3_ZC     ||
    assert_eq!(strip_metadata_line_decor("// || : @id ok : ||", SOVEREIGN_VAULT_COLS), "@id ok");                    // | || [A.4] T3_DEC    ||
    let pairs = parse_pipe_kv_pairs("class=rust_body.bin | zero_deps=true");                                         // | || [A.4] T3_PKV    ||
    assert_eq!(pairs.len(), 2);                                                                                      // | || [A.4] T3_PL     ||
    assert_eq!(split_dotted_class("rust_body.bin"), ("rust_body", Some("bin")));                                     // | || [A.4] T3_SDC    ||
    assert_eq!(split_class_and_subclass("rust_body.bin"), Ok(("rust_body", Some("bin"))));                           // | || [A.4] T3_SCS    ||
    let (subs, grps, errs) = audit_subsection_group_hierarchy('B', &canonical_hierarchy_lines(), 1);                 // | || [A.4] T3_HR     ||
    assert_eq!((subs.len(), grps.len(), errs.len()), (1, 1, 0));                                                     // | || [A.4] T3_HOK    ||
    assert_eq!(COMMON_MODULE_ID, "omnicode.track7.validator.omnicheck.common");                                      // | || [A.4] T3_CID    ||
    assert_eq!(UNIT_COMMON_MODULE_ID, "omnicode.track7.validator.omnicheck.tests.unit.common");                      // | || [A.4] T3_UID    ||
}                                                                                                                    // | || [A.4] T3_END    ||
#[test]                                                                                                              // | || [A.4] T4_ATTR   ||
fn test_unit_common_sec4_emergence_proof_sheet_baton_and_readiness() {                                               // | || [A.4] SEC4_EMER ||
    let hub = common_flight_card();                                                                                  // | || [A.4] T4_HUB    ||
    let suite_ps = unit_common_proof_sheet();                                                                        // | || [A.4] T4_SPS    ||
    let suite_card = unit_common_flight_card();                                                                      // | || [A.4] T4_SFC    ||
    assert!(common_self_audit().is_ok());                                                                            // | || [A.4] T4_CSA    ||
    assert!(is_common_ready() && common_status() == "READY");                                                        // | || [A.4] T4_CRDY   ||
    assert_eq!(common_active_mask(), COMMON_FULL_MASK);                                                              // | || [A.4] T4_CMSK   ||
    assert_eq!(project_common_hub_rail(&hub), "CLEAR:PROCEED");                                                      // | || [A.4] T4_HR     ||
    assert!(can_commit_common_hub(&hub));                                                                            // | || [A.4] T4_HC     ||
    assert_eq!(commit_common_rung_baton(&hub), Ok(COMMON_CRATE_BATON_RUNG2));                                        // | || [A.4] T4_HB     ||
    assert_eq!(unit_common_triad_gate(), UnitCommonStatus::Proceed);                                                 // | || [A.4] T4_TG     ||
    assert_eq!(suite_ps.validity, 1);                                                                                // | || [A.4] T4_SV     ||
    assert_eq!(suite_ps.soundness, 1);                                                                               // | || [A.4] T4_SS     ||
    assert_eq!(suite_ps.criteria_mask, 0x000F);                                                                      // | || [A.4] T4_SM     ||
    assert_eq!(suite_ps.escalation_code, 0);                                                                         // | || [A.4] T4_SE     ||
    assert_eq!(suite_ps.earned_baton >> 16, UNIT_COMMON_BATON_BIT);                                                  // | || [A.4] T4_SB     ||
    assert_eq!(project_unit_common_double_rail(&suite_card), "CLEAR:PROCEED");                                       // | || [A.4] T4_DR     ||
    assert_eq!(project_unit_common_tryte5(&suite_card), Tryte5Trunk::Proceed.as_u8());                               // | || [A.4] T4_T5     ||
    assert!(can_commit_unit_common(&suite_card));                                                                    // | || [A.4] T4_CC     ||
    assert_eq!(commit_unit_common_verdict(&suite_card), Ok(UNIT_COMMON_BATON_BIT));                                  // | || [A.4] T4_CV     ||
    assert!(is_unit_common_ready() && unit_common_status() == "READY");                                              // | || [A.4] T4_UR     ||
}                                                                                                                    // | || [A.4] T4_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Tier-2 Unit Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]---------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `UnitCommonProofSheet` evaluating Sec 1..Sec 4 once (`1x`) + Rung-2 baton relay.    | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Proves the Tier-2 test bench itself earns a physical baton before Block 5 certifies readiness.      | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `C.1` (`unit_common_flight_card`) & `C.4` (`can_commit_unit_common`).        | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Unit-Suite Proof Sheet Synthesizer ([STD]) ]----------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: Section Verdicts, Executable `unit_common_proof_sheet` & Baton Interlock ] - - - - - - -   | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates Tier-2 suite criteria once (`1x`) and synthesizes a 16-byte [`UnitCommonProofSheet`].
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn unit_common_proof_sheet() -> UnitCommonProofSheet {                                                           // | || [A.5] FN_PS     ||
    let sec1: i8 = if ERROR_SEALED == 1 && COMMON_SEALED == 1 && ascii_static_proof() {                              // | || [A.5] PS_S1A    ||
        1                                                                                                            // | || [A.5] PS_S1B    ||
    } else {                                                                                                         // | || [A.5] PS_S1C    ||
        -2                                                                                                           // | || [A.5] PS_S1D    ||
    };                                                                                                               // | || [A.5] PS_S1E    ||
    let sec2: i8 = if unit_common_self_audit().is_ok() { 1 } else { -2 };                                            // | || [A.5] PS_S2     ||
    let hub_ps = common_proof_sheet(COMMON_FULL_MASK);                                                               // | || [A.5] PS_HUB    ||
    let sec3: i8 = if sec1 > 0 && sec2 > 0 && hub_ps.earned_baton != 0 {                                             // | || [A.5] PS_S3A    ||
        UnitCommonStatus::Proceed as i8                                                                              // | || [A.5] PS_S3B    ||
    } else if sec1 <= 0 || sec2 <= 0 {                                                                               // | || [A.5] PS_S3C    ||
        UnitCommonStatus::Halt as i8                                                                                 // | || [A.5] PS_S3D    ||
    } else {                                                                                                         // | || [A.5] PS_S3E    ||
        UnitCommonStatus::Rollback as i8                                                                             // | || [A.5] PS_S3F    ||
    };                                                                                                               // | || [A.5] PS_S3G    ||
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
        503                                                                                                          // | || [A.5] PS_E3     ||
    } else {                                                                                                         // | || [A.5] PS_E4     ||
        502                                                                                                          // | || [A.5] PS_E5     ||
    };                                                                                                               // | || [A.5] PS_EE     ||
    let earned_baton: u32 = if validity > 0 && t4 >= 0 {                                                             // | || [A.5] PS_B0     ||
        (UNIT_COMMON_BATON_BIT << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                                // ==| || [A.5] PS_B1     ||
    } else {                                                                                                         // | || [A.5] PS_B2     ||
        0                                                                                                            // | || [A.5] PS_B3     ||
    };                                                                                                               // | || [A.5] PS_BE     ||
    UnitCommonProofSheet {                                                                                           // | || [A.5] PS_LIT    ||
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
// ||   : For Everyday Builders: Runs all four check groups automatically so shared-helper bugs never slip through.     : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Houses 6 static calipers, `unit_common_self_audit`, Signal Triad, DAR_MAP, 4     : || [A.6] INTERMED  ||
// ||   :   `#[test]` functions & executable `unit_common_proof_sheet` inside Block 4 with zero test leakage outside.   : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep external Rust 2024 Tier-2 mirror (`rust_unit_suite`) proving   : || [A.6] ENGINE    ||
// ||   :   1:1 Rung-2 `src/common/` parity, baton release, fail-fast withholding & closing telemetry under cargo test. : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=rust_audit.unit_test | archetype=rust_unit_suite | domain=tests | subsystems=3          : || [A.6] CONTRACT  ||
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
// || +---[ C.0: CLOSING INDEX (class=rust_closing.unit_test | role=unit_test_suite | AUDIT --> CLOSING) | Z=0 PORT ]---+ || [C.0] INDEX     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Suite Readiness : `unit_common_flight_card`, `is_unit_common_ready` (main OMITTED). | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors  : Live Double-Rail & Tryte5 projectors + 4 safe-stop positions.     | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Suite Seal      : `UNIT_COMMON_MODULE_ID`, `UNIT_COMMON_SEALED` & Block 4 A.5 ref.  | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate     : `can_commit_unit_common`, `commit_unit_common_verdict` & contract.| || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rd  : Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.       | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Suite Flight Card & Readiness Port (`main()` [OMITTED]) | Z=0 EXEC ]---------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Publishes `unit_common_flight_card`, `is_unit_common_ready` & `unit_common_status` from A.5 (`1x`). | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Test binaries delegate `fn main()` to `cargo test` (`[OMITTED]`) while consuming A.5 Proof Sheets.  | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Single-pass `unit_common_proof_sheet()` call populates the 12B Flight Card without duplicate runs.  | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Suite Flight Card & Harness Readiness Handshake ([MIN/REQ]) ]-------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Suite Rollup & Status Port ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
/**
 * Populates a 12-byte [`UnitCommonFlightCard`] from Block 4 `A.5` [`unit_common_proof_sheet`].
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn unit_common_flight_card() -> UnitCommonFlightCard {                                                           // | || [C.1] FN_FC     ||
    let ps = unit_common_proof_sheet();                                                                              // | || [C.1] FC_PS     ||
    UnitCommonFlightCard {                                                                                           // | || [C.1] FC_LIT    ||
        static_asserts: UNIT_COMMON_STATIC_ASSERTS,                                                                  // | || [C.1] FC_SA     ||
        unit_tests: UNIT_COMMON_TEST_COUNT,                                                                          // | || [C.1] FC_UT     ||
        macro_cpi: ps.sec2_validate,                                                                                 // | || [C.1] FC_MC     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_MS     ||
        sections: UNIT_COMMON_SECTIONS,                                                                              // | || [C.1] FC_SEC    ||
        reserved: 0,                                                                                                 // | || [C.1] FC_PAD    ||
    }                                                                                                                // | || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when this Tier-2 suite earns a baton via [`unit_common_proof_sheet`].
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_unit_common_ready() -> bool {                                                                              // | || [C.1] FN_RDY    ||
    unit_common_proof_sheet().earned_baton != 0                                                                      // | || [C.1] RDY_B     ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for lightweight Tier-2 harness diagnostics.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn unit_common_status() -> &'static str {                                                                        // | || [C.1] FN_STS    ||
    if is_unit_common_ready() { "READY" } else { "UNAVAILABLE" }                                                     // | || [C.1] STS_B     ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || | NOTE (Test Harness): Custom `fn main()` is intentionally [OMITTED]; `cargo test` drives Block 4 `#[test]`s.     | || [C.1] OMIT_NOTE ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Live Double-Rail DAR Projectors | Z=0 PROJECT ]--------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `UnitCommonFlightCard` onto 4 safe-stop T4 exits, Double-Rail posture & Tryte5 octets.     | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - A red test triggers DAR `HALT:ROLLBACK` with exact Tryte5 coordinates instead of eroding checks.    | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Const projectors walk `Closing <-- Audit <-- Subject` onto `CLEAR/THROW/TRIP` & `243..=255`.        | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Live Projectors ([MIN/REQ]) ]----------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits, Reverse-Walk Rails & Projection Functions ] - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( All 4 common unit sections green under `cargo test`; 12B Card & 16B Proof clear )   | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Optional/quarantined test vector paused calmly at Tryte5 245 pending review )       | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Failing assertion or Proof Sheet drift -> Closing <-- Audit DAR triage )            | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Broken static caliper or self-audit locks suite closed at Tryte5 243 )              | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects a [`UnitCommonFlightCard`] onto its Double-Rail `Macro CPI- : Micro -SI` posture label.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_unit_common_double_rail(card: &UnitCommonFlightCard) -> &'static str {                          // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= (UnitCommonStatus::Halt as i8) {                                      // | || [C.2] PRL_H     ||
        "TRIP:HALT"                                                                                                  // | || [C.2] PRL_HR    ||
    } else if card.micro_si == (UnitCommonStatus::Rollback as i8) {                                                  // | || [C.2] PRL_R     ||
        "THROW:ROLLBACK"                                                                                             // | || [C.2] PRL_RR    ||
    } else if card.micro_si == (UnitCommonStatus::Await as i8) {                                                     // | || [C.2] PRL_A     ||
        "CLEAR:AWAIT"                                                                                                // | || [C.2] PRL_AR    ||
    } else {                                                                                                         // | || [C.2] PRL_P     ||
        "CLEAR:PROCEED"                                                                                            // ==| || [C.2] PRL_PR    ||
    }                                                                                                                // | || [C.2] PRL_END   ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Projects a [`UnitCommonFlightCard`] onto its Track 0 aligned Tryte5 sentinel octet (`243..=246`).
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_unit_common_tryte5(card: &UnitCommonFlightCard) -> u8 {                                         // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= 0 || card.micro_si <= (UnitCommonStatus::Halt as i8) {                                      // | || [C.2] PT5_H     ||
        Tryte5Trunk::Halt.as_u8()                                                                                    // | || [C.2] PT5_HR    ||
    } else if card.micro_si == (UnitCommonStatus::Rollback as i8) {                                                  // | || [C.2] PT5_R     ||
        Tryte5Trunk::Rollback.as_u8()                                                                                // | || [C.2] PT5_RR    ||
    } else if card.micro_si == (UnitCommonStatus::Await as i8) {                                                     // | || [C.2] PT5_A     ||
        Tryte5Trunk::Await.as_u8()                                                                                   // | || [C.2] PT5_AR    ||
    } else {                                                                                                         // | || [C.2] PT5_P     ||
        Tryte5Trunk::Proceed.as_u8()                                                                               // ==| || [C.2] PT5_PR    ||
    }                                                                                                                // | || [C.2] PT5_END   ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Suite Identity Seal & Earned Verification Baton | Z=0 RECORD ]----------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `UNIT_COMMON_MODULE_ID` matching Block 1 `@id` and `UNIT_COMMON_SEALED` earned baton.     | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Pairs this Tier-2 external unit suite cleanly 1:1 with sealed Rung-2 `src/common/mod.rs`.           | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of `C.4` `[COMMIT]`.       | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Suite Identity Constant & Earned Baton ([MIN/REQ]) ]----------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Suite ID & Verification Baton ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
/**
 * Canonical dot-separated module identity constant for `tests/unit/common/mod.rs`.
 */                                                                                                                  // | || [C.3] DOC_ID    ||
pub const UNIT_COMMON_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.tests.unit.common";                     // | || [C.3] SEAL_ID   ||
/**
 * Earned compile-time verification baton certifying lockstep Tier-2 closure (`1`).
 */                                                                                                                  // | || [C.3] DOC_SLD   ||
pub const UNIT_COMMON_SEALED: u32 = 1;                                                                             // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Suite Verdict Commit Gate & @closing_contract | Z=0 COMMIT ]---------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces the Commit Law in live `const fn` releasing Tier-2 baton `0x0004` + `@closing_contract`.   | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Refuses to sign off external unit closure unless all 4 sections and 6 calipers stand verified.      | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_unit_common` checks 12B POD pins; `commit_unit_common_verdict` returns `Ok(0x0004)`.    | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Suite Commit Law Predicate & Baton Release Gate ([STD]) ]------------------------------------------ | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On Suite Commit Predicate & `0x0004` Verdict Emitter ] - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release Tier-2 baton `0x0004`.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_unit_common(card: &UnitCommonFlightCard) -> bool {                                           // | || [C.4] FN_CAN    ||
    ERROR_SEALED == 1                                                                                                // | || [C.4] CAN_R1    ||
        && COMMON_SEALED == 1                                                                                        // | || [C.4] CAN_R2    ||
        && UNIT_COMMON_SEALED == 1                                                                                   // | || [C.4] CAN_SLD   ||
        && !UNIT_COMMON_MODULE_ID.is_empty()                                                                         // | || [C.4] CAN_ID    ||
        && card.static_asserts == UNIT_COMMON_STATIC_ASSERTS                                                         // | || [C.4] CAN_SA    ||
        && card.unit_tests == UNIT_COMMON_TEST_COUNT                                                                 // | || [C.4] CAN_UT    ||
        && card.sections == UNIT_COMMON_SECTIONS                                                                     // | || [C.4] CAN_SEC   ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_MC    ||
        && card.micro_si == (UnitCommonStatus::Proceed as i8)                                                        // | || [C.4] CAN_MS    ||
        && card.reserved == 0                                                                                      // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_unit_common`] and releases Tier-2 baton (`0x0004`).
 *
 * # Errors
 * Returns `Err("E-TEST-0503")` on halt or `Err("E-TEST-0502")` on rollback/incomplete suite state.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_unit_common_verdict(card: &UnitCommonFlightCard) -> Result<u32, &'static str> {                  // | || [C.4] FN_CMT    ||
    if !can_commit_unit_common(card) {                                                                               // | || [C.4] CMT_CHK   ||
        if card.macro_cpi <= 0 || card.micro_si <= (UnitCommonStatus::Halt as i8) {                                  // | || [C.4] CMT_H     ||
            return Err("E-TEST-0503");                                                                               // | || [C.4] CMT_HE    ||
        }                                                                                                            // | || [C.4] CMT_H2    ||
        return Err("E-TEST-0502");                                                                                   // | || [C.4] CMT_RE    ||
    }                                                                                                                // | || [C.4] CMT_CE    ||
    Ok(UNIT_COMMON_BATON_BIT)                                                                                      // ==| || [C.4] CMT_OK    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Releases Tier-2 baton `0x0004` ONLY when all 4 sections & 6 calipers pass (`+1:PROCEED`).           | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.unit_test | archetype=rust_closing_port | role=unit_test_suite             | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=test_harness | flight_card=true | readiness_probe=true | module_id=true            | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                | || [C.4] CONTR_5   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Confirms every shared helper in `omnicheck::common` works cleanly from outside.        : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Mirrors `src/common/` 1:1 with Block 3 fixtures/oracles, Block 4 4-section       : || [C.5] INTERMED  ||
// ||   :   `#[test]`s + 1x Proof Sheet, and Block 5 Flight Card / commit gate under `class=rust_closing.unit_test`.    : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Tier-2 external suite proving all 5 Rung-2 leaf Proof Sheets,  : || [C.5] ENGINE    ||
// ||   :   `0x0004` hub baton, cumulative `0x0007` foundation rollup, and fail-fast withholding with zero leakage.     : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : All 4 unit sections & 5 leaf Proof Sheets pass; `0x0004` commits cleanly.  : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Optional test slot pauses calmly at Tryte5 245 without error.              : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Oracle or Proof Sheet mismatch (`0501`/`0502`) triggers DAR triage.        : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken caliper or self-audit (`E-TEST-0503`) locks suite closed.           : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Mark 7:18 (open:WEB) [C100.189[+0---]]                                                   : || [C.5] 3RD_KEY   ||
// ||   :   "He said to them, \"Are you thus without understanding also? Don't you perceive that whatever goes into     : || [C.5] 3RD_TXT   ||
// ||   :    the man from outside can't defile him,"                                                                    : || [C.5] 3RD_TXT+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
