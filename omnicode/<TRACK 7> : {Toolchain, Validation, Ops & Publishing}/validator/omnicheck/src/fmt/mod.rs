// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Wing 7A Formatter Hub (`0x003F -> 0x0080`) | [Z:+1] MT   || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Seams | M.7 Seal | M.8 Tri-Aud | M.9 Contract           || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX, 3-TIER LEGEND & SUBCLASS MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]----+ || [MIN/REQ] M.0   ||
// || | - [tiers]  [MIN/REQ]=Core bedrock | [STD]=Recommended standard | [OPT/EXT]=Optional domain drawer.              | || [M.0] TIER_KEY  ||
// || | - [ladder] 4-Level Schema: Block (Z=+1) -> Section (M.x) -> Subsection (M.x.y) -> Group (- - [ Group M.x.y.a ]).| || [M.0] HIERARCHY ||
// || | - [class]  rust_opening.mod_hub : Wing 7A 6-leaf formatter hub (`24` profiles / `108` templates, `0x0080`).     | || [M.0] MOD_HUB   ||
// || | - [M.1..6] Identity/Seams: @project..@wx_safe [MIN/REQ] + @format/@envelope/@tags [OPT/EXT].                    | || [M.0] ITEM_1    ||
// || | - [M.7..9] Seal/Tri-Aud  : Track 3 KJV+WEB V2 seal, Everyday+Intermediate+Senior/CPI-SI brief & contract.       | || [M.0] ITEM_2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [MIN/REQ] M1..3 ||
// || | ---[ M.1.1: Project & File Lineage ([MIN/REQ]) ]--------------------------------------------------------------- | || [M.1.1] LINEAGE ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          validator/omnicheck/src/fmt/mod.rs                                                               | || [M.1] FILE      ||
// || | ---[ M.2.1: Identity, Strata & Formatter Hub Ontology ([STD]) ]------------------------------------------------ | || [M.2.1] IDENT   ||
// || | - - [ Group M.2.1.a: Canonical Identifiers & Layer Strata ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.2.1.a   ||
// || | @id            omnicode.track7.validator.omnicheck.fmt                                                          | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7: Automated Toolchain - Wing 7A Six-Leaf Option A Formatter Hub (`0x003F -> 0x0080`)      | || [M.2] LAYER     ||
// || | - - [ Group M.2.1.b: Archetype & Executable Hub Ontology ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.2.1.b   ||
// || | @archetype     rust_mod_hub | split_orchestrator | operational | zero_deps | zero_unsafe | tier_1_working       | || [M.2] KIND      ||
// || | @ontology      ACTIVE <mod_hub> [ rust_vault_mod_hub ] | Wing 7A `fmt` (`0x0080`) | Option A 143+1 LF = 144 B   | || [M.2] ONTOLOGY  ||
// || | ---[ M.3.1: Version, Coordinate & Provenance Lifecycle ([STD]) ]----------------------------------------------- | || [M.3.1] LIFE    ||
// || | - - [ Group M.3.1.a: Version & Interface Revision Locks ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.3.1.a   ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV       ||
// || | - - [ Group M.3.1.b: Provenance, Authorship & Repository ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.3.1.b   ||
// || | @created       2026-11-26                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-29                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHOR    ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] REPO      ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.3] END       ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: PLACEMENT | M.5: HARDWARE & SCALE | M.6: SEAMS, INVARIANTS & DRAWER | Z=0 PLACEMENT ]------------------+ || [MIN/REQ] M4..6 ||
// || | ---[ M.4.1: System Placement, Role & Maturity ([STD]) ]-------------------------------------------------------- | || [M.4.1] PLACE   ||
// || | @system        OmniCode Track 7 Structural Validator (`omnicheck::fmt`)                                         | || [M.4] SYSTEM    ||
// || | @role          Orchestrate 6 Formatter Leaves Across 24 Profiles / 108 Templates & Emit Wing-7A Baton `0x0080`  | || [M.4] ROLE      ||
// || | @maturity      Rev 5 5-Block Hardened | Option A 143+1 `+1:STANDARD` Wing-7A Hub (`0x003F -> 0x0080`)           | || [M.4] MATURITY  ||
// || | ---[ M.5.1: Hardware Chassis & Complexity Bounds ([STD]) ]----------------------------------------------------- | || [M.5.1] CHASSIS ||
// || | @chassis       zero-deps | Rust 2024 std-only | 24 profiles / 108 templates | 12B FlightCard | 16B ProofSheet   | || [M.5] CHASSIS   ||
// || | @scale         O(6) leaf convergence + O(24) live-template disk/embedded roundtrip self-audit verification      | || [M.5] SCALE     ||
// || | ---[ M.6.1: Architectural Seams, Invariants & Domain Drawer ([MIN/REQ] + [OPT/EXT]) ]-------------------------- | || [M.6.1] SEAMS   ||
// || | @seams         children: types, zones, profiles, repair, assess, engine (6) | out: src/lib.rs & src/cli/*       | || [M.6] SEAMS     ||
// || | @invariants    5-Block Rev 5; preserves 100% `crate::fmt::*` public API; verifies all 24 profiles & 108 files   | || [M.6] INVAR     ||
// || | @wx_safe       executable_rust_lib (downward-DAG hub; zero-side-effect self-audit & proof sheet synthesis)      | || [M.6] WX_SAFE   ||
// || | - - [ Group M.6.1.a: Optional Domain Metadata Drawer ([OPT/EXT]) ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.6.1.a   ||
// || | @format        rust-2024-option-a-143-col-mod-hub                                                               | || [OPT/EXT] FMT   ||
// || | @envelope      closed-143+1-lf-144b-fmt-hub                                                                     | || [OPT/EXT] ENV   ||
// || | @tags          wing7a, fmt, mod-hub, 24-profiles, 108-templates, shell, omni, tape, baton-0x0080                | || [OPT/EXT] TAGS  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.6] END       ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: SCRIPTURE GROUNDING & ALGO-02 V2 SEAL | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - -+ || [MIN/REQ] M.7   ||
// ||   : @scripture_kjv Joshua 15:12                                                                                   : || [Z:-1] KJV (0)  ||
// ||   :   "And the west border was to the great sea, and the coast thereof. This is the coast of the children of Judah: || [Z:-1] KJV_TXT  ||
// ||   :   round about according to their families."                                                                   : || [Z:-1] KJV_TXT2 ||
// ||   : @scripture_web Nehemiah 3:19                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "Next to him repaired Ezer the son of Jeshua, the ruler of Mizpah, another portion, over against the ascent : || [Z:-1] WEB_TXT  ||
// ||   :   to the armory at the turning [of the wall]."                                                                : || [Z:-1] WEB_TXT2 ||
// ||   : @principle     All six formatter leaves unite across twenty-four families to keep every OmniCode border true  : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:fc0737e8ba26c5aa5847bd5d:6495f69fc86f6b4a30be13c939e10b0fdfe154df53f59640      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [M.7] FLOOR     ||
// ||                                                                                                                     || [M.8] OPEN      ||
// || +---[ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE BRIEF) | Z=0 ORIENTATION ]----------------------------------+ || [MIN/REQ] M.8   ||
// || | PURPOSE & ARCHITECTURAL ROLE:                                                                                   | || [M.8] HEADER    ||
// || |   Downward-DAG hub uniting `types`, `zones`, `profiles`, `repair`, `assess`, and `engine` (`0x003F -> 0x0080`)  | || [M.8] SUMMARY   ||
// || |   across 24 Option A template profiles (`108` embedded templates) while preserving every `crate::fmt::*` export.| || [M.8] SUMMARY+  ||
// || |   For Everyday Builders: Reads every official OmniCode blueprint, fixes small slips, and locks Scripture seals. | || [M.8] HUMAN     ||
// || |   For Intermediate Developers: Splits 3,500+ lines of formatting code cleanly into 6 focused, testable leaves.  | || [M.8] INTERMED  ||
// || |   For Senior Engineers & CPI-SI Agents: Wing-7A `rust_mod_hub` (`0x003F -> 0x0080`, `DIAG_FMT_HUB_0701..0704`)  | || [M.8] ENGINE    ||
// || |     anchoring `fmt_self_audit()`, `fmt_hub_proof_sheet()`, and zero-breakage re-exports for `lib.rs` & `cli/`.  | || [M.8] ENGINE+   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.8] END       ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [MIN/REQ] M.9   ||
// ||   : @metadata_contract archetype=rust_metadata.mod_hub | modules=10 | tags=24 | seal=V2 | no_leak=true            : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=6 | groups=5                            : || [M.9] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [M.9] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Wing 7A Formatter Hub (`0x0080`)  | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Hub Doc | O.2 Six Leaves | O.3 Baton Pins | O.4 PODs | O.5 Model | O.6 Gate     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Wing 7A Formatter Hub Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-----------+ || [O.0] INDEX     ||
// || | - [class]  rust_opening.mod_hub : Downward-DAG 6-leaf formatter hub (`0x003F -> 0x0080`, `24` profiles / `108`).| || [O.0] HOST_CLS  ||
// || | - [O.1]    Hub Doc & Uses   : Closed `/*! ... */` hub doc, `SOVEREIGN_VAULT_COLS`, `DIAG_FMT_HUB_0701..0704`.   | || [O.0] ITEM_1    ||
// || | - [O.2]    Six Child Leaves : Mounts `types`, `zones`, `profiles`, `repair`, `assess`, `engine` + full exports. | || [O.0] ITEM_2    ||
// || | - [O.3]    Baton Pins       : Locks Rev 5, `FMT_LEAF_COUNT == 6`, `FMT_FULL_MASK == 0x003F` & `0x0080`.         | || [O.0] ITEM_3    ||
// || | - [O.4]    POD Telemetry    : `FmtHubStatus`, 12B `FmtHubFlightCard` & 16B `FmtHubProofSheet`.                  | || [O.0] ITEM_4    ||
// || | - [O.5..6] Tri-Aud & Gate   : Everyday + Intermediate + Senior/CPI-SI model & `@intake_posture`.                | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hub Multi-Line Rustdoc & Seam Imports | Z=0 IMPORTS ]--------------------------------------------------+ || [O.1] IMPORTS   ||
// || | DOC: WHAT - Declares inner hub rustdoc and imports `SOVEREIGN_VAULT_COLS` & `DIAG_FMT_HUB_0701..0704`.          | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Anchors Wing 7A hub convergence directly on Track 7 error codes and canonical 143-col geometry.     | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed `/*! ... */` documentation followed by explicit named imports inside `O.1.1`.                | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Hub Rustdoc & Named Imports ([MIN/REQ]) ]--------------------------------------------------- | || [O.1.1] IMPORTS ||
// || | - - [ Group O.1.1.a: Hub Inner Docstring & Crate Seam Imports ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/*!
 * Wing 7A template-driven three-tier Option A (`143`-col) auto-formatter and structural alignment
 * assessor hub (`omnicheck fmt` / `omnitool fmt`, `0x003F -> 0x0080`).
 *
 * # Six-Leaf Downward-DAG Topology (`0x003F`)
 * - [`types`] (`0x0001`): `24`-variant `TemplateFamily` (`108` templates), modes, tiers, telemetry.
 * - [`zones`] (`0x0002`): Option A coordinates (`120`/`122`), tolerance, shebang & landmark scans.
 * - [`profiles`] (`0x0004`): `24` embedded & disk template profiles (`Shell`, `Omni`, `Tape`).
 * - [`repair`] (`0x0008`): Pure single-line Tier-1 horizontal padding & Tier-2/3 safety guards.
 * - [`assess`] (`0x0010`): Hybrid block masks & Bedrock-vs-Extension `60/40` alignment scoring.
 * - [`engine`] (`0x0020`): Line-loop orchestrator, docstring windows & atomic Tier-1 file writer.
 *
 * # Diagnostic & DAR Codes
 * - `[E-FMT-0701 | Tryte5 243/0xF3 Halt          | NULL:HALT  ]`: `DIAG_FMT_HUB_HALT`.
 * - `[E-FMT-0702 | Tryte5 244/0xF4 Rollback      | -1:ROLLBACK]`: `DIAG_FMT_HUB_EMPTY`.
 * - `[W-FMT-0703 | Tryte5 245/0xF5 Await         | 0:AWAIT    ]`: `DIAG_FMT_HUB_PARTIAL`.
 * - `[E-FMT-0704 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: `DIAG_FMT_HUB_REGISTRY`.
 */                                                                                                                  // | || [O.1] DOC_END   ||
use self::profiles::{                                                                                                // | || [O.1] USE_E0    ||
    EMBEDDED_ASM_BLOCKS, EMBEDDED_ASM_GAS_BLOCKS, EMBEDDED_C_BLOCKS,                                                 // | || [O.1] USE_E1    ||
    EMBEDDED_C_SUB_ORCH_BLOCKS, EMBEDDED_CMAKE_BLOCKS, EMBEDDED_CMAKE_MODULE_BLOCKS,                                 // | || [O.1] USE_E2    ||
    EMBEDDED_FRAME_BLOCKS, EMBEDDED_GO_BLOCKS, EMBEDDED_GO_CMD_BLOCKS, EMBEDDED_GO_MOD_BLOCKS,                       // | || [O.1] USE_E3    ||
    EMBEDDED_LD_BLOCKS, EMBEDDED_MAKEFILE_BLOCKS, EMBEDDED_MAKEFILE_FORWARDER_BLOCKS,                                // | || [O.1] USE_E4    ||
    EMBEDDED_OMNI_BLOCKS, EMBEDDED_RUST_BIN_BLOCKS, EMBEDDED_RUST_BLOCKS,                                            // | || [O.1] USE_E5    ||
    EMBEDDED_RUST_MOD_HUB_BLOCKS, EMBEDDED_RUST_TEST_BLOCKS, EMBEDDED_SHELL_BLOCKS,                                  // | || [O.1] USE_E6    ||
    EMBEDDED_SHELL_RUNNER_BLOCKS, EMBEDDED_SLATE_BLOCKS, EMBEDDED_SLATE_CMAKE_BLOCKS,                                // | || [O.1] USE_E7    ||
    EMBEDDED_SYSTEMD_BLOCKS, EMBEDDED_TABLET_BLOCKS, EMBEDDED_TAPE_BLOCKS, EMBEDDED_TOML_BLOCKS,                     // | || [O.1] USE_E8    ||
    EMBEDDED_TOML_CARGO_BLOCKS, EMBEDDED_TOML_CARGO_CONFIG_BLOCKS,                                                   // | || [O.1] USE_E9    ||
};                                                                                                                   // | || [O.1] USE_EE    ||
use crate::core::SOVEREIGN_VAULT_COLS;                                                                               // | || [O.1] USE_CORE  ||
use crate::error::{                                                                                                  // | || [O.1] USE_ERR0  ||
    DIAG_FMT_HUB_EMPTY, DIAG_FMT_HUB_HALT, DIAG_FMT_HUB_PARTIAL, DIAG_FMT_HUB_REGISTRY,                              // | || [O.1] USE_ERR1  ||
    Tryte5Trunk,                                                                                                     // | || [O.1] USE_ERR2  ||
};                                                                                                                   // | || [O.1] USE_ERRE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Six Downward-DAG Leaf Mounts & Zero-Breakage Re-Exports | Z=0 MODULES ]--------------------------------+ || [O.2] MODULES   ||
// || | DOC: WHAT - Mounts `types`, `zones`, `profiles`, `repair`, `assess`, `engine` & preserves full `crate::fmt::*`. | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `src/lib.rs`, `src/cli/args.rs`, `dispatch.rs`, and `seal_cmd.rs` compiling with zero edits.  | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Six documented `pub mod` declarations followed by complete named `pub use` re-exports in `O.2.1`.   | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Six Child Leaves & Complete Public Surface Re-Exports ([MIN/REQ]) ]-------------------------------- | || [O.2.1] EXPORTS ||
// || | - - [ Group O.2.1.a: Six Wing-7A Leaf Modules (`0x01..0x20`) ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
/** Wing 7A shared value types (`24` profiles, `108` templates, Tier 1..3, `0x0001`). */                             // | || [O.2] DOC_M1    ||
pub mod types;                                                                                                       // | || [O.2] MOD_TYP   ||
/** Wing 7A Option A relief-zone geometry, tolerance, shebang & landmark leaf (`0x0002`). */                         // | || [O.2] DOC_M2    ||
pub mod zones;                                                                                                       // | || [O.2] MOD_ZN    ||
/** Wing 7A 24-family / 108-template Option A catalog & disk loader leaf (`0x0004`). */                              // | || [O.2] DOC_M3    ||
pub mod profiles;                                                                                                    // | || [O.2] MOD_PR    ||
/** Wing 7A pure single-line Tier-1 repair & Tier-2/3 safety guard leaf (`0x0008`). */                               // | || [O.2] DOC_M4    ||
pub mod repair;                                                                                                      // | || [O.2] MOD_RP    ||
/** Wing 7A hybrid block-mask & Bedrock-vs-Extension alignment scorer leaf (`0x0010`). */                            // | || [O.2] DOC_M5    ||
pub mod assess;                                                                                                      // | || [O.2] MOD_AS    ||
/** Wing 7A line-loop orchestrator, docstring windows & atomic writer leaf (`0x0020`). */                            // | || [O.2] DOC_M6    ||
pub mod engine;                                                                                                      // | || [O.2] MOD_EN    ||
// || | - - [ Group O.2.1.b: Preserved Public `crate::fmt::*` API Re-Exports ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.b   ||
pub use self::engine::{                                                                                              // | || [O.2] RE_EN0    ||
    FmtDiagnostic, FmtFileResult, FmtLineDiff, FmtMode, FmtTier, format_option_a_content,                            // | || [O.2] RE_EN1    ||
    format_option_a_content_for_path, format_option_a_content_with_options,                                          // | || [O.2] RE_EN2    ||
    format_option_a_content_with_profile, format_option_a_file,                                                      // | || [O.2] RE_EN3    ||
    format_option_a_file_with_templates, is_tier3_locked_line,                                                       // | || [O.2] RE_EN4    ||
};                                                                                                                   // | || [O.2] RE_ENE    ||
pub use self::profiles::{                                                                                            // | || [O.2] RE_PR0    ||
    ACTIVE_FMT_PROFILE_COUNT, ACTIVE_FMT_TEMPLATE_FILES, FmtTemplateProfile, FmtTemplateSet,                         // | || [O.2] RE_PR1    ||
    TemplateAlignment, TemplateFamily, TemplatePosture, TemplateSource,                                              // | || [O.2] RE_PR2    ||
    discover_default_templates_dir,                                                                                  // | || [O.2] RE_PR3    ||
};                                                                                                                   // | || [O.2] RE_PRE    ||
pub use self::zones::{                                                                                               // | || [O.2] RE_ZN0    ||
    DEFAULT_FMT_TOLERANCE, MAX_FMT_TOLERANCE, MIN_FMT_TOLERANCE, parse_tolerance_value,                              // | || [O.2] RE_ZN1    ||
    should_enforce_cap_junction,                                                                                     // | || [O.2] RE_ZN2    ||
};                                                                                                                   // | || [O.2] RE_ZNE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Wing 7A Revision, Leaf Mask & Crate Baton Pins (`0x003F -> 0x0080`) | Z=0 PINS ]-----------------------+ || [O.3] PINS      ||
// || | DOC: WHAT - Locks Rev 5, `FMT_LEAF_COUNT == 6`, `FMT_FULL_MASK == 0x003F` & `FMT_CRATE_BATON_WING7A == 0x0080`. | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Fixes exact Wing 7A crate baton slot (`0x0080`) for `build.rs`, `registry.toml` & 4-Tier tests.     | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Compile-time `pub const` pins verified statically in Block 4 `A.1`.                                 | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Interface Revision, 6-Leaf Mask & Crate Baton Constants ([MIN/REQ]) ]------------------------------ | || [O.3.1] CONSTS  ||
// || | - - [ Group O.3.1.a: Rev 5, 6 Leaves, 0x003F & Wing-7A Crate Baton 0x0080 ] - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
/**
 * Interface revision pin for Wing 7A `omnicheck::fmt` hub (`5`).
 *
 * # Value & Invariants
 * Fixed at `5u32` (Rev 5); verified statically in Block 4 `A.1`.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const FMT_HUB_REV: u32 = 5;                                                                                    // ==| || [O.3] PIN_REV   ||
/**
 * Total count of child leaves inside Wing 7A `src/fmt/` (`6`).
 *
 * # Value & Invariants
 * Covers `types`, `zones`, `profiles`, `repair`, `assess`, and `engine` (`6`).
 */                                                                                                                  // | || [O.3] DOC_CNT   ||
pub const FMT_LEAF_COUNT: usize = 6;                                                                               // ==| || [O.3] PIN_CNT   ||
/**
 * Full 6-leaf internal convergence mask for Wing 7A `src/fmt/` (`0x003F`).
 *
 * # Value & Invariants
 * Equals `0x01 | 0x02 | 0x04 | 0x08 | 0x10 | 0x20 == 0x003F`.
 */                                                                                                                  // | || [O.3] DOC_MSK   ||
pub const FMT_FULL_MASK: u32 = 0x003F;                                                                             // ==| || [O.3] PIN_MSK   ||
/**
 * Crate-level Wing 7A baton emitted by `omnicheck::fmt` (`0x0080`).
 *
 * # Value & Invariants
 * Plugs into bit 7 of `omnicheck`'s `0x07FF` foundation mask (`build.rs` & `registry.toml`).
 */                                                                                                                  // | || [O.3] DOC_BTN   ||
pub const FMT_CRATE_BATON_WING7A: u32 = 0x0080;                                                                    // ==| || [O.3] PIN_BTN   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Hub Status Enum & 12B/16B C-ABI POD Telemetry | Z=0 PODS ]---------------------------------------------+ || [O.4] PODS      ||
// || | DOC: WHAT - Defines `FmtHubStatus`, 12B `FmtHubFlightCard`, and 16B `FmtHubProofSheet`.                         | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Supplies `src/lib.rs` & 4-Tier `tests/**/fmt/` with O(1) stack verification of Wing 7A (`0x0080`).  | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(C)]` zero-padding PODs verified statically in Block 4 `A.1`.                                | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: `FmtHubStatus`, 12B Flight Card & 16B Proof Sheet ([STD]) ]---------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: Quad-State Status & 12B/16B Stack PODs ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
/**
 * Quad-state T4 status enum for Wing 7A `omnicheck::fmt` hub.
 *
 * # Variants
 * - `Proceed (+1)`: All 6 leaves (`0x003F`) and 24 profiles verified (`0x0080`).
 * - `Await (0)`: Partial leaf mask (`0 < active < 0x003F`, `W-FMT-0703`).
 * - `Rollback (-1)`: Zero ready leaves or registry drift (`E-FMT-0702`/`0704`).
 * - `Halt (-2)`: Broken caliper or failed `fmt_self_audit` (`E-FMT-0701`).
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum FmtHubStatus {                                                                                              // | || [O.4] ST_DEF    ||
    /** `+1:PROCEED` -- all 6 formatter leaves & 24 profiles converge (`0x0080`). */                                 // | || [O.4] ST_P      ||
    Proceed = 1,                                                                                                     // | || [O.4] ST_PV     ||
    /** `0:AWAIT` -- partial leaf readiness (`0 < active < 0x003F`). */                                              // | || [O.4] ST_A      ||
    Await = 0,                                                                                                       // | || [O.4] ST_AV     ||
    /** `-1:ROLLBACK` -- zero ready leaves or profile roster mismatch. */                                            // | || [O.4] ST_R      ||
    Rollback = -1,                                                                                                   // | || [O.4] ST_RV     ||
    /** `NULL:HALT` -- static caliper or `fmt_self_audit()` halted. */                                               // | || [O.4] ST_H      ||
    Halt = -2,                                                                                                       // | || [O.4] ST_HV     ||
}                                                                                                                  // ==| || [O.4] ST_END    ||
/**
 * Fixed 12-byte C-ABI stack flight card summarizing Wing 7A `fmt` hub convergence.
 *
 * # Layout & Invariants
 * `#[repr(C)]` POD (`12` bytes, alignment `4`); verified statically in Block 4 `A.1`.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct FmtHubFlightCard {                                                                                        // | || [O.4] FC_DEF    ||
    /** Observed 6-leaf readiness bitmask (`0x003F` when complete). */                                               // | || [O.4] FC_1      ||
    pub active_mask: u32,                                                                                            // | || [POD] FC_ACT    ||
    /** Expected 6-leaf bitmask (`FMT_FULL_MASK == 0x003F`). */                                                      // | || [O.4] FC_2      ||
    pub expected_mask: u32,                                                                                          // | || [POD] FC_EXP    ||
    /** Macro CPI- self-audit posture (`+1` or `-2`). */                                                             // | || [O.4] FC_3      ||
    pub macro_cpi: i8,                                                                                               // | || [POD] FC_MAC    ||
    /** Micro -SI T4 verdict (`+1`, `0`, `-1`, `-2`). */                                                             // | || [O.4] FC_4      ||
    pub micro_si: i8,                                                                                                // | || [POD] FC_MIC    ||
    /** Total mounted formatter leaves (`FMT_LEAF_COUNT as u8 == 6`). */                                             // | || [O.4] FC_5      ||
    pub leaf_count: u8,                                                                                              // | || [POD] FC_CNT    ||
    /** Explicit zero tail locking 12-byte C-ABI layout (`0`). */                                                    // | || [O.4] FC_6      ||
    pub reserved: u8,                                                                                                // | || [POD] FC_PAD    ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte C-ABI stack Proof Sheet certifying Wing 7A `omnicheck::fmt` (`0x0080`).
 *
 * # Layout & Invariants
 * `#[repr(C)]` POD (`16` bytes, alignment `4`); `earned_baton == 0x0080` strictly when valid.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct FmtHubProofSheet {                                                                                        // | || [O.4] PS_DEF    ||
    /** Earned Wing 7A baton (`FMT_CRATE_BATON_WING7A == 0x0080`), or `0` on failure. */                             // | || [O.4] PS_1      ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /** Four-bit pass mask across `A.1..A.4` (`0x000F` when all 4 hold). */                                          // | || [O.4] PS_2      ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /** Zero when clean, else `DIAG_FMT_HUB_*` subcode (`701..=704`). */                                             // | || [O.4] PS_3      ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /** Section 1 static calipers verdict (`+1` or `-2`). */                                                         // | || [O.4] PS_4      ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /** Section 2 cascading self-audit verdict (`+1` or `-2`). */                                                    // | || [O.4] PS_5      ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /** Section 3 live 6-leaf convergence verdict (`+1`, `0`, `-1`, `-2`). */                                        // | || [O.4] PS_6      ||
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
// ||   : For Everyday Builders: Gives one doorway for auto-formatting all 24 OmniCode languages without breaking seals.: || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Re-exports every leaf cleanly so CLI and lib callers see one stable `fmt` API.   : || [O.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7A `rust_opening.mod_hub` (`0x003F -> 0x0080`, `24` profiles /     : || [O.5] ENGINE    ||
// ||   :   `108` templates) plugging directly into `build.rs` (`0x07FF`), `registry.toml`, and 4-Tier `tests/**/fmt/`. : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.mod_hub | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true   : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=5                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Wing 7A Six-Leaf Formatter Orchestration | [Z:+1] BODY     || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] Block Joiners | [B.2] 24-Profile Table | [B.3] 6-Leaf Mask | [B.4] Contract  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]---------+ || [B.0] ORG CHART ||
// || | - [class] rust_body.mod_hub : Template block concatenation, 24-profile matrix & 6-leaf mask rollup (`0x003F`).  | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Block Join   : `concat_template_blocks` & `concat_template_blocks_for_family` (`.tablet`).   | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> 24-Table     : `fmt_embedded_profile_table` pairing all 24 profiles with embedded blocks.    | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Mask & Gate  : `fmt_hub_eval_status` & `fmt_hub_active_mask` (`0x003F -> 0x0080`).           | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Aud WHY  : Strict zero-`#[test]` Body boundary + `@body_contract`.                       | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Five-Block Template Concatenation Helpers | Z=0 JOINERS ]-------------------------------------+ || [B.1] JOINERS   ||
// || | DOC: WHAT - Joins 5-block template slices into complete files (honoring `.tablet` monolithic stone T-joints).   | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Drives 24-profile live roundtrip self-audits and unit tests cleanly without blank-line drift.       | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - `concat_template_blocks` and `concat_template_blocks_for_family` inside `B.1.1`.                    | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Standard & Monolithic-Tablet Block Joiners ([MIN/REQ]) ]------------------------------------------- | || [B.1.1] JOIN    ||
// || | - - [ Group B.1.1.a: `concat_template_blocks` & `concat_template_blocks_for_family` ] - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
/**
 * Joins an array of `5` template block slices with a single blank divider row between blocks.
 *
 * # Arguments
 * - `blocks`: Five-element array of Option A block texts (`Block 1..5`).
 *
 * # Returns
 * Concatenated UTF-8 file buffer terminated with `\n`.
 */                                                                                                                  // | || [B.1] DOC_CB    ||
#[must_use]                                                                                                          // | || [B.1] MU_CB     ||
pub fn concat_template_blocks(blocks: [&str; 5]) -> String {                                                         // | || [B.1] FN_CB     ||
    let mut out = String::new();                                                                                     // | || [B.1] CB_OUT    ||
    for (idx, b) in blocks.iter().enumerate() {                                                                      // | || [B.1] CB_LP     ||
        if idx > 0 && !out.ends_with("\n\n") { out.push('\n'); }                                                     // | || [B.1] CB_SEP    ||
        out.push_str(b.trim_end_matches('\n'));                                                                      // | || [B.1] CB_APP    ||
        out.push('\n');                                                                                              // | || [B.1] CB_LF     ||
    }                                                                                                                // | || [B.1] CB_LPE    ||
    out                                                                                                            // ==| || [B.1] CB_RET    ||
}                                                                                                                    // | || [B.1] FN_CBE    ||
/**
 * Joins `5` template blocks honoring `.tablet` monolithic stone continuity (zero blank lines +
 * deduplicating the shared inter-block T-joint cap).
 *
 * # Arguments
 * - `family`: Active [`TemplateFamily`] (`TemplateFamily::Tablet` uses monolithic stone joining).
 * - `blocks`: Five-element array of Option A block texts (`Block 1..5`).
 *
 * # Returns
 * Concatenated UTF-8 file buffer matching family layout rules.
 */                                                                                                                  // | || [B.1] DOC_CBF   ||
#[must_use]                                                                                                          // | || [B.1] MU_CBF    ||
pub fn concat_template_blocks_for_family(family: TemplateFamily, blocks: [&str; 5]) -> String {                      // | || [B.1] FN_CBF    ||
    if family != TemplateFamily::Tablet { return concat_template_blocks(blocks); }                                   // | || [B.1] CBF_NT    ||
    let mut out = String::new();                                                                                     // | || [B.1] CBF_O     ||
    let mut prev_last: Option<&str> = None;                                                                          // | || [B.1] CBF_PL    ||
    for b in blocks {                                                                                                // | || [B.1] CBF_LP    ||
        let trimmed = b.trim_end_matches('\n');                                                                      // | || [B.1] CBF_TR    ||
        let mut lines = trimmed.lines();                                                                             // | || [B.1] CBF_LN    ||
        if let Some(first) = lines.next() {                                                                          // | || [B.1] CBF_F0    ||
            if prev_last != Some(first) { out.push_str(first); out.push('\n'); }                                     // | || [B.1] CBF_F1    ||
            let mut last = first;                                                                                    // | || [B.1] CBF_F2    ||
            for ln in lines { out.push_str(ln); out.push('\n'); last = ln; }                                         // | || [B.1] CBF_F3    ||
            prev_last = Some(last);                                                                                  // | || [B.1] CBF_F4    ||
        }                                                                                                            // | || [B.1] CBF_FE    ||
    }                                                                                                                // | || [B.1] CBF_LPE   ||
    out                                                                                                            // ==| || [B.1] CBF_RET   ||
}                                                                                                                    // | || [B.1] FN_CBFE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Complete 24-Profile Embedded Table Pairing | Z=0 MATRIX ]-----------------------------------+ || [B.2] MATRIX    ||
// || | DOC: WHAT - Pairs every loaded `FmtTemplateSet` profile with its embedded `[&str; 5]` array (`24` entries).     | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `fmt_self_audit()` and Block 4 tests dry across all 24 families (`Shell`, `Omni`, `Tape`).    | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Pure table helper returning `[(&FmtTemplateProfile, [&'static str; 5]); 24]` inside `B.2.1`.        | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Twenty-Four Profile-to-Block Pairing Table ([MIN/REQ]) ]------------------------------------------- | || [B.2.1] TABLE   ||
// || | - - [ Group B.2.1.a: `fmt_embedded_profile_table` (`24` Families) ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
/**
 * Pairs all `24` profiles in `set` with their corresponding compile-time embedded 5-block arrays.
 *
 * # Arguments
 * - `set`: Loaded [`FmtTemplateSet`] (embedded or disk).
 *
 * # Returns
 * Fixed 24-entry table `[(&FmtTemplateProfile, [&'static str; 5]); ACTIVE_FMT_PROFILE_COUNT]`.
 */                                                                                                                  // | || [B.2] DOC_TBL   ||
#[must_use]                                                                                                          // | || [B.2] MU_TBL    ||
pub(crate) fn fmt_embedded_profile_table(                                                                            // | || [B.2] FN_TBL0   ||
    set: &FmtTemplateSet,                                                                                            // | || [B.2] FN_TBL1   ||
) -> [(&FmtTemplateProfile, [&'static str; 5]); ACTIVE_FMT_PROFILE_COUNT] {                                          // | || [B.2] FN_TBL    ||
    [                                                                                                                // | || [B.2] TB_0      ||
        (&set.rust, EMBEDDED_RUST_BLOCKS),                                                                           // | || [B.2] TB_01     ||
        (&set.rust_mod_hub, EMBEDDED_RUST_MOD_HUB_BLOCKS),                                                           // | || [B.2] TB_02     ||
        (&set.rust_test, EMBEDDED_RUST_TEST_BLOCKS),                                                                 // | || [B.2] TB_03     ||
        (&set.rust_bin, EMBEDDED_RUST_BIN_BLOCKS),                                                                   // | || [B.2] TB_04     ||
        (&set.c, EMBEDDED_C_BLOCKS),                                                                                 // | || [B.2] TB_05     ||
        (&set.c_sub_orchestrator, EMBEDDED_C_SUB_ORCH_BLOCKS),                                                       // | || [B.2] TB_06     ||
        (&set.toml, EMBEDDED_TOML_BLOCKS),                                                                           // | || [B.2] TB_07     ||
        (&set.toml_cargo, EMBEDDED_TOML_CARGO_BLOCKS),                                                               // | || [B.2] TB_08     ||
        (&set.toml_cargo_config, EMBEDDED_TOML_CARGO_CONFIG_BLOCKS),                                                 // | || [B.2] TB_09     ||
        (&set.cmake, EMBEDDED_CMAKE_BLOCKS),                                                                         // | || [B.2] TB_10     ||
        (&set.cmake_module, EMBEDDED_CMAKE_MODULE_BLOCKS),                                                           // | || [B.2] TB_11     ||
        (&set.go, EMBEDDED_GO_BLOCKS),                                                                               // | || [B.2] TB_12     ||
        (&set.go_mod, EMBEDDED_GO_MOD_BLOCKS),                                                                       // | || [B.2] TB_13     ||
        (&set.go_cmd, EMBEDDED_GO_CMD_BLOCKS),                                                                       // | || [B.2] TB_14     ||
        (&set.frame, EMBEDDED_FRAME_BLOCKS),                                                                         // | || [B.2] TB_15     ||
        (&set.slate, EMBEDDED_SLATE_BLOCKS),                                                                         // | || [B.2] TB_16     ||
        (&set.slate_cmake, EMBEDDED_SLATE_CMAKE_BLOCKS),                                                             // | || [B.2] TB_17     ||
        (&set.tablet, EMBEDDED_TABLET_BLOCKS),                                                                       // | || [B.2] TB_18     ||
        (&set.makefile, EMBEDDED_MAKEFILE_BLOCKS),                                                                   // | || [B.2] TB_19     ||
        (&set.makefile_forwarder, EMBEDDED_MAKEFILE_FORWARDER_BLOCKS),                                               // | || [B.2] TB_20     ||
        (&set.shell, EMBEDDED_SHELL_BLOCKS),                                                                         // | || [B.2] TB_21     ||
        (&set.shell_runner, EMBEDDED_SHELL_RUNNER_BLOCKS),                                                           // | || [B.2] TB_22     ||
        (&set.omni, EMBEDDED_OMNI_BLOCKS),                                                                           // | || [B.2] TB_23     ||
        (&set.tape, EMBEDDED_TAPE_BLOCKS),                                                                           // | || [B.2] TB_24     ||
        (&set.asm, EMBEDDED_ASM_BLOCKS),                                                                             // | || [B.2] TB_25     ||
        (&set.asm_gas, EMBEDDED_ASM_GAS_BLOCKS),                                                                     // | || [B.2] TB_26     ||
        (&set.ld, EMBEDDED_LD_BLOCKS),                                                                               // | || [B.2] TB_27     ||
        (&set.systemd, EMBEDDED_SYSTEMD_BLOCKS),                                                                     // | || [B.2] TB_28     ||
    ]                                                                                                              // ==| || [B.2] TB_RET    ||
}                                                                                                                    // | || [B.2] FN_TBLE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Six-Leaf Wing-7A Status Selector & Readiness Mask (`0x003F`) | Z=0 ROLLUP ]-------------------+ || [B.3] ROLLUP    ||
// || | DOC: WHAT - Evaluates `(active_mask, expected_mask)` & probes all 6 `src/fmt/` leaf readiness gates (`0x003F`). | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Pinpoints exactly which formatter leaf regressed before releasing Wing 7A baton `0x0080`.           | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` status gate + 6-leaf readiness OR rollup inside `B.3.1`.                            | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: `fmt_hub_eval_status` & `fmt_hub_active_mask` ([MIN/REQ]) ]---------------------------------------- | || [B.3.1] MASK_FN ||
// || | - - [ Group B.3.1.a: Quad-State Hub Gate & 6-Leaf Bitmask Rollup (`0x01..0x20`) ] - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
/**
 * Classifies `(active_mask, expected_mask)` into a [`FmtHubStatus`].
 *
 * # Arguments
 * - `active_mask`: Observed 6-leaf readiness bitmask from [`fmt_hub_active_mask`].
 * - `expected_mask`: Required bitmask (normally `FMT_FULL_MASK == 0x003F`).
 *
 * # Returns
 * `Halt` if `expected == 0`, `Proceed` if full, `Rollback` if `0`, else `Await`.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub const fn fmt_hub_eval_status(active_mask: u32, expected_mask: u32) -> FmtHubStatus {                             // | || [B.3] FN_EV     ||
    if expected_mask == 0 {                                                                                          // | || [B.3] EV_H0     ||
        return FmtHubStatus::Halt;                                                                                   // | || [B.3] EV_H1     ||
    }                                                                                                                // | || [B.3] EV_HE     ||
    if (active_mask & expected_mask) == expected_mask {                                                              // | || [B.3] EV_P0     ||
        FmtHubStatus::Proceed                                                                                      // ==| || [B.3] EV_P1     ||
    } else if active_mask == 0 {                                                                                     // | || [B.3] EV_R0     ||
        FmtHubStatus::Rollback                                                                                       // | || [B.3] EV_R1     ||
    } else {                                                                                                         // | || [B.3] EV_A0     ||
        FmtHubStatus::Await                                                                                          // | || [B.3] EV_A1     ||
    }                                                                                                                // | || [B.3] EV_END    ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
/**
 * Computes the live 6-leaf readiness bitmask (`0x003F`) across all `src/fmt/` children.
 *
 * # Returns
 * Bitwise OR across `types (0x01)`, `zones (0x02)`, `profiles (0x04)`, `repair (0x08)`,
 * `assess (0x10)`, and `engine (0x20)`.
 */                                                                                                                  // | || [B.3] DOC_AM    ||
#[must_use]                                                                                                          // | || [B.3] MU_AM     ||
pub fn fmt_hub_active_mask() -> u32 {                                                                                // | || [B.3] FN_AM     ||
    let mut m: u32 = 0;                                                                                              // | || [B.3] AM_0      ||
    if types::is_fmt_types_ready() { m |= types::FMT_TYPES_BIT; }                                                    // | || [B.3] AM_1      ||
    if zones::is_fmt_zones_ready() { m |= zones::FMT_ZONES_BIT; }                                                    // | || [B.3] AM_2      ||
    if profiles::is_fmt_profiles_ready() { m |= profiles::FMT_PROFILES_BIT; }                                        // | || [B.3] AM_3      ||
    if repair::is_fmt_repair_ready() { m |= repair::FMT_REPAIR_BIT; }                                                // | || [B.3] AM_4      ||
    if assess::is_fmt_assess_ready() { m |= assess::FMT_ASSESS_BIT; }                                                // | || [B.3] AM_5      ||
    if engine::is_fmt_engine_ready() { m |= engine::FMT_ENGINE_BIT; }                                                // | || [B.3] AM_6      ||
    m                                                                                                              // ==| || [B.3] AM_RET    ||
}                                                                                                                    // | || [B.3] FN_AME    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Joins all 5 blocks cleanly for every language (including monolithic `.tablet` stones). : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Pairs all 24 profiles with embedded blueprints and tracks 6-leaf readiness bits. : || [B.4] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7A `rust_body.mod_hub` (`0x003F -> 0x0080`) cleanly separating     : || [B.4] ENGINE    ||
// ||   :   hub orchestration from Block 4 verification (`#[test]` strictly excluded from Block 3).                     : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.mod_hub | archetype=split_orchestrator | subsystems=3 | zero_deps=true         : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri | schema_tier=standard                         : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ subsections=3 | groups=3                                                                      : || [B.4] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT BLOCK | [V-SPACE] +1 VERITAS | BODY --> AUDIT | Wing 7A Formatter Hub Calipers & Proof| [Z:+1] AUDIT || [Z:+1] AUDIT    ||
// || Level 2 Proofs: [A.0] Index | [A.1] VERIFY | [A.2] VALIDATE | [A.3] ASSERT | [A.4] EMERGE | [A.5] PROOF | [A.6] WHY || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: AUDIT INDEX (class=rust_audit.mod_hub | 4x4 Fractal DAR | BODY --> AUDIT) | Z=0 INDEX ]----------------+ || [REQ] A.0 INDEX ||
// || | - [A.1] [VERIFY]   [MIN/REQ] Static Calipers  : 12B/16B PODs, Rev 5, `0x003F -> 0x0080`, `24`/`108` & 6 seals.  | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] [MIN/REQ] Self-Audit Probe : `fmt_self_audit()` cascading 6 leaves & 24-profile roundtrips.  | || [A.0] ITEM_2    ||
// || | - [A.3] [ASSERT]   [STD]     Triad & DAR Map  : Quad-state Signal Triad (`E/W-FMT-0701..0704` -> Tryte5).       | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   [STD]     Inline 4-Sec Mod : `#[cfg(test)]` 4-section ontological tests (`Sec 1..Sec 4`).    | || [A.0] ITEM_4    ||
// || | - [A.5] [PROOF]    [STD]     16B Proof Sheet  : `fmt_hub_proof_sheet` rolling all 6 leaves 1x (`0x0080`).       | || [A.0] ITEM_5    ||
// || | - [A.6] [WHY]      [MIN/REQ] Audit Contract   : Tri-Audience WHY + `@audit_contract`.                           | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Compile-Time Hub ABI, 6-Leaf Seal & Wing-7A Mask Calipers | Z=0 STATIC ]----------------------+ || [A.1] STATIC    ||
// || | DOC: WHAT - Pins 12B/16B PODs, Rev 5, `0x003F`, `0x0080`, `24`/`108`, 6 child seals & `DIAG_FMT_HUB_0701..04`.  | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees `omnicheck::fmt` cannot compile if any leaf seal, count, or baton mask drifts.           | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Individual `const _: () = assert!(...)` calipers paired with `pub const fn fmt_hub_static_proof`.   | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Hub POD, Mask, 6-Leaf Seal & DAR Subcode Calipers ([MIN/REQ]) ]----------------------------- | || [A.1.1] CALIPER ||
// || | - - [ Group A.1.1.a: `size_of`/`align_of`, `0x003F -> 0x0080`, `24`/`108` & 6 Leaf Seals ] - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(core::mem::size_of::<FmtHubStatus>() == 1);                                                    // | || [A.1] SZ_ST     ||
const _: () = assert!(core::mem::size_of::<FmtHubFlightCard>() == 12);                                               // | || [A.1] SZ_FC     ||
const _: () = assert!(core::mem::align_of::<FmtHubFlightCard>() == 4);                                               // | || [A.1] AL_FC     ||
const _: () = assert!(core::mem::size_of::<FmtHubProofSheet>() == 16);                                               // | || [A.1] SZ_PS     ||
const _: () = assert!(core::mem::align_of::<FmtHubProofSheet>() == 4);                                               // | || [A.1] AL_PS     ||
const _: () = assert!(FMT_HUB_REV == 5 && FMT_LEAF_COUNT == 6);                                                      // | || [A.1] PIN_REV   ||
const _: () = assert!(FMT_FULL_MASK == 0x003F && FMT_CRATE_BATON_WING7A == 0x0080);                                  // | || [A.1] PIN_MSK   ||
const _: () = assert!(ACTIVE_FMT_PROFILE_COUNT == 28 && ACTIVE_FMT_TEMPLATE_FILES == 128);                           // | || [A.1] PIN_CNT   ||
const _: () = assert!(                                                                                               // | || [A.1] PIN_LF0   ||
    types::FMT_TYPES_SEALED == 1 && zones::FMT_ZONES_SEALED == 1                                                     // | || [A.1] PIN_LF1   ||
        && profiles::FMT_PROFILES_SEALED == 1 && repair::FMT_REPAIR_SEALED == 1                                      // | || [A.1] PIN_LF2   ||
        && assess::FMT_ASSESS_SEALED == 1 && engine::FMT_ENGINE_SEALED == 1                                          // | || [A.1] PIN_LF3   ||
);                                                                                                                   // | || [A.1] PIN_LFE   ||
const _: () = assert!(                                                                                               // | || [A.1] PIN_D0    ||
    DIAG_FMT_HUB_HALT.subcode == 701 && DIAG_FMT_HUB_EMPTY.subcode == 702                                            // | || [A.1] PIN_D1    ||
        && DIAG_FMT_HUB_PARTIAL.subcode == 703 && DIAG_FMT_HUB_REGISTRY.subcode == 704                               // | || [A.1] PIN_D2    ||
);                                                                                                                   // | || [A.1] PIN_DE    ||
/**
 * Compile-time `const` proof certifying `omnicheck::fmt` hub ABI, `0x003F -> 0x0080` & 6 seals.
 *
 * # Arguments
 * None (evaluates compile-time POD, mask, profile count, and 6 child leaf seal constants).
 *
 * # Returns
 * `true` when every Wing 7A hub static caliper holds, else `false`.
 *
 * # Panics & Invariants
 * Pure `const fn` with zero side effects; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-FMT-0701 | Tryte5 243/0xF3 Halt]`: Failure withholds Wing 7A baton `0x0080`.
 */                                                                                                                  // | || [A.1] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.1] MU_SP     ||
pub const fn fmt_hub_static_proof() -> bool {                                                                        // | || [A.1] FN_SP     ||
    core::mem::size_of::<FmtHubFlightCard>() == 12                                                                   // | || [A.1] SP_FC     ||
        && core::mem::size_of::<FmtHubProofSheet>() == 16                                                            // | || [A.1] SP_PS     ||
        && FMT_HUB_REV == 5 && FMT_LEAF_COUNT == 6                                                                   // | || [A.1] SP_REV    ||
        && FMT_FULL_MASK == 0x003F && FMT_CRATE_BATON_WING7A == 0x0080                                               // | || [A.1] SP_MSK    ||
        && ACTIVE_FMT_PROFILE_COUNT == 28 && ACTIVE_FMT_TEMPLATE_FILES == 128                                        // | || [A.1] SP_CNT    ||
        && types::FMT_TYPES_SEALED == 1 && zones::FMT_ZONES_SEALED == 1                                              // | || [A.1] SP_L12    ||
        && profiles::FMT_PROFILES_SEALED == 1 && repair::FMT_REPAIR_SEALED == 1                                      // | || [A.1] SP_L34    ||
        && assess::FMT_ASSESS_SEALED == 1 && engine::FMT_ENGINE_SEALED == 1                                        // ==| || [A.1] SP_L56    ||
}                                                                                                                    // | || [A.1] FN_SPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Cascading Six-Leaf & 24-Profile Roundtrip Self-Audit | Z=0 VALIDATE ]-----------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Cascades all 6 leaf self-audits and proves 24/24 OnTemplate roundtrips & disk/embedded parity.      | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Preserves public `fmt_self_audit()` called directly by `src/lib.rs:279` across all 24 families.     | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Runs 6 leaf audits, 24 embedded roundtrips, and optional live disk shape check inside `A.2.1`.      | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: `sample_path_for_family` & `fmt_self_audit` Cascading Probe ([MIN/REQ]) ]-------------------------- | || [A.2.1] SELF    ||
// || | - - [ Group A.2.1.a: 24-Family Roundtrip & Disk-vs-Embedded Parity Audit ] - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * Returns a representative sample path for `family` so cap-junction rules match live files.
 *
 * # Arguments
 * - `family`: Target [`TemplateFamily`].
 *
 * # Returns
 * Static sample [`std::path::Path`] carrying the family's canonical extension.
 */                                                                                                                  // | || [A.2] DOC_SPTH  ||
fn sample_path_for_family(family: TemplateFamily) -> &'static std::path::Path {                                      // | || [A.2] FN_SPTH   ||
    let p = match family {                                                                                           // | || [A.2] SPTH_M    ||
        TemplateFamily::Frame => "sample.frame",                                                                     // | || [A.2] SPTH_1    ||
        TemplateFamily::Slate | TemplateFamily::SlateCmake => "sample.slate",                                        // | || [A.2] SPTH_2    ||
        TemplateFamily::Tablet => "sample.tablet",                                                                   // | || [A.2] SPTH_3    ||
        TemplateFamily::Omni => "sample.omni",                                                                       // | || [A.2] SPTH_4    ||
        TemplateFamily::Tape => "sample.tape",                                                                       // | || [A.2] SPTH_5    ||
        TemplateFamily::Shell => "sample.sh",                                                                        // | || [A.2] SPTH_6    ||
        TemplateFamily::ShellRunner => "run.sh",                                                                     // | || [A.2] SPTH_7    ||
        TemplateFamily::Asm => "sample.asm",                                                                         // | || [A.2] SPTH_8A   ||
        TemplateFamily::AsmGas => "sample.S",                                                                        // | || [A.2] SPTH_8B   ||
        TemplateFamily::Ld => "sample.ld",                                                                           // | || [A.2] SPTH_8C   ||
        TemplateFamily::Systemd => "sample.service",                                                                 // | || [A.2] SPTH_8D   ||
        _ => "sample.rs",                                                                                            // | || [A.2] SPTH_8    ||
    };                                                                                                               // | || [A.2] SPTH_ME   ||
    std::path::Path::new(p)                                                                                        // ==| || [A.2] SPTH_RET  ||
}                                                                                                                    // | || [A.2] FN_SPTHE  ||
/**
 * Cascades self-audits across all 6 `src/fmt/` leaves and verifies all `24` Option A profiles.
 *
 * Confirms every embedded 5-block template set (`Shell`, `ShellRunner`, `Omni`, `Tape`, `Tablet`,
 * and all 20 prior families) roundtrips at `0` drift with `TemplatePosture::OnTemplate`, and
 * verifies 100% disk-vs-embedded `same_target_shape` whenever `validator/templates/` is on disk.
 * Memoized in-process keyed on `profiles::default_templates_disk_stamp()` so repeated runner
 * cascades avoid redundant 24-profile roundtrips while invalidating immediately on disk changes.
 *
 * # Arguments
 * None (cascades all 6 leaves and verifies all 24 embedded/disk template profiles).
 *
 * # Returns
 * `Ok(())` when all 6 leaves, 24 embedded roundtrips, and disk shape parity hold cleanly.
 *
 * # Errors
 * Returns `Err("E-FMT-0701")` on caliper/roundtrip failure, `Err("E-FMT-0704")` on disk-vs-embedded
 * profile drift, or the first failing child leaf's coded DAR error tag.
 *
 * # Panics & Invariants
 * Read-only verification; never mutates files on disk and never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-FMT-0701]`, `[E-FMT-0704]`, or propagated `[E-FMT-01xx..06xx]`.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn fmt_self_audit() -> Result<(), &'static str> {                                                                // | || [A.2] FN_SA     ||
    type AuditCacheEntry = (Option<u64>, Result<(), &'static str>);                                                  // | || [A.2] SA_CT     ||
    static FMT_AUDIT_CACHE: std::sync::Mutex<Option<AuditCacheEntry>> = std::sync::Mutex::new(None);                 // | || [A.2] SA_CS     ||
    let stamp = profiles::default_templates_disk_stamp();                                                            // | || [A.2] SA_SM     ||
    if let Ok(guard) = FMT_AUDIT_CACHE.lock()                                                                        // | || [A.2] SA_C0     ||
        && let Some((c_stamp, c_res)) = *guard                                                                       // | || [A.2] SA_C1     ||
        && c_stamp == stamp                                                                                          // | || [A.2] SA_C2     ||
    {                                                                                                                // | || [A.2] SA_C3     ||
        return c_res;                                                                                                // | || [A.2] SA_CH     ||
    }                                                                                                                // | || [A.2] SA_CE     ||
    let res = fmt_self_audit_uncached();                                                                             // | || [A.2] SA_UN     ||
    if let Ok(mut guard) = FMT_AUDIT_CACHE.lock() {                                                                  // | || [A.2] SA_W0     ||
        *guard = Some((stamp, res));                                                                                 // | || [A.2] SA_W1     ||
    }                                                                                                                // | || [A.2] SA_WE     ||
    res                                                                                                            // ==| || [A.2] SA_CR     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
/**
 * Runs the full uncached 6-leaf & 24-profile roundtrip/disk-parity Wing 7A self-audit.
 *
 * # Returns
 * `Ok(())` when every leaf, embedded roundtrip, and disk parity check passes cleanly.
 *
 * # Errors
 * Returns `Err("E-FMT-0701")`, `Err("E-FMT-0704")`, or a failing leaf's coded DAR error tag.
 */                                                                                                                  // | || [A.2] DOC_SAU   ||
fn fmt_self_audit_uncached() -> Result<(), &'static str> {                                                           // | || [A.2] FN_SAU    ||
    if !fmt_hub_static_proof() { return Err("E-FMT-0701"); }                                                         // | || [A.2] SA_SP     ||
    types::fmt_types_self_audit()?;                                                                                  // | || [A.2] SA_L1     ||
    zones::zones_self_audit()?;                                                                                      // | || [A.2] SA_L2     ||
    profiles::profiles_self_audit()?;                                                                                // | || [A.2] SA_L3     ||
    repair::repair_self_audit()?;                                                                                    // | || [A.2] SA_L4     ||
    assess::assess_self_audit()?;                                                                                    // | || [A.2] SA_L5     ||
    engine::engine_self_audit()?;                                                                                    // | || [A.2] SA_L6     ||
    let Ok(embedded) = FmtTemplateSet::load_embedded() else { return Err("E-FMT-0704"); };                           // | || [A.2] SA_EMB    ||
    for (prof, blocks) in fmt_embedded_profile_table(&embedded) {                                                    // | || [A.2] SA_LP     ||
        if prof.target_cols != SOVEREIGN_VAULT_COLS || prof.block_markers.len() != 5 {                               // | || [A.2] SA_DIM    ||
            return Err("E-FMT-0704");                                                                                // | || [A.2] SA_DIME   ||
        }                                                                                                            // | || [A.2] SA_DIMC   ||
        let joined = concat_template_blocks_for_family(prof.family, blocks);                                         // | || [A.2] SA_JN     ||
        let path = sample_path_for_family(prof.family);                                                              // | || [A.2] SA_PTH    ||
        let res = format_option_a_content_for_path(path, &joined, DEFAULT_FMT_TOLERANCE, prof);                      // | || [A.2] SA_RES    ||
        let on_tpl = res.alignment.posture == TemplatePosture::OnTemplate;                                           // | || [A.2] SA_CHK0   ||
        if res.changed || !res.diagnostics.is_empty() || !on_tpl {                                                   // | || [A.2] SA_CHK    ||
            return Err("E-FMT-0701");                                                                                // | || [A.2] SA_ERR    ||
        }                                                                                                            // | || [A.2] SA_CHKE   ||
    }                                                                                                                // | || [A.2] SA_LPE    ||
    if let Some(dir) = discover_default_templates_dir() {                                                            // | || [A.2] SA_D0     ||
        let Ok(disk) = FmtTemplateSet::load_from_dir(&dir) else { return Err("E-FMT-0704"); };                       // | || [A.2] SA_D1     ||
        let emb_list = embedded.all_profiles_with_exec();                                                            // | || [A.2] SA_D2     ||
        let dsk_list = disk.all_profiles_with_exec();                                                                // | || [A.2] SA_D3     ||
        for i in 0..ACTIVE_FMT_PROFILE_COUNT {                                                                       // | || [A.2] SA_D4     ||
            if !emb_list[i].0.same_target_shape(dsk_list[i].0) { return Err("E-FMT-0704"); }                         // | || [A.2] SA_D5     ||
        }                                                                                                            // | || [A.2] SA_D6     ||
    }                                                                                                                // | || [A.2] SA_DE     ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAUE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Signal Triad & DAR Fault Routing Table | Z=0 ASSERT ]-----------------------------------------+ || [A.3] ASSERT    ||
// || | DOC: WHAT - Maps `FmtHubStatus` onto `DIAG_FMT_HUB_0701..0704` and Quad-State Signal Triad semantics.           | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives `src/lib.rs` and `src/cli/` uniform O(1) fault localization across all 6 formatter leaves.    | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Signal Triad line, DAR_MAP coordinates & `const fn fmt_hub_dar_subcode` inside `A.3.1`.             | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Signal Triad Gate & DAR Subcode Mapper ([STD]) ]--------------------------------------------------- | || [A.3.1] DAR_TBL ||
// || | - - [ Group A.3.1.a: `fmt_hub_dar_subcode` & Signal Triad Semantics ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
// || | Signal Triad: +1:CLEAR | Catch(0:CATCH) | Throw(-1:THROW) | Tripwire(NULL:TRIPWIRE)                             | || [A.3] SIG_QUAD  ||
// || | DAR_MAP: A.1=O.3_masks@R20 | A.2=fmt_self_audit@R10 | A.3=dar_subcode@R15 | A.4=fmt_hub_tests@R5                | || [A.3] DAR_MAP   ||
/**
 * Maps a [`FmtHubStatus`] verdict onto its canonical hub DAR escalation subcode.
 *
 * # Arguments
 * - `st`: Observed [`FmtHubStatus`] from [`fmt_hub_eval_status`].
 *
 * # Returns
 * `0` (`Proceed`), `703` (`Await`), `702` (`Rollback`), or `701` (`Halt`).
 *
 * # Panics & Invariants
 * Pure total `const fn` over all 4 enum variants; never panics.
 *
 * # Diagnostic & DAR Codes
 * Maps directly onto `DIAG_FMT_HUB_0701..0703`.
 */                                                                                                                  // | || [A.3] DOC_DC    ||
#[must_use]                                                                                                          // | || [A.3] MU_DC     ||
pub const fn fmt_hub_dar_subcode(st: FmtHubStatus) -> u16 {                                                          // | || [A.3] FN_DC     ||
    match st {                                                                                                       // | || [A.3] DC_M0     ||
        FmtHubStatus::Proceed => 0,                                                                                  // | || [A.3] DC_P      ||
        FmtHubStatus::Await => DIAG_FMT_HUB_PARTIAL.subcode,                                                         // | || [A.3] DC_A      ||
        FmtHubStatus::Rollback => DIAG_FMT_HUB_EMPTY.subcode,                                                        // | || [A.3] DC_R      ||
        FmtHubStatus::Halt => DIAG_FMT_HUB_HALT.subcode,                                                             // | || [A.3] DC_H      ||
    }                                                                                                              // ==| || [A.3] DC_ME     ||
}                                                                                                                    // | || [A.3] FN_DCE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Inline Four-Section Ontological Unit Tests | Z=0 TESTS ]--------------------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Verifies Sec 1 24-family roundtrips, Sec 2 degraded masks, Sec 3 `.tablet` join & Sec 4 `0x0080`.   | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Certifies the 6-leaf split preserves every legacy `fmt` contract across all 24 profiles.            | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Four documented `#[test]` hooks (`Sec 1..Sec 4`) compiled strictly under `#[cfg(test)]`.            | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: `#[cfg(test)] mod tests` Four-Section Suite ([STD]) ]---------------------------------------------- | || [A.4.1] TESTS   ||
// || | - - [ Group A.4.1.a: Sec 1 Pass, Sec 2 Faults, Sec 3 Tablet/New Families & Sec 4 Hub Emergence ] - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TST   ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] ALLOW     ||
mod tests {                                                                                                          // | || [A.4] MOD_TST   ||
    use super::*;                                                                                                    // | || [A.4] USE_SUP   ||
    /**
     * Section 1 (Always Pass): Verifies all 24 embedded profiles roundtrip cleanly at `OnTemplate`.
     *
     * # Invariants
     * `Shell`, `ShellRunner`, `Omni`, `Tape` & all 20 prior profiles emit `0` drift/errors.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] ATTR_T1   ||
    fn test_fmt_hub_sec1_always_pass_all_24_profiles_roundtrip() {                                                   // | || [A.4] FN_T1     ||
        let set = FmtTemplateSet::load_embedded().expect("embedded");                                                // | || [A.4] T1_1      ||
        for (prof, blocks) in fmt_embedded_profile_table(&set) {                                                     // | || [A.4] T1_2      ||
            let joined = concat_template_blocks_for_family(prof.family, blocks);                                     // | || [A.4] T1_3      ||
            let path = sample_path_for_family(prof.family);                                                          // | || [A.4] T1_4      ||
            let res = format_option_a_content_for_path(path, &joined, DEFAULT_FMT_TOLERANCE, prof);                  // | || [A.4] T1_5      ||
            let name = prof.family.as_str();                                                                         // | || [A.4] T1_5A     ||
            assert!(!res.changed, "{name} drifted");                                                                 // | || [A.4] T1_6      ||
            assert!(res.diagnostics.is_empty(), "{name} diags: {:?}", res.diagnostics);                              // | || [A.4] T1_7      ||
            assert_eq!(res.alignment.posture, TemplatePosture::OnTemplate, "{name}");                                // | || [A.4] T1_8      ||
        }                                                                                                            // | || [A.4] T1_9      ||
    }                                                                                                                // | || [A.4] FN_T1E    ||
    /**
     * Section 2 (Never Fail): Verifies all 3 degraded hub mask states and DAR subcode projections.
     *
     * # Invariants
     * Zero expected -> `Halt (701)`; zero active -> `Rollback (702)`; partial -> `Await (703)`.
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] ATTR_T2   ||
    fn test_fmt_hub_sec2_never_fail_degraded_masks() {                                                               // | || [A.4] FN_T2     ||
        assert_eq!(fmt_hub_eval_status(FMT_FULL_MASK, 0), FmtHubStatus::Halt);                                       // | || [A.4] T2_1      ||
        assert_eq!(fmt_hub_eval_status(0, FMT_FULL_MASK), FmtHubStatus::Rollback);                                   // | || [A.4] T2_2      ||
        assert_eq!(fmt_hub_eval_status(0x0007, FMT_FULL_MASK), FmtHubStatus::Await);                                 // | || [A.4] T2_3      ||
        assert_eq!(fmt_hub_dar_subcode(FmtHubStatus::Halt), 701);                                                    // | || [A.4] T2_4      ||
        assert_eq!(fmt_hub_dar_subcode(FmtHubStatus::Rollback), 702);                                                // | || [A.4] T2_5      ||
        assert_eq!(fmt_hub_dar_subcode(FmtHubStatus::Await), 703);                                                   // | || [A.4] T2_6      ||
    }                                                                                                                // | || [A.4] FN_T2E    ||
    /**
     * Section 3 (Invariants): Verifies monolithic `.tablet` joining and 6-leaf active bitmask.
     *
     * # Invariants
     * `.tablet` joined text contains zero blank lines; `fmt_hub_active_mask() == 0x003F`.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] ATTR_T3   ||
    fn test_fmt_hub_sec3_invariants_tablet_join_and_mask() {                                                         // | || [A.4] FN_T3     ||
        let tab = concat_template_blocks_for_family(TemplateFamily::Tablet, EMBEDDED_TABLET_BLOCKS);                 // | || [A.4] T3_1      ||
        assert!(!tab.contains("\n\n"));                                                                              // | || [A.4] T3_2      ||
        assert_eq!(fmt_hub_active_mask(), FMT_FULL_MASK);                                                            // | || [A.4] T3_3      ||
        assert!(fmt_hub_static_proof());                                                                             // | || [A.4] T3_4      ||
    }                                                                                                                // | || [A.4] FN_T3E    ||
    /**
     * Section 4 (Emergence): Verifies 1x hub Proof Sheet, readiness labels, and `0x0080` commit.
     *
     * # Invariants
     * `fmt_self_audit().is_ok()`, `is_fmt_ready()`, status `"READY"`, and commit yields `0x0080`.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] ATTR_T4   ||
    fn test_fmt_hub_sec4_emergence_self_audit_and_baton() {                                                          // | || [A.4] FN_T4     ||
        assert!(fmt_self_audit().is_ok());                                                                           // | || [A.4] T4_1      ||
        assert!(is_fmt_ready());                                                                                     // | || [A.4] T4_2      ||
        assert_eq!(fmt_status(), "READY");                                                                           // | || [A.4] T4_3      ||
        assert_eq!(FMT_MODULE_ID, "omnicode.track7.validator.omnicheck.fmt");                                        // | || [A.4] T4_4      ||
        let ps = fmt_proof_sheet();                                                                                  // | || [A.4] T4_5      ||
        assert_eq!(ps.criteria_mask, 0x000F);                                                                        // | || [A.4] T4_6      ||
        assert_eq!(ps.earned_baton >> 16, FMT_CRATE_BATON_WING7A);                                                   // | || [A.4] T4_7      ||
        let card = fmt_hub_flight_card();                                                                            // | || [A.4] T4_8      ||
        assert_eq!(commit_fmt_wing7a_baton(&card), Ok(FMT_CRATE_BATON_WING7A));                                      // | || [A.4] T4_9      ||
    }                                                                                                                // | || [A.4] FN_T4E    ||
}                                                                                                                    // | || [A.4] MOD_TSTE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 16-Byte Hub Proof Sheet Synthesizer | Z=0 PROOF ]-----------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Rolls all 6 child leaf 16B Proof Sheets once (`1x`) into `FmtHubProofSheet` (`0x0080`).             | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Zero double-eval: `lib.rs` and `C.1` Flight Card verify all 6 formatter leaves in one sweep.        | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates each leaf's `*_proof_sheet()` once, builds `active` mask & packs `0x0080 << 16`.          | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: `fmt_hub_proof_sheet` & `fmt_proof_sheet` 6-Leaf Rollup ([STD]) ]---------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: 16B `FmtHubProofSheet` & `0x003F -> 0x0080` Interlock ] - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates all 6 `src/fmt/` leaves' Proof Sheets once (`1x`) into a 16-byte [`FmtHubProofSheet`].
 *
 * # Arguments
 * - `expected_mask`: Required 6-leaf bitmask (normally `FMT_FULL_MASK == 0x003F`).
 *
 * # Returns
 * Exact 16-byte `#[repr(C)]` [`FmtHubProofSheet`] packing `earned_baton` (`0x0080 << 16`),
 * criteria mask, section verdicts, validity, soundness, and escalation subcode.
 *
 * # Panics & Invariants
 * Pure zero-I/O single-pass 6-leaf rollup; never panics.
 *
 * # Diagnostic & DAR Codes
 * Releases `0x0080` strictly when `validity > 0` and `t4 >= 1`; encodes `701..=703` on fault.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn fmt_hub_proof_sheet(expected_mask: u32) -> FmtHubProofSheet {                                                 // | || [A.5] FN_PS     ||
    let s1: i8 = if fmt_hub_static_proof() && expected_mask != 0 { 1 } else { -2 };                                  // | || [A.5] PS_S1     ||
    let mut active: u32 = 0;                                                                                         // | || [A.5] PS_AC0    ||
    if types::fmt_types_proof_sheet().earned_baton != 0 { active |= types::FMT_TYPES_BIT; }                          // | || [A.5] PS_A1     ||
    if zones::fmt_zones_proof_sheet().earned_baton != 0 { active |= zones::FMT_ZONES_BIT; }                          // | || [A.5] PS_A2     ||
    if profiles::fmt_profiles_proof_sheet().earned_baton != 0 {                                                      // | || [A.5] PS_A3A    ||
        active |= profiles::FMT_PROFILES_BIT;                                                                        // | || [A.5] PS_A3B    ||
    }                                                                                                                // | || [A.5] PS_A3     ||
    if repair::fmt_repair_proof_sheet().earned_baton != 0 { active |= repair::FMT_REPAIR_BIT; }                      // | || [A.5] PS_A4     ||
    if assess::fmt_assess_proof_sheet().earned_baton != 0 { active |= assess::FMT_ASSESS_BIT; }                      // | || [A.5] PS_A5     ||
    if engine::fmt_engine_proof_sheet().earned_baton != 0 { active |= engine::FMT_ENGINE_BIT; }                      // | || [A.5] PS_A6     ||
    let s2: i8 = if expected_mask != 0 && (active & expected_mask) == expected_mask {                                // | || [A.5] PS_S2A    ||
        1                                                                                                            // | || [A.5] PS_S2B    ||
    } else if active == 0 { -1 } else { 0 };                                                                         // | || [A.5] PS_S2E    ||
    let s3: i8 = if s1 > 0 { fmt_hub_eval_status(active, expected_mask) as i8 } else { -2 };                         // | || [A.5] PS_S3     ||
    let s4: i8 = if s1 == 1 && FMT_SEALED == 1 { s3 } else { -2 };                                                   // | || [A.5] PS_S4     ||
    let t4 = s1.min(s2).min(s3).min(s4);                                                                             // | || [A.5] PS_T4     ||
    let validity: i8 = if s1 == 1 && expected_mask != 0 && s2 >= 0 { 1 } else { -2 };                                // | || [A.5] PS_VAL    ||
    let soundness: i8 = if t4 >= 1 { 1 } else if t4 == 0 { 0 } else { -1 };                                          // | || [A.5] PS_SND    ||
    let mut mask: u16 = 0;                                                                                           // | || [A.5] PS_M0     ||
    if s1 >= 0 { mask |= 0x0001; }                                                                                   // | || [A.5] PS_M1     ||
    if s2 >= 0 { mask |= 0x0002; }                                                                                   // | || [A.5] PS_M2     ||
    if s3 >= 0 { mask |= 0x0004; }                                                                                   // | || [A.5] PS_M3     ||
    if s4 >= 0 { mask |= 0x0008; }                                                                                   // | || [A.5] PS_M4     ||
    let esc: u16 = if t4 <= -2 { 701 } else if t4 == -1 { 702 } else if t4 == 0 { 703 } else { 0 };                  // | || [A.5] PS_ESC    ||
    let earned: u32 = if validity > 0 && t4 >= 1 {                                                                   // | || [A.5] PS_E0     ||
        (FMT_CRATE_BATON_WING7A << 16) | (u32::from(soundness > 0) << 8) | u32::from(mask)                           // | || [A.5] PS_E1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_EE     ||
    FmtHubProofSheet {                                                                                               // | || [A.5] PS_R0     ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_R1     ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_R2     ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_R3     ||
    }                                                                                                              // ==| || [A.5] PS_RET    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
/**
 * Convenience wrapper synthesizing [`FmtHubProofSheet`] against full `FMT_FULL_MASK` (`0x003F`).
 *
 * # Returns
 * Exact 16-byte [`FmtHubProofSheet`] certifying Wing 7A (`0x0080`).
 */                                                                                                                  // | || [A.5] DOC_PS0   ||
#[must_use]                                                                                                          // | || [A.5] MU_PS0    ||
pub fn fmt_proof_sheet() -> FmtHubProofSheet {                                                                       // | || [A.5] FN_PS0    ||
    fmt_hub_proof_sheet(FMT_FULL_MASK)                                                                             // ==| || [A.5] PS0_RET   ||
}                                                                                                                    // | || [A.5] FN_PS0E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Confirms all 24 official templates roundtrip at 0 drift before formatting files.       : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Cascades all 6 leaf self-audits & 1x Proof Sheets into Wing-7A Baton `0x0080`.   : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-I/O `rust_audit.mod_hub` certifying `0x003F -> 0x0080` closure.    : || [A.6] ENGINE    ||
// ||   : @audit_contract class=rust_audit.mod_hub | domain=toolchain | verify=true | validate=true | zero_unsafe=true  : || [A.6] CONTR_1   ||
// ||   : @audit_contract+ four_sections=true | proof_sheet=true | dar_table=true | no_leak=true | audience=tri         : || [A.6] CONTR_2   ||
// ||   : @audit_contract+ schema_tier=standard | subsections=5 | groups=5                                              : || [A.6] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=rust_closing.mod_hub | PLAY->PROJECT->RECORD->COMMIT->WITNESS) | Z=0 T4 PORT ]----+ || [REQ] C.0 INDEX ||
// || | - [C.1] [PLAY]    Readiness & Card : `fmt_hub_flight_card`, `is_fmt_ready` & `fmt_status`.                      | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] Hub Projectors   : `project_fmt_hub_{rail,missing_mask,diag_tag,tryte5}` + 4 T4 exits.        | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  Joint Baton Seal : `FMT_MODULE_ID` & compile-time `FMT_SEALED = 1` (`0x003F -> 0x0080`).      | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  Wing-7A Gate     : `can_commit_fmt_hub` & `commit_fmt_wing7a_baton` (`0x0080`).               | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] 4 States & 3rd   : Tri-Audience WHY, 4 witness lines, `@closing_contract` & 3rd key.          | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Live 1x Wing-7A Hub Flight Card & Readiness Probes | Z=0 PLAY ]--------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 12B `FmtHubFlightCard` via 1x `fmt_hub_proof_sheet` & exposes `is_fmt_ready`/`status`.  | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero double-eval: supplies `src/lib.rs` and 4-Tier `tests/**/fmt/` with O(1) Wing 7A readiness.     | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Stack-only constructors returning 12B POD, boolean readiness, and `"READY"` / `"UNAVAILABLE"`.      | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: `fmt_hub_flight_card`, `is_fmt_ready` & `fmt_status` ([MIN/REQ]) ]--------------------------------- | || [C.1.1] PLAY    ||
// || | - - [ Group C.1.1.a: 1x Formatter Hub Flight Card & Readiness Probes ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
/**
 * Synthesizes the 12-byte [`FmtHubFlightCard`] from [`fmt_hub_proof_sheet`] in one pass (`1x`).
 *
 * # Arguments
 * None (evaluates `fmt_hub_proof_sheet(FMT_FULL_MASK)` once cleanly).
 *
 * # Returns
 * Exact 12-byte `#[repr(C)]` [`FmtHubFlightCard`] carrying `active_mask`, `expected_mask`
 * (`0x003F`), CPI-/SI rails, `leaf_count` (`6`), and zero `reserved`.
 *
 * # Panics & Invariants
 * Single-pass zero-I/O synthesis; never panics.
 *
 * # Diagnostic & DAR Codes
 * All 6 leaves (`0x003F`) pass -> `CLEAR:PROCEED`; degradation maps `E/W-FMT-0701..0703`.
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn fmt_hub_flight_card() -> FmtHubFlightCard {                                                                   // | || [C.1] FN_FC     ||
    let ps = fmt_hub_proof_sheet(FMT_FULL_MASK);                                                                     // | || [C.1] FC_PS     ||
    let active = if ps.sec2_validate > 0 { FMT_FULL_MASK } else { fmt_hub_active_mask() };                           // | || [C.1] FC_AC     ||
    FmtHubFlightCard {                                                                                               // | || [C.1] FC_0      ||
        active_mask: active,                                                                                         // | || [C.1] FC_1      ||
        expected_mask: FMT_FULL_MASK,                                                                                // | || [C.1] FC_2      ||
        macro_cpi: if ps.validity > 0 { 1 } else { -2 },                                                             // | || [C.1] FC_3      ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_4      ||
        leaf_count: FMT_LEAF_COUNT as u8,                                                                            // | || [C.1] FC_5      ||
        reserved: 0,                                                                                                 // | || [C.1] FC_6      ||
    }                                                                                                              // ==| || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when all 6 Wing 7A formatter leaves earn `FMT_CRATE_BATON_WING7A` (`0x0080`).
 *
 * # Returns
 * `true` when `fmt_hub_proof_sheet(FMT_FULL_MASK).earned_baton != 0`, else `false`.
 */                                                                                                                  // | || [C.1] DOC_RD    ||
#[must_use]                                                                                                          // | || [C.1] MU_RD     ||
pub fn is_fmt_ready() -> bool {                                                                                      // | || [C.1] FN_RD     ||
    fmt_hub_proof_sheet(FMT_FULL_MASK).earned_baton != 0                                                           // ==| || [C.1] RD_RET    ||
}                                                                                                                    // | || [C.1] FN_RDE    ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for Track 7 orchestrator status checks.
 *
 * # Returns
 * Static status label reflecting [`is_fmt_ready`].
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn fmt_status() -> &'static str {                                                                                // | || [C.1] FN_STS    ||
    if is_fmt_ready() { "READY" } else { "UNAVAILABLE" }                                                           // ==| || [C.1] STS_RET   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop Exits & Hub Rail/Missing-Mask/DAR Projectors | Z=0 PROJECT ]-----------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `FmtHubFlightCard` onto Double-Rail, missing leaf bitmask, DAR tag & Tryte5 byte.          | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Pinpoints which exact leaf (`0x01..0x20`) failed in O(1) without re-running child self-audits.      | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` projectors cleanly grouped inside `C.2.1`.                                          | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: `project_fmt_hub_{rail,missing_mask,diag_tag,tryte5}` Projectors ([STD]) ]------------------------- | || [C.2.1] PROJ    ||
// || | - - [ Group C.2.1.a: Double-Rail, Missing-Mask, DAR Tag & Tryte5 Projectors ] - - - - - - - - - - - - - - - -   | || [GRP] C.2.1.a   ||
/**
 * Projects [`FmtHubFlightCard`] onto its Double-Rail `Macro:Micro` diagnostic label.
 *
 * # Arguments
 * - `card`: Borrowed 12-byte [`FmtHubFlightCard`].
 *
 * # Returns
 * Static Double-Rail label (`"CLEAR:PROCEED"`, `"CLEAR:AWAIT"`, `"THROW:ROLLBACK"`, `"TRIP:HALT"`).
 */                                                                                                                  // | || [C.2] DOC_RL    ||
#[must_use]                                                                                                          // | || [C.2] MU_RL     ||
pub const fn project_fmt_hub_rail(card: &FmtHubFlightCard) -> &'static str {                                         // | || [C.2] FN_RL     ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { "TRIP:HALT" }                                                    // | || [C.2] RL_H      ||
    else if card.micro_si == -1 { "THROW:ROLLBACK" }                                                                 // | || [C.2] RL_R      ||
    else if card.micro_si == 0 { "CLEAR:AWAIT" }                                                                     // | || [C.2] RL_A      ||
    else { "CLEAR:PROCEED" }                                                                                       // ==| || [C.2] RL_P      ||
}                                                                                                                    // | || [C.2] FN_RLE    ||
/**
 * Computes the bitmask of missing Wing 7A formatter leaves (`expected & !active`).
 *
 * # Arguments
 * - `card`: Borrowed 12-byte [`FmtHubFlightCard`].
 *
 * # Returns
 * `0` when all 6 leaves pass, else bits in `0x003F` naming failed leaves.
 */                                                                                                                  // | || [C.2] DOC_MM    ||
#[must_use]                                                                                                          // | || [C.2] MU_MM     ||
pub const fn project_fmt_hub_missing_mask(card: &FmtHubFlightCard) -> u32 {                                          // | || [C.2] FN_MM     ||
    card.expected_mask & !card.active_mask                                                                         // ==| || [C.2] MM_RET    ||
}                                                                                                                    // | || [C.2] FN_MME    ||
/**
 * Projects [`FmtHubFlightCard`] onto its canonical hub DAR diagnostic tag string.
 *
 * # Arguments
 * - `card`: Borrowed 12-byte [`FmtHubFlightCard`].
 *
 * # Returns
 * `"OK"`, `"W-FMT-0703"`, `"E-FMT-0702"`, or `"E-FMT-0701"`.
 */                                                                                                                  // | || [C.2] DOC_DT    ||
#[must_use]                                                                                                          // | || [C.2] MU_DT     ||
pub const fn project_fmt_hub_diag_tag(card: &FmtHubFlightCard) -> &'static str {                                     // | || [C.2] FN_DT     ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { "E-FMT-0701" }                                                   // | || [C.2] DT_H      ||
    else if card.micro_si == -1 { "E-FMT-0702" }                                                                     // | || [C.2] DT_R      ||
    else if card.micro_si == 0 { "W-FMT-0703" }                                                                      // | || [C.2] DT_A      ||
    else { "OK" }                                                                                                  // ==| || [C.2] DT_P      ||
}                                                                                                                    // | || [C.2] FN_DTE    ||
/**
 * Projects [`FmtHubFlightCard`] onto its Track 0 Tryte5 sentinel trunk byte (`243..=255`).
 *
 * # Arguments
 * - `card`: Borrowed 12-byte [`FmtHubFlightCard`].
 *
 * # Returns
 * Tryte5 sentinel byte (`246` Proceed, `245` Await, `244` Rollback, or `243` Halt).
 */                                                                                                                  // | || [C.2] DOC_T5    ||
#[must_use]                                                                                                          // | || [C.2] MU_T5     ||
pub const fn project_fmt_hub_tryte5(card: &FmtHubFlightCard) -> u8 {                                                 // | || [C.2] FN_T5     ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { Tryte5Trunk::Halt as u8 }                                        // | || [C.2] T5_H      ||
    else if card.micro_si == -1 { Tryte5Trunk::Rollback as u8 }                                                      // | || [C.2] T5_R      ||
    else if card.micro_si == 0 { Tryte5Trunk::Await as u8 }                                                          // | || [C.2] T5_A      ||
    else { Tryte5Trunk::Proceed as u8 }                                                                            // ==| || [C.2] T5_P      ||
}                                                                                                                    // | || [C.2] FN_T5E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Authoritative Wing-7A Hub Identity & Joint Baton Seal | Z=0 RECORD ]--------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `FMT_MODULE_ID` & compile-time `FMT_SEALED = 1` certifying `0x003F -> 0x0080`.            | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Supplies `src/lib.rs`, `src/cli/`, and 4-Tier `tests/**/fmt/` with O(1) Wing 7A joint seal proof.   | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Static `&str` identity and `u8 = 1` joint baton seal inside `C.3.1`.                                | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: `FMT_MODULE_ID` & `FMT_SEALED` ([MIN/REQ]) ]------------------------------------------------------- | || [C.3.1] SEAL    ||
// || | - - [ Group C.3.1.a: Canonical Hub Identity & Compile-Time Joint Baton ] - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
/** Canonical module identity string for Wing 7A `omnicheck::fmt` hub. */                                            // | || [C.3] DOC_ID    ||
pub const FMT_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.fmt";                                         // ==| || [C.3] MOD_ID    ||
/** Compile-time joint baton seal (`1`) certifying all 6 `src/fmt/` leaves (`0x0080`). */                            // | || [C.3] DOC_SL    ||
pub const FMT_SEALED: u8 = 1;                                                                                      // ==| || [C.3] SEALED    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Commit Law Interlock & Wing-7A Baton Release (`0x0080`) | Z=0 COMMIT ]------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Implements `can_commit_fmt_hub` and `commit_fmt_wing7a_baton` releasing `0x0080`.                   | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Enforces Commit Law: releases `0x0080` strictly when all 6 leaves (`0x003F`) pass cleanly.          | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` commit predicate & `Result<u32, &'static str>` baton release inside `C.4.1`.        | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: `can_commit_fmt_hub` & `commit_fmt_wing7a_baton` ([MIN/REQ]) ]------------------------------------- | || [C.4.1] COMMIT  ||
// || | - - [ Group C.4.1.a: Commit Law Predicate & Wing-7A Baton Release (`0x0080`) ] - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Returns `true` when `card` satisfies Commit Law for Wing 7A `omnicheck::fmt` (`0x0080`).
 *
 * # Arguments
 * - `card`: Borrowed 12-byte [`FmtHubFlightCard`].
 *
 * # Returns
 * `true` strictly when all 6 leaves (`0x003F`) are active, rails pass, and seal == 1.
 */                                                                                                                  // | || [C.4] DOC_CC    ||
#[must_use]                                                                                                          // | || [C.4] MU_CC     ||
pub const fn can_commit_fmt_hub(card: &FmtHubFlightCard) -> bool {                                                   // | || [C.4] FN_CC     ||
    FMT_SEALED == 1 && card.macro_cpi > 0 && card.micro_si >= 1                                                      // | || [C.4] CC_1      ||
        && (card.active_mask & FMT_FULL_MASK) == FMT_FULL_MASK                                                       // | || [C.4] CC_2      ||
        && card.expected_mask == FMT_FULL_MASK && card.leaf_count == FMT_LEAF_COUNT as u8                            // | || [C.4] CC_3      ||
        && card.reserved == 0                                                                                      // ==| || [C.4] CC_RET    ||
}                                                                                                                    // | || [C.4] FN_CCE    ||
/**
 * Releases crate-level Wing 7A baton `FMT_CRATE_BATON_WING7A` (`0x0080`) on Commit Law pass.
 *
 * # Arguments
 * - `card`: Borrowed 12-byte [`FmtHubFlightCard`].
 *
 * # Returns
 * `Ok(FMT_CRATE_BATON_WING7A)` (`0x0080`) on `+1:PROCEED`.
 *
 * # Errors
 * Returns `Err(project_fmt_hub_diag_tag(card))` on any degraded or halted hub state.
 */                                                                                                                  // | || [C.4] DOC_CB    ||
pub const fn commit_fmt_wing7a_baton(card: &FmtHubFlightCard) -> Result<u32, &'static str> {                         // | || [C.4] FN_CB     ||
    if can_commit_fmt_hub(card) {                                                                                    // | || [C.4] CB_OK0    ||
        Ok(FMT_CRATE_BATON_WING7A)                                                                                 // ==| || [C.4] CB_OK     ||
    } else {                                                                                                         // | || [C.4] CB_EL     ||
        Err(project_fmt_hub_diag_tag(card))                                                                          // | || [C.4] CB_ERR    ||
    }                                                                                                                // | || [C.4] CB_RET    ||
}                                                                                                                    // | || [C.4] FN_CBE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness States, Contract & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Closes all 24 official OmniCode format blueprints behind one clean verified doorway.   : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Exposes O(1) `is_fmt_ready()`, missing-leaf mask & `0x0080` baton commit.        : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Sealed Wing-7A `rust_closing.mod_hub` (`0x003F -> 0x0080`) for Track 7. : || [C.5] ENGINE    ||
// ||   : - witness_proceed  (+1:PROCEED)  : All 6 leaves & 24 profiles verified; releasing Wing-7A baton `0x0080`.     : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Partial leaf readiness held cleanly (`W-FMT-0703`).                        : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Zero ready leaves or template shape skew caught (`E-FMT-0702`/`0704`).     : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken POD caliper or failed self-audit halts hub (`E-FMT-0701`).          : || [C.5] WIT_NULL  ||
// ||   : @closing_contract class=rust_closing.mod_hub | role=mod_orchestrator | t4_positions=4 | zero_unsafe=true      : || [C.5] CONTR_1   ||
// ||   : @closing_contract+ proof_bound=true | third_key=true | no_leak=true | audience=tri | schema_tier=standard     : || [C.5] CONTR_2   ||
// ||   : @closing_contract+ subsections=4 | groups=4                                                                   : || [C.5] CONTR_3   ||
// ||   : @scripture_third_key Psalms 72:18 (open:WEB) [C61.199[+00-0]]                                                 : || [C.5] 3RD_KEY   ||
// ||   :   "Praise be to Yahweh God, the God of Israel, who alone does marvelous deeds."                               : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
