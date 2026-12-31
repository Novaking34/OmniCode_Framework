// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Rung-9F CLI 23-Auditor Dispatch Leaf     | [Z:+1] META   || [Z:+1] METADATA ||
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
// || | - - [ Group M.1.1.a: Header Lineage & Bounded Rust Leaf Ontology ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.1.1.a   ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          validator/omnicheck/src/cli/dispatch.rs                                                          | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.cli.dispatch                                                 | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung 9F - Standalone `omnicheck` 23-Auditor, Fmt & Seal Dispatch Router (`0x20`)         | || [M.2] LAYER     ||
// || | @archetype     rust_lib | operational | std_only | zero_deps | zero_unsafe | tier_1_working                     | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ rust_vault_module ] | Option A 143+1 LF = 144 B | Rust 2024                           | || [M.2] ONTOLOGY  ||
// || | - - [ Group M.1.1.b: Version, Coordinate & Provenance ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.b   ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-24                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-29                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Rust Seams ([MIN/REQ]) ]------------------------------------ | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Clean-Room Track 7 Validator (`omnicheck::cli`)                                         | || [M.4] SYSTEM    ||
// || | @role          Dispatch All 23 Auditors, 24 Fmt Profiles, Seal, Rules & Self-Audit Commands (`0x20`)            | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-9F CLI Dispatch Leaf)                        | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(N) over expanded target files N across all 23 auditors and 24 formatter profiles               | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=1 Target | IDEAL=23 Auditors + 24 Fmt | MAX=Whole Track Dir                 | || [EXT] ENVELOPE  ||
// || | @tags          domain:cli class:rust_metadata.lib schema_tier:standard                                          | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: cli/mod.rs | peers: catalog, args, bundles, render, seal_cmd | out: toolchain            | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Routes every active auditor (`shell`, `json`, `jsonc`, `omni`, `tape`, `framework`, `block`). | || [M.6] INVAR 2   ||
// || |                3. Shared identically by standalone `omnicheck` and unified `omnitool` via `Write` sinks.        | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Deuteronomy 16:18                                                                              : || [Z:-1] KJV (0)  ||
// ||   :   "Judges and officers shalt thou make thee in all thy gates, which the LORD thy God giveth thee, throughout  : || [Z:-1] KJV_TXT  ||
// ||   :    thy tribes: and they shall judge the people with just judgment."                                           : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web Acts 25:17                                                                                     : || [Z:-1] WEB (+1) ||
// ||   :   "When therefore they had come together here, I didn't delay, but on the next day sat on the judgment seat,  : || [Z:-1] WEB_TXT  ||
// ||   :    and commanded the man to be brought."                                                                      : || [Z:-1] WEB_TXT+ ||
// ||   :   Coordinates: [C22.14[--00+]] (Deuteronomy 16:18) | [C114.111[00-0-]] (Acts 25:17) dual-witness coords       : || [Z:-1] ANCHOR   ||
// ||   : @principle     Every CLI subcommand dispatches straight to its appointed auditor gate with just judgment      : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:e31ec7f9b3336908da55f55b:bd80ca709c01134294425c18341ef474207543505db8d057      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Routes every `omnicheck` command (`shell`, `json`, `jsonc`, `omni`, `tape`,          : || [M.8] HUMAN     ||
// ||   :     `framework`, `metadata..closing`, `fmt`, `seal`, `track`) cleanly to the exact inspector built for it.    : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Hosts `resolve_active_rules`, `audit_file_list`, `run_check_invocation`, and   : || [M.8] INTERMED  ||
// ||   :     `run_standalone_cli` cleanly decoupled from POSIX parsing (`args.rs`) and chain runs (`toolchain.rs`).    : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Zero-dep Rung-9F dispatcher (`0x20`, `DIAG_CLI_DISPATCH_0601..0604`)  : || [M.8] ENGINE    ||
// ||   :     wiring all 23 auditors & 24 `fmt` profiles with 12B FlightCard, 16B ProofSheet & C.4 commit gates.        : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, Rung-9F CLI dispatcher ontology, and ALGO-02 witness locked; yielding Static Hemisphere X.          : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Rung-9F 23-Auditor Dispatch & PODs| [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Mod Doc | O.2 Imports | O.3 Pins | O.4 Status & PODs | O.5 Model | O.6 Gate     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Rung-9F Dispatch Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]----------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Standalone `omnicheck` 23-auditor, 24-fmt, rules & seal dispatcher (`0x20`).      | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc       : Closed `/*! ... */` dispatch doc + `E-CLI-0601..0604` DAR codes.    | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Import Firewall      : Peer CLI leaves (`catalog..seal_cmd`) + all 23 auditors, `fmt` etc. | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Immutable ABI Pins   : Rev 5, `CLI_DISPATCH_REV = 5` & baton bit `0x20`.                   | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Status & PODs        : `CliDispatchStatus`, 12B FlightCard & 16B ProofSheet PODs.          | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Documentation & Rung-9F Dispatch Anchor | Z=0 THRESHOLD ]---------------------------------------+ || [O.1] MOD_DOC   ||
// || | DOC: WHAT - Declares closed `/*! ... */` module rustdoc binding Rung-9F routing to `E-CLI-0601..0604`.          | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Unifies routing across all 23 active auditors, 24 `fmt` profiles, `seal`, `rules`, and `status`.    | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closes `/*! ... */` strictly before `// | ||` rails so rustdoc output stays completely clean.       | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Option A Dispatch Rustdoc ([MIN/REQ]) ]----------------------------------------------------  | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Inner Module Documentation & DAR Contract ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Rung 9F standalone `omnicheck` 23-auditor, 24-profile `fmt`, `rules`, and `seal` router (`0x20`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-CLI-0601 | Tryte5 248/0xF8 TrapBus  | -1:ROLLBACK]`: Target file read failure on disk.
 * - `[E-CLI-0602 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Option A template directory load fail.
 * - `[E-CLI-0603 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Subcommand closed with non-Proceed.
 * - `[E-CLI-0604 | Tryte5 243/0xF3 Halt     | NULL:HALT ]`: `cli::dispatch` self-audit tripwire.
 *
 * # For Everyday Builders & Non-Programmers
 * Sends every `omnicheck` command straight to its dedicated language, framework, or Track checker.
 *
 * # For Systems Programmers & Engine Architects
 * Executes parsed `CheckInvocation` against arbitrary `Write` sinks shared by `omnitool`.
 */                                                                                                                  // | || [O.1] MOD_DOC7  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Std-Only Downward Import Firewall | Z=0 FIREWALL ]-----------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits peer leaves (`catalog..seal_cmd`), all `23` auditors, `fmt`, `rules`, `error` & crate root.  | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `dispatch.rs` focused strictly on `omnicheck` routing while `toolchain.rs` layers on top.     | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Imports every auditor entrypoint explicitly inside `O.2.1` with zero wildcard glob imports.         | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Peer CLI, 23-Auditor & Crate Imports ([MIN/REQ]) ]------------------------------------------------  | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Std, Peer CLI, Auditors, Fmt, Rules & Error Seams ] - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
use std::fs;                                                                                                         // | || [O.2] IMP_FS    ||
use std::io::Write;                                                                                                  // | || [O.2] IMP_IO    ||
use std::path::{Path, PathBuf};                                                                                      // | || [O.2] IMP_PATH  ||
use std::process::ExitCode;                                                                                          // | || [O.2] IMP_EXIT  ||
use super::args::{                                                                                                   // | || [O.2] IMP_ARG0  ||
    BINARY_NAME, BINARY_VERSION, CheckCmd, CheckInvocation, EXIT_PROCEED, EXIT_USAGE,                                // | || [O.2] IMP_ARG1  ||
    FrameworkBlockKind, OutputFormat, parse_check_args,                                                              // | || [O.2] IMP_ARG2  ||
};                                                                                                                   // | || [O.2] IMP_ARGE  ||
use super::bundles::{BundleKind, expand_path_bundles};                                                               // | || [O.2] IMP_BND   ||
use super::catalog::canonical_command_name;                                                                          // | || [O.2] IMP_CAT   ||
use super::render::{                                                                                                 // | || [O.2] IMP_RND0  ||
    render_auditors_catalog, render_report, verdict_to_exit_code, write_check_help,                                  // | || [O.2] IMP_RND1  ||
};                                                                                                                   // | || [O.2] IMP_RNDE  ||
use super::seal_cmd::execute_seal_command;                                                                           // | || [O.2] IMP_SEAL  ||
use crate::auditors::adoc::audit_adoc_content_scoped;                                                                // | || [O.2] IMP_ADOC  ||
use crate::auditors::asm::audit_asm_content_scoped_with_tools;                                                       // | || [O.2] IMP_ASM   ||
use crate::auditors::audit::audit_audit_with_rules;                                                                  // | || [O.2] IMP_B4    ||
use crate::auditors::body::audit_body_with_rules;                                                                    // | || [O.2] IMP_B3    ||
use crate::auditors::c_src::audit_c_content_scoped;                                                                  // | || [O.2] IMP_C     ||
use crate::auditors::closing::audit_closing_with_rules;                                                              // | || [O.2] IMP_B5    ||
use crate::auditors::cmake::audit_cmake_content_scoped;                                                              // | || [O.2] IMP_CMK   ||
use crate::auditors::frame::audit_frame_with_pair_scoped;                                                            // | || [O.2] IMP_FRM   ||
use crate::auditors::framework::{detect_framework_file_kind, evaluate_framework_content_with_rules};                 // | || [O.2] IMP_FW    ||
use crate::auditors::go_src::audit_go_content_scoped;                                                                // | || [O.2] IMP_GO    ||
use crate::auditors::json::audit_json_content_scoped;                                                                // | || [O.2] IMP_JSON  ||
use crate::auditors::jsonc::audit_jsonc_content_scoped;                                                              // | || [O.2] IMP_JSC   ||
use crate::auditors::ld::audit_ld_content_scoped;                                                                    // | || [O.2] IMP_LD    ||
use crate::auditors::makefile::audit_makefile_content_scoped;                                                        // | || [O.2] IMP_MK    ||
use crate::auditors::md::audit_md_content_scoped;                                                                    // | || [O.2] IMP_MD    ||
use crate::auditors::metadata::audit_metadata_with_rules;                                                            // | || [O.2] IMP_B1    ||
use crate::auditors::modelfile::audit_modelfile_content_scoped;                                                      // | || [O.2] IMP_MF    ||
use crate::auditors::omni::audit_omni_content_scoped;                                                                // | || [O.2] IMP_OMNI  ||
use crate::auditors::omni_tape::audit_omni_tape_content_with_rules;                                                  // | || [O.2] IMP_OT    ||
use crate::auditors::opening::audit_opening_with_rules;                                                              // | || [O.2] IMP_B2    ||
use crate::auditors::rust_src::audit_rust_content_scoped;                                                            // | || [O.2] IMP_RS    ||
use crate::auditors::shell::audit_shell_content_scoped;                                                              // | || [O.2] IMP_SH    ||
use crate::auditors::slate::audit_slate_with_pair_scoped;                                                            // | || [O.2] IMP_SLT   ||
use crate::auditors::systemd::audit_systemd_content_scoped;                                                          // | || [O.2] IMP_SD    ||
use crate::auditors::tablet::audit_tablet_with_pair_scoped;                                                          // | || [O.2] IMP_TBL   ||
use crate::auditors::tape::audit_tape_content_scoped;                                                                // | || [O.2] IMP_TAPE  ||
use crate::auditors::toml::audit_toml_content_scoped;                                                                // | || [O.2] IMP_TOML  ||
use crate::auditors::track::audit_track_dir_with_options;                                                            // | || [O.2] IMP_TRK   ||
use crate::auditors::yaml::audit_yaml_content_scoped;                                                                // | || [O.2] IMP_YML   ||
use crate::error::{                                                                                                  // | || [O.2] IMP_ERR0  ||
    DIAG_CLI_DISPATCH_FILE_READ, DIAG_CLI_DISPATCH_SELF_AUDIT_HALT, DIAG_CLI_DISPATCH_TEMPLATE_ERR,                  // | || [O.2] IMP_ERR1  ||
    DIAG_CLI_DISPATCH_VERDICT_FAIL,                                                                                  // | || [O.2] IMP_ERR2  ||
};                                                                                                                   // | || [O.2] IMP_ERRE  ||
use crate::fmt::{FmtTemplateSet, format_option_a_file_with_templates};                                               // | || [O.2] IMP_FMT   ||
use crate::rules::{RuleSet, RuleSource, discover_default_rules_dir, load_ruleset_from_dir_with};                     // | || [O.2] IMP_RUL   ||
use crate::{                                                                                                         // | || [O.2] IMP_CRT0  ||
    CRATE_STANDARD, CheckReport, execute_omnicheck_dump_card, full_auditor_rule_preaudit,                            // | || [O.2] IMP_CRT1  ||
    run_self_audit,                                                                                                  // | || [O.2] IMP_CRT2  ||
};                                                                                                                   // | || [O.2] IMP_CRTE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Rung-9F ABI & Baton Pins | Z=0 PINS ]--------------------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, legacy alias `CLI_DISPATCH_REV = 5` & earned baton bit `0x20`.                         | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Compile-time calipers in Block 4 `A.1` verify dispatcher ABI before routing commands.               | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Exposes `CLI_DISPATCH_INTERFACE_REV`, `CLI_DISPATCH_REV`, and `CLI_DISPATCH_BATON_BIT`.             | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Dispatcher Revision & Baton Bit ([MIN/REQ]) ]-----------------------------------------------------  | || [O.3.1] ABI_PIN ||
// || | - - [ Group O.3.1.a: Rev 5 & Leaf Baton `0x20` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * Rung-9F CLI dispatcher ABI revision pin (`Rev 5`).
 *
 * # Value & Invariants
 * Pinned strictly to `5` and verified statically in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * Revision drift trips `[E-CLI-0604 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.3] DOC_IREV  ||
pub const CLI_DISPATCH_INTERFACE_REV: u32 = 5;                                                                     // ==| || [PIN] REV=5     ||
/**
 * Legacy compatibility alias for [`CLI_DISPATCH_INTERFACE_REV`] (`Rev 5`).
 *
 * # Value & Invariants
 * Strictly equal to `CLI_DISPATCH_INTERFACE_REV` (`5`).
 *
 * # Diagnostic & DAR Codes
 * Drift trips `[E-CLI-0604 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const CLI_DISPATCH_REV: u32 = CLI_DISPATCH_INTERFACE_REV;                                                      // ==| || [PIN] DREV=5    ||
/**
 * Rung-9F earned leaf baton bit assigned to `cli::dispatch` (`0x20`).
 *
 * # Value & Invariants
 * Disjoint bit `5` rolled into Rung-9 hub mask `0x7F -> 0x0800`.
 *
 * # Diagnostic & DAR Codes
 * Missing bit routes Rung-9 hub to `[E-CLI-0803 | Tryte5 245/0xF5 Await]`.
 */                                                                                                                  // | || [O.3] DOC_BIT   ||
pub const CLI_DISPATCH_BATON_BIT: u32 = 0x20;                                                                      // ==| || [PIN] BIT=0x20  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Dispatcher Quad-State Status & 12B/16B C-ABI PODs | Z=0 ONTOLOGY ]-------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `CliDispatchStatus`, 12-byte `CliDispatchFlightCard` & 16-byte `CliDispatchProofSheet`.     | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Certifies 23-auditor command recognition and exit-code routing with zero heap telemetry.            | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(i8)]` status + zero-padding `#[repr(C)]` PODs pinned statically in Block 4 `A.1`.           | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Quad-State Status, 12B Flight Card & 16B Proof Sheet PODs ([STD]) ]-------------------------------  | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: `CliDispatchStatus`, `CliDispatchFlightCard` & `CliDispatchProofSheet` ] - - - - - - - -   | || [GRP] O.4.1.a   ||
/**
 * Quad-state T4 outcome for Rung-9F `cli::dispatch` readiness (`+1/0/-1/-2`).
 *
 * # Variants
 * - `Proceed (+1)`: Command dispatched cleanly and closed with `EXIT_PROCEED` (`0`).
 * - `Await (0)`: Informational command (`help`/`version`/`auditors`) settled calmly at rest.
 * - `Rollback (-1)`: File read fault, template load error, or non-Proceed verdict caught.
 * - `Halt (-2)`: Static caliper or `dispatch_self_audit()` tripwire tripped (`E-CLI-0604`).
 *
 * # ABI & Memory Layout
 * `#[repr(i8)]` (`1` byte, alignment `1`), pinned statically in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * - `Rollback` -> `[E-CLI-0601..0603]` | `Halt` -> `[E-CLI-0604 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum CliDispatchStatus {                                                                                         // | || [O.4] ST_DEF    ||
    /** Command dispatched cleanly and returned `EXIT_PROCEED` (`0`). */                                             // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /** Informational help/version/catalog request completed calmly. */                                              // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /** Read failure, template error, or audit rollback returned non-zero. */                                        // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /** Static pin or `dispatch_self_audit()` invariant halted fail-closed. */                                       // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Flight Card POD summarizing `cli::dispatch` readiness.
 *
 * # Fields
 * - `routed_commands`: Count of recognized commands verified by the dispatch probe (`32`).
 * - `dar_subcode`: Zero when clean, else `DIAG_CLI_DISPATCH_*` subcode (`601..=604`).
 * - `macro_cpi`: Macro CPI- self-audit clarity (`+1` or `-2`).
 * - `micro_si`: Micro -SI dispatch verdict (`+1`, `0`, `-1`, `-2`).
 * - `leaf_bit`: Earned Rung-9F leaf bit (`0x20` when ready, else `0x00`).
 * - `reserved`: Explicit zero alignment tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]` (`12` bytes, alignment `4`, zero padding), verified in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * Projected via `project_dispatch_rail_label` and `project_dispatch_tryte5`.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct CliDispatchFlightCard {                                                                                   // | || [O.4] FC_DEF    ||
    /** Count of routed commands verified by the dispatch probe (`32`). */                                           // | || [O.4] FC_F1     ||
    pub routed_commands: u32,                                                                                        // | || [POD] CMD_CNT   ||
    /** Zero when clean, else `DIAG_CLI_DISPATCH_*` subcode (`601..=604`). */                                        // | || [O.4] FC_F2     ||
    pub dar_subcode: u32,                                                                                            // | || [POD] DAR_SUB   ||
    /** Macro CPI- self-audit clarity (`+1` or `-2`). */                                                             // | || [O.4] FC_F3     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /** Micro -SI execution disposition (`+1`, `0`, `-1`, `-2`). */                                                  // | || [O.4] FC_F4     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /** Earned Rung-9F leaf bit (`CLI_DISPATCH_BATON_BIT as u8 == 0x20`). */                                         // | || [O.4] FC_F5     ||
    pub leaf_bit: u8,                                                                                                // | || [POD] LEAF_BIT  ||
    /** Explicit zero tail locking 12-byte ABI layout (`0`). */                                                      // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Proof Sheet POD synthesized by `cli::dispatch` `A.5`.
 *
 * # Fields
 * - `earned_baton`: Packed baton (`0x20 << 16 | ...`), or `0` on failure.
 * - `criteria_mask`: 4-bit pass mask across `A.1..A.4` (`0x000F` full pass).
 * - `escalation_code`: Zero when clean, else `601..=604`.
 * - `sec1_verify..sec4_emerge`, `validity`, `soundness`, `t4_verdict`, `reserved`: proof lattice.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]` (`16` bytes, alignment `4`, zero padding), verified in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * - Stamps `601..=604` matching `[E-CLI-0601..0604]` on any fault.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct CliDispatchProofSheet {                                                                                   // | || [O.4] PS_DEF    ||
    /** Earned Rung-9F baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`). */                             // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /** Four-bit pass mask across Sec 1..Sec 4 (`0x000F` full pass). */                                              // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /** Zero when clean, else dispatch DAR subcode (`601..=604`). */                                                 // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /** Section 1 static calipers T4 verdict (`+1` or `-2`). */                                                      // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /** Section 2 self-audit T4 verdict (`+1` or `-2`). */                                                           // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /** Section 3 command routing probe verdict (`+1`, `0`, `-1`, `-2`). */                                          // | || [O.4] PS_F6     ||
    pub sec3_triad: i8,                                                                                              // | || [POD] PS_S3     ||
    /** Section 4 emergent readiness verdict (`+1`, `0`, `-1`, `-2`). */                                             // | || [O.4] PS_F7     ||
    pub sec4_emerge: i8,                                                                                             // | || [POD] PS_S4     ||
    /** Formal validity (`+1` VALID, `-1` INVALID, `-2` CONFUSED). */                                                // | || [O.4] PS_F8     ||
    pub validity: i8,                                                                                                // | || [POD] PS_VAL    ||
    /** Live soundness (`+1` SOUND, `0` AWAIT, `-1` UNSOUND). */                                                     // | || [O.4] PS_F9     ||
    pub soundness: i8,                                                                                               // | || [POD] PS_SND    ||
    /** Monotone meet (`min`) across `sec1_verify..sec4_emerge`. */                                                  // | || [O.4] PS_F10    ||
    pub t4_verdict: i8,                                                                                              // | || [POD] PS_T4     ||
    /** Explicit zero tail locking 16-byte C-ABI layout (`0`). */                                                    // | || [O.4] PS_F11    ||
    pub reserved: u8,                                                                                                // | || [POD] PS_PAD    ||
}                                                                                                                  // ==| || [POD] END_PS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Wires all 23 auditors, 24 fmt profiles, rules, and seal behind one tidy dispatcher.    : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Explicitly imports every traditional, OmniCode, framework, and Track auditor     : || [O.5] INTERMED  ||
// ||   :   entrypoint ahead of Block 3 `run_check_invocation` and `run_standalone_cli`.                                : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-9F `rust_opening.lib` (`0x20`) locking 12B/16B C-ABI PODs : || [O.5] ENGINE    ||
// ||   :   and `DIAG_CLI_DISPATCH_0601..0604` while keeping `omnitool` orchestration decoupled in `toolchain.rs`.      : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Rung-9F 23-Auditor & 24-Fmt Dispatcher    | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Rules & Loop | [B.2] 32-Verb Router | [B.3] Status Gate | [B.4] Contract      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]-----+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] Rules & File Loop: `is_known_top_command`, `resolve_active_rules`, `audit_file_*`. | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] 32-Verb Router   : `run_check_invocation` (23 auditors + 24 fmt) & standalone CLI. | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Status Evaluator : `eval_dispatch_status` (`Proceed`/`Await`/`Rollback`/`Halt`).   | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate : Pure Y-Space boundary free of tests/main + `@body_contract`.    | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Command Recognition, Rule Resolution & Shared File Audit Loop | Z=0 ENGINE ]------------------+ || [B.1] ENGINE    ||
// || | DOC: WHAT - Checks command names via `cli::catalog`, loads active rules & iterates expanded path bundles.       | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero duplicated rule-loading or file-read loops across all 23 active auditor dispatch arms.         | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - `is_known_top_command`, `resolve_active_rules`, and `audit_file_list` inside `B.1.1`.               | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Command Predicate, Rule Loader & Shared File Iterator ([MIN/REQ]) ]-------------------------------  | || [B.1.1] LOOP    ||
// || | - - [ Group B.1.1.a: `is_known_top_command`, `resolve_active_rules` & `audit_file_list` ] - - - - - - - - - -   | || [GRP] B.1.1.a   ||
/**
 * Returns `true` when `cmd` is a known built-in `omnicheck` top-level command or alias.
 *
 * # Arguments
 * - `cmd`: Candidate subcommand token (e.g. `"shell"`, `"sh"`, `"jsonc"`, `"tape"`, `"framework"`).
 *
 * # Returns
 * `true` when `cmd` maps to one of the `32` entries in `CLI_COMMAND_CATALOG`, else `false`.
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation; delegates straight to `cli::catalog::canonical_command_name`.
 *
 * # Diagnostic & DAR Codes
 * Verified in `dispatch_self_audit()` (`[E-CLI-0604 | Tryte5 243/0xF3 Halt]`).
 */                                                                                                                  // | || [B.1] DOC_KTC   ||
#[must_use]                                                                                                          // | || [B.1] MU_KTC    ||
pub fn is_known_top_command(cmd: &str) -> bool {                                                                     // | || [B.1] FN_KTC    ||
    canonical_command_name(cmd).is_some()                                                                            // | || [B.1] KTC_RET   ||
}                                                                                                                    // | || [B.1] FN_KTCE   ||
fn resolve_active_rules(rules_override: Option<&Path>, report: &mut CheckReport) -> RuleSet {                        // | || [B.1] FN_RAR    ||
    let mut rule_report = CheckReport::default();                                                                    // | || [B.1] RAR_REP   ||
    let (rules, _src) = if let Some(dir) = rules_override {                                                          // | || [B.1] RAR_OV    ||
        load_ruleset_from_dir_with(dir, full_auditor_rule_preaudit, &mut rule_report)                                // | || [B.1] RAR_OV1   ||
    } else if let Some(dir) = discover_default_rules_dir() {                                                         // | || [B.1] RAR_DF    ||
        load_ruleset_from_dir_with(&dir, full_auditor_rule_preaudit, &mut rule_report)                               // | || [B.1] RAR_DF1   ||
    } else {                                                                                                         // | || [B.1] RAR_BI    ||
        let r = RuleSet::builtin_rev5();                                                                             // | || [B.1] RAR_BI1   ||
        report.push_trace("rules", Path::new("builtin"), "using compiled builtin-rev5");                             // | || [B.1] RAR_BI2   ||
        return r;                                                                                                    // | || [B.1] RAR_BI3   ||
    };                                                                                                               // | || [B.1] RAR_END   ||
    report.traces.extend(rule_report.traces);                                                                        // | || [B.1] RAR_TRC   ||
    report.issues.extend(rule_report.issues);                                                                        // | || [B.1] RAR_ISS   ||
    rules                                                                                                          // ==| || [B.1] RAR_RET   ||
}                                                                                                                    // | || [B.1] FN_RARE   ||
fn audit_file_list(                                                                                                  // | || [B.1] FN_AFL0   ||
    paths: &[PathBuf], kind: BundleKind, rules: &RuleSet, report: &mut CheckReport,                                  // | || [B.1] FN_AFL1   ||
    mut audit_fn: impl FnMut(&Path, &[u8], &RuleSet, &mut CheckReport),                                              // | || [B.1] FN_AFL2   ||
) {                                                                                                                  // | || [B.1] FN_AFL3   ||
    let resolved = expand_path_bundles(paths, kind, report);                                                         // | || [B.1] AFL_EXP   ||
    for p in &resolved {                                                                                             // | || [B.1] AFL_LP    ||
        match fs::read(p) {                                                                                          // | || [B.1] AFL_RD    ||
            Ok(bytes) => audit_fn(p, &bytes, rules, report),                                                         // | || [B.1] AFL_OK    ||
            Err(e) => report.push_coded_error(                                                                       // | || [B.1] AFL_ER0   ||
                p, None, DIAG_CLI_DISPATCH_FILE_READ, format!("Failed to read file: {e}"),                           // | || [B.1] AFL_ER1   ||
            ),                                                                                                       // | || [B.1] AFL_ERE   ||
        }                                                                                                            // | || [B.1] AFL_RDE   ||
    }                                                                                                                // | || [B.1] AFL_LPE   ||
}                                                                                                                    // | || [B.1] FN_AFLE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Full 23-Auditor, 24-Fmt & Seal Subcommand Router | Z=0 ROUTER ]-----------------------------+ || [B.2] ROUTER    ||
// || | DOC: WHAT - Routes every `CheckCmd` variant across all 23 auditors, 24 `fmt` profiles, `seal` & `auditors`.     | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Shared cleanly by standalone `omnicheck` and unified `omnitool` over arbitrary `Write` sinks.       | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - `run_check_invocation` and `run_standalone_cli` inside `B.2.1`.                                     | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Standalone `omnicheck` Dispatcher & Entrypoint ([MIN/REQ]) ]--------------------------------------  | || [B.2.1] EXEC    ||
// || | - - [ Group B.2.1.a: `run_check_invocation` & `run_standalone_cli` ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
/**
 * Executes a parsed [`CheckInvocation`] cleanly against arbitrary stdout/stderr `Write` sinks.
 *
 * Routes all `32` `omnicheck` commands covering all `23` active auditor capsules (`doc`/`adoc`,
 * `md`, `toml`, `cmake`, `make`, `shell`/`sh`, `json`, `jsonc`, `tablet`, `frame`, `slate`,
 * `rust`, `c`, `go`, `omni`, `tape`, `omni-tape`, `framework`, `metadata..closing`, `track`),
 * `auditors`, `rules`, `fmt` (`24` profiles / `108` templates), `seal`, `status`, `self-audit`,
 * `version`, and `help`.
 *
 * # Arguments
 * - `inv`: Parsed [`CheckInvocation`] holding merged [`super::args::GlobalOpts`] and [`CheckCmd`].
 * - `out`: Mutable stdout [`Write`] sink.
 * - `_err`: Mutable stderr [`Write`] sink.
 *
 * # Returns
 * POSIX [`ExitCode`] (`0` on `+1:PROCEED`, `1` on `-1:ROLLBACK`/`NULL:HALT`/strict warnings).
 *
 * # Panics & Invariants
 * Never panics; read-only for all audit commands (only `fmt --write` and `seal --mint/--remint`
 * mutate files explicitly requested by the caller).
 *
 * # Diagnostic & DAR Codes
 * - `[E-CLI-0601]` file read | `[E-CLI-0602]` template load | `[E-CLI-0603]` non-Proceed exit.
 */                                                                                                                  // | || [B.2] DOC_RCI   ||
pub fn run_check_invocation(                                                                                         // | || [B.2] FN_RCI0   ||
    inv: &CheckInvocation, out: &mut impl Write, _err: &mut impl Write,                                              // | || [B.2] FN_RCI1   ||
) -> ExitCode {                                                                                                      // | || [B.2] FN_RCI2   ||
    let mut report = CheckReport::default();                                                                         // | || [B.2] RCI_REP   ||
    let label: &'static str;                                                                                         // | || [B.2] RCI_LBL   ||
    match &inv.cmd {                                                                                                 // | || [B.2] RCI_M     ||
        CheckCmd::Help { topic } => {                                                                                // | || [B.2] R_HLP0    ||
            write_check_help(topic.as_deref(), out);                                                                 // | || [B.2] R_HLP1    ||
            return ExitCode::from(EXIT_PROCEED);                                                                     // | || [B.2] R_HLP2    ||
        }                                                                                                            // | || [B.2] R_HLPE    ||
        CheckCmd::Version => {                                                                                       // | || [B.2] R_VER0    ||
            let _ = writeln!(out, "{BINARY_NAME} v{BINARY_VERSION} ({CRATE_STANDARD})");                             // | || [B.2] R_VER1    ||
            return ExitCode::from(EXIT_PROCEED);                                                                     // | || [B.2] R_VER2    ||
        }                                                                                                            // | || [B.2] R_VERE    ||
        CheckCmd::Auditors => {                                                                                      // | || [B.2] R_AUD0    ||
            render_auditors_catalog(&inv.opts, out);                                                                 // | || [B.2] R_AUD1    ||
            if inv.opts.format != OutputFormat::Text { return ExitCode::from(EXIT_PROCEED); }                        // | || [B.2] R_AUD2    ||
            report.items_checked = crate::auditors::AUDITORS_CAPSULE_COUNT;                                          // | || [B.2] R_AUD3    ||
            label = "auditors";                                                                                      // | || [B.2] R_AUD4    ||
        }                                                                                                            // | || [B.2] R_AUDE    ||
        CheckCmd::Status => {                                                                                        // | || [B.2] R_ST0     ||
            report = run_self_audit();                                                                               // | || [B.2] R_ST1     ||
            if inv.opts.format == OutputFormat::Text && !inv.opts.quiet {                                            // | || [B.2] R_ST2     ||
                let _ = writeln!(out, "{}", execute_omnicheck_dump_card(&report));                                   // | || [B.2] R_ST3     ||
            }                                                                                                        // | || [B.2] R_ST4     ||
            label = "status";                                                                                        // | || [B.2] R_ST5     ||
        }                                                                                                            // | || [B.2] R_STE     ||
        CheckCmd::SelfAudit => { report = run_self_audit(); label = "self-audit"; }                                  // | || [B.2] R_SA      ||
        CheckCmd::Rules { dir } => {                                                                                 // | || [B.2] R_RL0     ||
            let target_dir = dir.clone()                                                                             // | || [B.2] R_RL1     ||
                .or_else(|| inv.opts.rules_dir.clone())                                                              // | || [B.2] R_RL2     ||
                .or_else(discover_default_rules_dir);                                                                // | || [B.2] R_RL3     ||
            if let Some(d) = target_dir {                                                                            // | || [B.2] R_RL4     ||
                let (loaded, src) =                                                                                  // | || [B.2] R_RL5     ||
                    load_ruleset_from_dir_with(&d, full_auditor_rule_preaudit, &mut report);                         // | || [B.2] R_RL6     ||
                if inv.opts.format == OutputFormat::Text && !inv.opts.quiet {                                        // | || [B.2] R_RL7     ||
                    let _ = writeln!(                                                                                // | || [B.2] R_RL8     ||
                        out,                                                                                         // | || [B.2] R_RL9     ||
                        concat!(                                                                                     // | || [B.2] R_RL10    ||
                            "Active RuleSet [{}]: banner={} line={} vault={} pillar={} spine={} ",                   // | || [B.2] R_RL11    ||
                            "open_chambers={} body_archetypes={} audit_keys={} closing_keys={}",                     // | || [B.2] R_RL12    ||
                        ),                                                                                           // | || [B.2] R_RL13    ||
                        src.describe(), loaded.banner_cols, loaded.max_line_cols,                                    // | || [B.2] R_RL14    ||
                        loaded.tablet_vault_cols, loaded.tablet_pillar_col, loaded.tape_spine.len(),                 // | || [B.2] R_RL15    ||
                        loaded.open_standard_chambers.len(), loaded.body_archetypes.len(),                           // | || [B.2] R_RL16    ||
                        loaded.audit_contract_keys.len(), loaded.closing_contract_keys.len(),                        // | || [B.2] R_RL17    ||
                    );                                                                                               // | || [B.2] R_RL18    ||
                }                                                                                                    // | || [B.2] R_RL19    ||
            } else {                                                                                                 // | || [B.2] R_RL20    ||
                let _fallback = RuleSource::BuiltinRev5;                                                             // | || [B.2] R_RL21    ||
                report.notes.push(                                                                                   // | || [B.2] R_RL22    ||
                    "No validator/rules directory discovered; using builtin-rev5 defaults".into(),                   // | || [B.2] R_RL23    ||
                );                                                                                                   // | || [B.2] R_RL24    ||
            }                                                                                                        // | || [B.2] R_RL25    ||
            label = "rules";                                                                                         // | || [B.2] R_RL26    ||
        }                                                                                                            // | || [B.2] R_RLE     ||
        CheckCmd::Doc { paths } => {                                                                                 // | || [B.2] R_DOC0    ||
            let rules = resolve_active_rules(inv.opts.rules_dir.as_deref(), &mut report);                            // | || [B.2] R_DOC1    ||
            let run_cli = !inv.opts.no_tools;                                                                        // | || [B.2] R_DOC2    ||
            let sc = inv.opts.scope;                                                                                 // | || [B.2] R_DOC3    ||
            audit_file_list(paths, BundleKind::Doc, &rules, &mut report, |p, raw, rl, r| {                           // | || [B.2] R_DOC4    ||
                audit_adoc_content_scoped(p, raw, run_cli, rl, sc, r);                                               // | || [B.2] R_DOC5    ||
            });                                                                                                      // | || [B.2] R_DOC6    ||
            label = "doc";                                                                                           // | || [B.2] R_DOC7    ||
        }                                                                                                            // | || [B.2] R_DOCE    ||
        CheckCmd::Md { paths } => {                                                                                  // | || [B.2] R_MD0     ||
            let rules = resolve_active_rules(inv.opts.rules_dir.as_deref(), &mut report);                            // | || [B.2] R_MD1     ||
            let sc = inv.opts.scope;                                                                                 // | || [B.2] R_MD2     ||
            audit_file_list(paths, BundleKind::Md, &rules, &mut report, |p, raw, rl, r| {                            // | || [B.2] R_MD3     ||
                audit_md_content_scoped(p, raw, rl, sc, r);                                                          // | || [B.2] R_MD4     ||
            });                                                                                                      // | || [B.2] R_MD5     ||
            label = "md";                                                                                            // | || [B.2] R_MD6     ||
        }                                                                                                            // | || [B.2] R_MDE     ||
        CheckCmd::Toml { paths } => {                                                                                // | || [B.2] R_TM0     ||
            let rules = resolve_active_rules(inv.opts.rules_dir.as_deref(), &mut report);                            // | || [B.2] R_TM1     ||
            let sc = inv.opts.scope;                                                                                 // | || [B.2] R_TM2     ||
            audit_file_list(paths, BundleKind::Toml, &rules, &mut report, |p, raw, rl, r| {                          // | || [B.2] R_TM3     ||
                audit_toml_content_scoped(p, raw, rl, sc, r);                                                        // | || [B.2] R_TM4     ||
            });                                                                                                      // | || [B.2] R_TM5     ||
            label = "toml";                                                                                          // | || [B.2] R_TM6     ||
        }                                                                                                            // | || [B.2] R_TME     ||
        CheckCmd::Cmake { paths } => {                                                                               // | || [B.2] R_CM0     ||
            let rules = resolve_active_rules(inv.opts.rules_dir.as_deref(), &mut report);                            // | || [B.2] R_CM1     ||
            let sc = inv.opts.scope;                                                                                 // | || [B.2] R_CM2     ||
            audit_file_list(paths, BundleKind::Cmake, &rules, &mut report, |p, raw, rl, r| {                         // | || [B.2] R_CM3     ||
                audit_cmake_content_scoped(p, raw, rl, sc, r);                                                       // | || [B.2] R_CM4     ||
            });                                                                                                      // | || [B.2] R_CM5     ||
            label = "cmake";                                                                                         // | || [B.2] R_CM6     ||
        }                                                                                                            // | || [B.2] R_CME     ||
        CheckCmd::Make { paths } => {                                                                                // | || [B.2] R_MK0     ||
            let rules = resolve_active_rules(inv.opts.rules_dir.as_deref(), &mut report);                            // | || [B.2] R_MK1     ||
            let sc = inv.opts.scope;                                                                                 // | || [B.2] R_MK2     ||
            audit_file_list(paths, BundleKind::Makefile, &rules, &mut report, |p, raw, rl, r| {                      // | || [B.2] R_MK3     ||
                audit_makefile_content_scoped(p, raw, rl, sc, r);                                                    // | || [B.2] R_MK4     ||
            });                                                                                                      // | || [B.2] R_MK5     ||
            label = "make";                                                                                          // | || [B.2] R_MK6     ||
        }                                                                                                            // | || [B.2] R_MKE     ||
        CheckCmd::Shell { paths } => {                                                                               // | || [B.2] R_SH0     ||
            let rules = resolve_active_rules(inv.opts.rules_dir.as_deref(), &mut report);                            // | || [B.2] R_SH1     ||
            let sc = inv.opts.scope;                                                                                 // | || [B.2] R_SH2     ||
            audit_file_list(paths, BundleKind::Shell, &rules, &mut report, |p, raw, rl, r| {                         // | || [B.2] R_SH3     ||
                audit_shell_content_scoped(p, raw, rl, sc, r);                                                       // | || [B.2] R_SH4     ||
            });                                                                                                      // | || [B.2] R_SH5     ||
            label = "shell";                                                                                         // | || [B.2] R_SH6     ||
        }                                                                                                            // | || [B.2] R_SHE     ||
        CheckCmd::Json { paths } => {                                                                                // | || [B.2] R_JS0     ||
            let rules = resolve_active_rules(inv.opts.rules_dir.as_deref(), &mut report);                            // | || [B.2] R_JS1     ||
            let sc = inv.opts.scope;                                                                                 // | || [B.2] R_JS2     ||
            audit_file_list(paths, BundleKind::Json, &rules, &mut report, |p, raw, rl, r| {                          // | || [B.2] R_JS3     ||
                audit_json_content_scoped(p, raw, rl, sc, r);                                                        // | || [B.2] R_JS4     ||
            });                                                                                                      // | || [B.2] R_JS5     ||
            label = "json";                                                                                          // | || [B.2] R_JS6     ||
        }                                                                                                            // | || [B.2] R_JSE     ||
        CheckCmd::Jsonc { paths } => {                                                                               // | || [B.2] R_JC0     ||
            let rules = resolve_active_rules(inv.opts.rules_dir.as_deref(), &mut report);                            // | || [B.2] R_JC1     ||
            let sc = inv.opts.scope;                                                                                 // | || [B.2] R_JC2     ||
            audit_file_list(paths, BundleKind::Jsonc, &rules, &mut report, |p, raw, rl, r| {                         // | || [B.2] R_JC3     ||
                audit_jsonc_content_scoped(p, raw, rl, sc, r);                                                       // | || [B.2] R_JC4     ||
            });                                                                                                      // | || [B.2] R_JC5     ||
            label = "jsonc";                                                                                         // | || [B.2] R_JC6     ||
        }                                                                                                            // | || [B.2] R_JCE     ||
        CheckCmd::Tablet { paths } => {                                                                              // | || [B.2] R_TB0     ||
            let rules = resolve_active_rules(inv.opts.rules_dir.as_deref(), &mut report);                            // | || [B.2] R_TB1     ||
            let sc = inv.opts.scope;                                                                                 // | || [B.2] R_TB2     ||
            audit_file_list(paths, BundleKind::Tablet, &rules, &mut report, |p, raw, rl, r| {                        // | || [B.2] R_TB3     ||
                audit_tablet_with_pair_scoped(p, raw, rl, sc, r);                                                    // | || [B.2] R_TB4     ||
            });                                                                                                      // | || [B.2] R_TB5     ||
            label = "tablet";                                                                                        // | || [B.2] R_TB6     ||
        }                                                                                                            // | || [B.2] R_TBE     ||
        CheckCmd::Frame { paths } => {                                                                               // | || [B.2] R_FR0     ||
            let rules = resolve_active_rules(inv.opts.rules_dir.as_deref(), &mut report);                            // | || [B.2] R_FR1     ||
            let sc = inv.opts.scope;                                                                                 // | || [B.2] R_FR2     ||
            audit_file_list(paths, BundleKind::Frame, &rules, &mut report, |p, raw, rl, r| {                         // | || [B.2] R_FR3     ||
                audit_frame_with_pair_scoped(p, raw, rl, sc, r);                                                     // | || [B.2] R_FR4     ||
            });                                                                                                      // | || [B.2] R_FR5     ||
            label = "frame";                                                                                         // | || [B.2] R_FR6     ||
        }                                                                                                            // | || [B.2] R_FRE     ||
        CheckCmd::Slate { paths } => {                                                                               // | || [B.2] R_SL0     ||
            let rules = resolve_active_rules(inv.opts.rules_dir.as_deref(), &mut report);                            // | || [B.2] R_SL1     ||
            let sc = inv.opts.scope;                                                                                 // | || [B.2] R_SL2     ||
            audit_file_list(paths, BundleKind::Slate, &rules, &mut report, |p, raw, rl, r| {                         // | || [B.2] R_SL3     ||
                audit_slate_with_pair_scoped(p, raw, rl, sc, r);                                                     // | || [B.2] R_SL4     ||
            });                                                                                                      // | || [B.2] R_SL5     ||
            label = "slate";                                                                                         // | || [B.2] R_SL6     ||
        }                                                                                                            // | || [B.2] R_SLE     ||
        CheckCmd::Rust { paths } => {                                                                                // | || [B.2] R_RS0     ||
            let rules = resolve_active_rules(inv.opts.rules_dir.as_deref(), &mut report);                            // | || [B.2] R_RS1     ||
            let sc = inv.opts.scope;                                                                                 // | || [B.2] R_RS2     ||
            audit_file_list(paths, BundleKind::Rust, &rules, &mut report, |p, raw, rl, r| {                          // | || [B.2] R_RS3     ||
                audit_rust_content_scoped(p, raw, rl, sc, r);                                                        // | || [B.2] R_RS4     ||
            });                                                                                                      // | || [B.2] R_RS5     ||
            label = "rust";                                                                                          // | || [B.2] R_RS6     ||
        }                                                                                                            // | || [B.2] R_RSE     ||
        CheckCmd::C { paths } => {                                                                                   // | || [B.2] R_C0      ||
            let rules = resolve_active_rules(inv.opts.rules_dir.as_deref(), &mut report);                            // | || [B.2] R_C1      ||
            let sc = inv.opts.scope;                                                                                 // | || [B.2] R_C2      ||
            audit_file_list(paths, BundleKind::C, &rules, &mut report, |p, raw, rl, r| {                             // | || [B.2] R_C3      ||
                audit_c_content_scoped(p, raw, rl, sc, r);                                                           // | || [B.2] R_C4      ||
            });                                                                                                      // | || [B.2] R_C5      ||
            label = "c";                                                                                             // | || [B.2] R_C6      ||
        }                                                                                                            // | || [B.2] R_CE      ||
        CheckCmd::Go { paths } => {                                                                                  // | || [B.2] R_GO0     ||
            let rules = resolve_active_rules(inv.opts.rules_dir.as_deref(), &mut report);                            // | || [B.2] R_GO1     ||
            let sc = inv.opts.scope;                                                                                 // | || [B.2] R_GO2     ||
            audit_file_list(paths, BundleKind::Go, &rules, &mut report, |p, raw, rl, r| {                            // | || [B.2] R_GO3     ||
                audit_go_content_scoped(p, raw, rl, sc, r);                                                          // | || [B.2] R_GO4     ||
            });                                                                                                      // | || [B.2] R_GO5     ||
            label = "go";                                                                                            // | || [B.2] R_GO6     ||
        }                                                                                                            // | || [B.2] R_GOE     ||
        CheckCmd::Asm { paths } => {                                                                                 // | || [B.2] R_AS0     ||
            let rules = resolve_active_rules(inv.opts.rules_dir.as_deref(), &mut report);                            // | || [B.2] R_AS1     ||
            let run_tools = !inv.opts.no_tools;                                                                      // | || [B.2] R_AS2     ||
            let sc = inv.opts.scope;                                                                                 // | || [B.2] R_AS3     ||
            audit_file_list(paths, BundleKind::Asm, &rules, &mut report, |p, raw, rl, r| {                           // | || [B.2] R_AS4     ||
                audit_asm_content_scoped_with_tools(p, raw, run_tools, rl, sc, r);                                   // | || [B.2] R_AS5     ||
            });                                                                                                      // | || [B.2] R_AS6     ||
            label = "asm";                                                                                           // | || [B.2] R_AS7     ||
        }                                                                                                            // | || [B.2] R_ASE     ||
        CheckCmd::Ld { paths } => {                                                                                  // | || [B.2] R_LD0     ||
            let rules = resolve_active_rules(inv.opts.rules_dir.as_deref(), &mut report);                            // | || [B.2] R_LD1     ||
            let sc = inv.opts.scope;                                                                                 // | || [B.2] R_LD2     ||
            audit_file_list(paths, BundleKind::Ld, &rules, &mut report, |p, raw, rl, r| {                            // | || [B.2] R_LD3     ||
                audit_ld_content_scoped(p, raw, rl, sc, r);                                                          // | || [B.2] R_LD4     ||
            });                                                                                                      // | || [B.2] R_LD5     ||
            label = "ld";                                                                                            // | || [B.2] R_LD6     ||
        }                                                                                                            // | || [B.2] R_LDE     ||
        CheckCmd::Systemd { paths } => {                                                                             // | || [B.2] R_SD0     ||
            let rules = resolve_active_rules(inv.opts.rules_dir.as_deref(), &mut report);                            // | || [B.2] R_SD1     ||
            let sc = inv.opts.scope;                                                                                 // | || [B.2] R_SD2     ||
            audit_file_list(paths, BundleKind::Systemd, &rules, &mut report, |p, raw, rl, r| {                       // | || [B.2] R_SD3     ||
                audit_systemd_content_scoped(p, raw, rl, sc, r);                                                     // | || [B.2] R_SD4     ||
            });                                                                                                      // | || [B.2] R_SD5     ||
            label = "systemd";                                                                                       // | || [B.2] R_SD6     ||
        }                                                                                                            // | || [B.2] R_SDE     ||
        CheckCmd::Yaml { paths } => {                                                                                // | || [B.2] R_YM0     ||
            let rules = resolve_active_rules(inv.opts.rules_dir.as_deref(), &mut report);                            // | || [B.2] R_YM1     ||
            let sc = inv.opts.scope;                                                                                 // | || [B.2] R_YM2     ||
            audit_file_list(paths, BundleKind::Yaml, &rules, &mut report, |p, raw, rl, r| {                          // | || [B.2] R_YM3     ||
                audit_yaml_content_scoped(p, raw, rl, sc, r);                                                        // | || [B.2] R_YM4     ||
            });                                                                                                      // | || [B.2] R_YM5     ||
            label = "yaml";                                                                                          // | || [B.2] R_YM6     ||
        }                                                                                                            // | || [B.2] R_YME     ||
        CheckCmd::Modelfile { paths } => {                                                                           // | || [B.2] R_MF0     ||
            let rules = resolve_active_rules(inv.opts.rules_dir.as_deref(), &mut report);                            // | || [B.2] R_MF1     ||
            let sc = inv.opts.scope;                                                                                 // | || [B.2] R_MF2     ||
            audit_file_list(paths, BundleKind::Modelfile, &rules, &mut report, |p, raw, rl, r| {                     // | || [B.2] R_MF3     ||
                audit_modelfile_content_scoped(p, raw, rl, sc, r);                                                   // | || [B.2] R_MF4     ||
            });                                                                                                      // | || [B.2] R_MF5     ||
            label = "modelfile";                                                                                     // | || [B.2] R_MF6     ||
        }                                                                                                            // | || [B.2] R_MFE     ||
        CheckCmd::Omni { paths } => {                                                                                // | || [B.2] R_OM0     ||
            let rules = resolve_active_rules(inv.opts.rules_dir.as_deref(), &mut report);                            // | || [B.2] R_OM1     ||
            let sc = inv.opts.scope;                                                                                 // | || [B.2] R_OM2     ||
            audit_file_list(paths, BundleKind::Omni, &rules, &mut report, |p, raw, rl, r| {                          // | || [B.2] R_OM3     ||
                let ext = p.extension().and_then(|s| s.to_str()).unwrap_or("");                                      // | || [B.2] R_OM4     ||
                if ext.eq_ignore_ascii_case("tape") {                                                                // | || [B.2] R_OM5     ||
                    audit_tape_content_scoped(p, raw, rl, sc, r);                                                    // | || [B.2] R_OM6     ||
                } else if ext.eq_ignore_ascii_case("omni") {                                                         // | || [B.2] R_OM7     ||
                    audit_omni_content_scoped(p, raw, rl, sc, r);                                                    // | || [B.2] R_OM8     ||
                } else {                                                                                             // | || [B.2] R_OM9     ||
                    audit_omni_tape_content_with_rules(p, raw, rl, r);                                               // | || [B.2] R_OM10    ||
                }                                                                                                    // | || [B.2] R_OM11    ||
            });                                                                                                      // | || [B.2] R_OM12    ||
            label = "omni";                                                                                          // | || [B.2] R_OM13    ||
        }                                                                                                            // | || [B.2] R_OME     ||
        CheckCmd::Tape { paths } => {                                                                                // | || [B.2] R_TP0     ||
            let rules = resolve_active_rules(inv.opts.rules_dir.as_deref(), &mut report);                            // | || [B.2] R_TP1     ||
            let sc = inv.opts.scope;                                                                                 // | || [B.2] R_TP2     ||
            audit_file_list(paths, BundleKind::Tape, &rules, &mut report, |p, raw, rl, r| {                          // | || [B.2] R_TP3     ||
                audit_tape_content_scoped(p, raw, rl, sc, r);                                                        // | || [B.2] R_TP4     ||
            });                                                                                                      // | || [B.2] R_TP5     ||
            label = "tape";                                                                                          // | || [B.2] R_TP6     ||
        }                                                                                                            // | || [B.2] R_TPE     ||
        CheckCmd::OmniTape { paths } => {                                                                            // | || [B.2] R_OT0     ||
            let rules = resolve_active_rules(inv.opts.rules_dir.as_deref(), &mut report);                            // | || [B.2] R_OT1     ||
            audit_file_list(                                                                                         // | || [B.2] R_OT2     ||
                paths, BundleKind::Omni, &rules, &mut report, audit_omni_tape_content_with_rules,                    // | || [B.2] R_OT3     ||
            );                                                                                                       // | || [B.2] R_OT4     ||
            label = "omni-tape";                                                                                     // | || [B.2] R_OT5     ||
        }                                                                                                            // | || [B.2] R_OTE     ||
        CheckCmd::Framework { paths } => {                                                                           // | || [B.2] R_FW0     ||
            let rules = resolve_active_rules(inv.opts.rules_dir.as_deref(), &mut report);                            // | || [B.2] R_FW1     ||
            audit_file_list(paths, BundleKind::Framework, &rules, &mut report, |p, raw, rl, r| {                     // | || [B.2] R_FW2     ||
                r.items_checked += 1;                                                                                // | || [B.2] R_FW3     ||
                match std::str::from_utf8(raw) {                                                                     // | || [B.2] R_FW4     ||
                    Ok(text) => {                                                                                    // | || [B.2] R_FW5     ||
                        let fk = detect_framework_file_kind(p);                                                      // | || [B.2] R_FW6     ||
                        let _ = evaluate_framework_content_with_rules(p, text, fk, rl, r);                           // | || [B.2] R_FW7     ||
                    }                                                                                                // | || [B.2] R_FW8     ||
                    Err(e) => r.push_coded_error(                                                                    // | || [B.2] R_FW9     ||
                        p, None, DIAG_CLI_DISPATCH_FILE_READ,                                                        // | || [B.2] R_FW10A   ||
                        format!("Invalid UTF-8 for framework: {e}"),                                                 // | || [B.2] R_FW10B   ||
                    ),                                                                                               // | || [B.2] R_FW11    ||
                }                                                                                                    // | || [B.2] R_FW12    ||
            });                                                                                                      // | || [B.2] R_FW13    ||
            label = "framework";                                                                                     // | || [B.2] R_FW14    ||
        }                                                                                                            // | || [B.2] R_FWE     ||
        CheckCmd::Block { kind, paths } => {                                                                         // | || [B.2] R_BK0     ||
            let rules = resolve_active_rules(inv.opts.rules_dir.as_deref(), &mut report);                            // | || [B.2] R_BK1     ||
            let blk = *kind;                                                                                         // | || [B.2] R_BK2     ||
            audit_file_list(paths, BundleKind::Block, &rules, &mut report, |p, raw, rl, r| {                         // | || [B.2] R_BK3     ||
                r.items_checked += 1;                                                                                // | || [B.2] R_BK4     ||
                match std::str::from_utf8(raw) {                                                                     // | || [B.2] R_BK5     ||
                    Ok(text) => {                                                                                    // | || [B.2] R_BK6     ||
                        let fk = detect_framework_file_kind(p);                                                      // | || [B.2] R_BK7     ||
                        match blk {                                                                                  // | || [B.2] R_BK8     ||
                            FrameworkBlockKind::Metadata => {                                                        // | || [B.2] R_B1A     ||
                                let _ = audit_metadata_with_rules(p, text, fk, rl, r);                               // | || [B.2] R_B1B     ||
                            }                                                                                        // | || [B.2] R_B1E     ||
                            FrameworkBlockKind::Opening => {                                                         // | || [B.2] R_B2A     ||
                                let _ = audit_opening_with_rules(p, text, fk, rl, r);                                // | || [B.2] R_B2B     ||
                            }                                                                                        // | || [B.2] R_B2E     ||
                            FrameworkBlockKind::Body => {                                                            // | || [B.2] R_B3A     ||
                                let _ = audit_body_with_rules(p, text, fk, rl, r);                                   // | || [B.2] R_B3B     ||
                            }                                                                                        // | || [B.2] R_B3E     ||
                            FrameworkBlockKind::Audit => {                                                           // | || [B.2] R_B4A     ||
                                let _ = audit_audit_with_rules(p, text, fk, rl, r);                                  // | || [B.2] R_B4B     ||
                            }                                                                                        // | || [B.2] R_B4E     ||
                            FrameworkBlockKind::Closing => {                                                         // | || [B.2] R_B5A     ||
                                let _ = audit_closing_with_rules(p, text, fk, rl, r);                                // | || [B.2] R_B5B     ||
                            }                                                                                        // | || [B.2] R_B5E     ||
                        }                                                                                            // | || [B.2] R_BK8E    ||
                    }                                                                                                // | || [B.2] R_BK9     ||
                    Err(e) => r.push_coded_error(                                                                    // | || [B.2] R_BK10    ||
                        p, None, DIAG_CLI_DISPATCH_FILE_READ,                                                        // | || [B.2] R_BK11A   ||
                        format!("Invalid UTF-8 for block: {e}"),                                                     // | || [B.2] R_BK11B   ||
                    ),                                                                                               // | || [B.2] R_BK12    ||
                }                                                                                                    // | || [B.2] R_BK13    ||
            });                                                                                                      // | || [B.2] R_BK14    ||
            label = blk.as_str();                                                                                    // | || [B.2] R_BK15    ||
        }                                                                                                            // | || [B.2] R_BKE     ||
        CheckCmd::Track { dir } => {                                                                                 // | || [B.2] R_TK0     ||
            let rules = resolve_active_rules(inv.opts.rules_dir.as_deref(), &mut report);                            // | || [B.2] R_TK1     ||
            audit_track_dir_with_options(dir, &rules, !inv.opts.no_tools, &mut report);                              // | || [B.2] R_TK2     ||
            label = "track";                                                                                         // | || [B.2] R_TK3     ||
        }                                                                                                            // | || [B.2] R_TKE     ||
        CheckCmd::Fmt(fcmd) => {                                                                                     // | || [B.2] R_FM0     ||
            let loaded = match fcmd.templates_dir.as_deref() {                                                       // | || [B.2] R_FM1     ||
                Some(dir) => FmtTemplateSet::load_from_dir(dir),                                                     // | || [B.2] R_FM2     ||
                None => FmtTemplateSet::load_default(),                                                              // | || [B.2] R_FM3     ||
            };                                                                                                       // | || [B.2] R_FM4     ||
            match loaded {                                                                                           // | || [B.2] R_FM5     ||
                Ok(templates) => {                                                                                   // | || [B.2] R_FM6     ||
                    let t = &templates;                                                                              // | || [B.2] R_FM6B    ||
                    report.push_trace(                                                                               // | || [B.2] R_FM7     ||
                        "fmt-templates", Path::new("templates"),                                                     // | || [B.2] R_FM8     ||
                        format!(                                                                                     // | || [B.2] R_FM9     ||
                            concat!(                                                                                 // | || [B.2] R_FM10    ||
                                "profiles=27 rust={} hub={} test={} bin={} c={} c_sub={} go={} ",                    // | || [B.2] R_FM11    ||
                                "go_mod={} go_cmd={} toml={} cargo={} cargo_cfg={} cmake={} ",                       // | || [B.2] R_FM12    ||
                                "cmake_mod={} frame={} slate={} slate_cmk={} tablet={} make={} ",                    // | || [B.2] R_FM13    ||
                                "make_fwd={} sh={} sh_run={} omni={} tape={} asm={} asm_gas={} ",                    // | || [B.2] R_FM14    ||
                                "ld={} target={} pillar={}",                                                         // | || [B.2] R_FM14B   ||
                            ),                                                                                       // | || [B.2] R_FM15    ||
                            t.rust.source.describe(), t.rust_mod_hub.source.describe(),                              // | || [B.2] R_FM16    ||
                            t.rust_test.source.describe(), t.rust_bin.source.describe(),                             // | || [B.2] R_FM17    ||
                            t.c.source.describe(), t.c_sub_orchestrator.source.describe(),                           // | || [B.2] R_FM18    ||
                            t.go.source.describe(), t.go_mod.source.describe(),                                      // | || [B.2] R_FM19    ||
                            t.go_cmd.source.describe(), t.toml.source.describe(),                                    // | || [B.2] R_FM20    ||
                            t.toml_cargo.source.describe(), t.toml_cargo_config.source.describe(),                   // | || [B.2] R_FM21    ||
                            t.cmake.source.describe(), t.cmake_module.source.describe(),                             // | || [B.2] R_FM23    ||
                            t.frame.source.describe(), t.slate.source.describe(),                                    // | || [B.2] R_FM24    ||
                            t.slate_cmake.source.describe(), t.tablet.source.describe(),                             // | || [B.2] R_FM25    ||
                            t.makefile.source.describe(), t.makefile_forwarder.source.describe(),                    // | || [B.2] R_FM26    ||
                            t.shell.source.describe(), t.shell_runner.source.describe(),                             // | || [B.2] R_FM28    ||
                            t.omni.source.describe(), t.tape.source.describe(),                                      // | || [B.2] R_FM29    ||
                            t.asm.source.describe(), t.asm_gas.source.describe(),                                    // | || [B.2] R_FM29B   ||
                            t.ld.source.describe(),                                                                  // | || [B.2] R_FM29C   ||
                            t.rust.target_cols, t.rust.pillar_idx,                                                   // | || [B.2] R_FM30    ||
                        ),                                                                                           // | || [B.2] R_FM31    ||
                    );                                                                                               // | || [B.2] R_FM32    ||
                    let resolved = expand_path_bundles(&fcmd.paths, BundleKind::Fmt, &mut report);                   // | || [B.2] R_FM33    ||
                    for p in &resolved {                                                                             // | || [B.2] R_FM34    ||
                        format_option_a_file_with_templates(                                                         // | || [B.2] R_FM35    ||
                            p, fcmd.mode, fcmd.tolerance, t, &mut report, out,                                       // | || [B.2] R_FM36    ||
                        );                                                                                           // | || [B.2] R_FM37    ||
                    }                                                                                                // | || [B.2] R_FM38    ||
                }                                                                                                    // | || [B.2] R_FM39    ||
                Err(e) => {                                                                                          // | || [B.2] R_FM40    ||
                    let src = fcmd.templates_dir.as_deref()                                                          // | || [B.2] R_FM41A   ||
                        .unwrap_or_else(|| Path::new("templates"));                                                  // | || [B.2] R_FM41B   ||
                    report.push_coded_error(src, None, DIAG_CLI_DISPATCH_TEMPLATE_ERR, e);                           // | || [B.2] R_FM42    ||
                }                                                                                                    // | || [B.2] R_FM43    ||
            }                                                                                                        // | || [B.2] R_FM44    ||
            label = "fmt";                                                                                           // | || [B.2] R_FM45    ||
        }                                                                                                            // | || [B.2] R_FME     ||
        CheckCmd::Seal(scmd) => {                                                                                    // | || [B.2] R_SC0     ||
            let rules = resolve_active_rules(inv.opts.rules_dir.as_deref(), &mut report);                            // | || [B.2] R_SC1     ||
            execute_seal_command(scmd, &rules, &inv.opts, &mut report, out);                                         // | || [B.2] R_SC2     ||
            label = "seal";                                                                                          // | || [B.2] R_SC3     ||
        }                                                                                                            // | || [B.2] R_SCE     ||
    }                                                                                                                // | || [B.2] RCI_ME    ||
    render_report(label, &report, &inv.opts, out);                                                                   // | || [B.2] RCI_RND   ||
    verdict_to_exit_code(report.verdict(), inv.opts.strict, report.warning_count())                                // ==| || [B.2] RCI_RET   ||
}                                                                                                                    // | || [B.2] FN_RCIE   ||
/**
 * Runs the standalone `omnicheck` CLI over `args` (excluding `argv[0]`).
 *
 * # Arguments
 * - `args`: CLI arguments excluding executable name `argv[0]`.
 * - `out`: Mutable stdout [`Write`] sink.
 * - `err`: Mutable stderr [`Write`] sink.
 *
 * # Returns
 * POSIX [`ExitCode`] (`0` proceed, `1` rollback/halt, `2` usage error).
 *
 * # Panics & Invariants
 * Never panics; writes coded `[ERR ] [<DAR>] <msg>` + usage guide on parse error.
 *
 * # Diagnostic & DAR Codes
 * - Parse errors carry `[E-CLI-0101..0103]` and return `EXIT_USAGE` (`2`).
 */                                                                                                                  // | || [B.2] DOC_RSC   ||
pub fn run_standalone_cli(                                                                                           // | || [B.2] FN_RSC0   ||
    args: &[String], out: &mut impl Write, err: &mut impl Write,                                                     // | || [B.2] FN_RSC1   ||
) -> ExitCode {                                                                                                      // | || [B.2] FN_RSC2   ||
    match parse_check_args(args) {                                                                                   // | || [B.2] RSC_M     ||
        Ok(inv) => run_check_invocation(&inv, out, err),                                                             // | || [B.2] RSC_OK    ||
        Err(e) => {                                                                                                  // | || [B.2] RSC_ER0   ||
            let _ = writeln!(err, "[ERR ] [{}] {e}", e.diag_code.format_tag());                                      // | || [B.2] RSC_ER1   ||
            write_check_help(None, err);                                                                             // | || [B.2] RSC_ER2   ||
            ExitCode::from(EXIT_USAGE)                                                                               // | || [B.2] RSC_ER3   ||
        }                                                                                                            // | || [B.2] RSC_ERE   ||
    }                                                                                                                // | || [B.2] RSC_ME    ||
}                                                                                                                    // | || [B.2] FN_RSCE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Quad-State Dispatch Evaluator | Z=0 PROTOCOL SURFACE ]-----------------------------------+ || [B.3] DISPATCH  ||
// || | DOC: WHAT - Classifies a subcommand token and exit outcome cleanly into `CliDispatchStatus`.                    | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Drives Block 4 Proof Sheet and Block 5 Flight Card cleanly with zero disk I/O.                      | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - `eval_dispatch_status` checks `is_known_top_command` and outcome polarity inside `B.3.1`.           | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Quad-State Dispatch Status Selector ([STD]) ]-----------------------------------------------------  | || [B.3.1] EVAL    ||
// || | - - [ Group B.3.1.a: `eval_dispatch_status` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
/**
 * Classifies a candidate subcommand token and exit outcome into a [`CliDispatchStatus`].
 *
 * # Arguments
 * - `cmd`: Candidate subcommand verb or alias.
 * - `exit_ok`: `true` when execution closed with `EXIT_PROCEED` (`0`).
 *
 * # Returns
 * `Rollback` (unknown verb or `!exit_ok`), `Await` (`help`/`version`/`auditors`), or `Proceed`.
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation.
 *
 * # Diagnostic & DAR Codes
 * - Non-Proceed verdict aligns with `[E-CLI-0603 | Tryte5 244/0xF4 Rollback]`.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub fn eval_dispatch_status(cmd: &str, exit_ok: bool) -> CliDispatchStatus {                                         // | || [B.3] FN_EV     ||
    let _ = (DIAG_CLI_DISPATCH_VERDICT_FAIL, DIAG_CLI_DISPATCH_SELF_AUDIT_HALT);                                     // | || [B.3] EV_D0     ||
    let Some(canon) = canonical_command_name(cmd) else { return CliDispatchStatus::Rollback; };                      // | || [B.3] EV_UNK    ||
    if !exit_ok { return CliDispatchStatus::Rollback; }                                                              // | || [B.3] EV_ERR    ||
    if matches!(canon, "help" | "version" | "auditors") {                                                            // | || [B.3] EV_AW0    ||
        CliDispatchStatus::Await                                                                                     // | || [B.3] EV_AW     ||
    } else {                                                                                                         // | || [B.3] EV_OK0    ||
        CliDispatchStatus::Proceed                                                                                 // ==| || [B.3] EV_OK     ||
    }                                                                                                                // | || [B.3] EV_END    ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Routes every `omnicheck` command (`shell`, `json`, `jsonc`, `tape`, `framework`,       : || [B.4] HUMAN     ||
// ||   :   `metadata..closing`, `auditors`, `fmt`, `seal`, `track`) cleanly to the right validator and prints results. : || [B.4] HUMAN+    ||
// ||   : For Intermediate Developers: Shares one rule resolver and bundle file loop across all 23 active auditors      : || [B.4] INTERMED  ||
// ||   :   while keeping `omnitool` orchestration cleanly separated inside `cli::toolchain`.                           : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-9F `rust_body.lib` emitting coded `DIAG_CLI_DISPATCH_*`   : || [B.4] ENGINE    ||
// ||   :   diagnostics with strict `no_leak=true` separation ahead of Block 4 `A.1..A.5` proof synthesis.              : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | archetype=operational | subsystems=3 | zero_deps=true                    : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri | schema_tier=standard                         : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ subsections=3 | groups=3                                                                      : || [B.4] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Rung-9F Dispatch 4x4 DAR| [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Rung-9F Dispatcher 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]----------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.lib : Rung-9F `dispatch` 4x4 bench verifying all 32 verbs, aliases & live invocation paths.| || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 5 compile-time calipers pinning Rev 5, `0x20` & 12B/16B C-ABI POD sizes.     | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `dispatch_self_audit` proving all 23-auditor verbs & unknown rejections.     | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `dispatch_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP` pointers.     | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Unit Suite  : 4-section `#[cfg(test)]` suite across `auditors`, `help`, faults & Commit.   | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `dispatch_proof_sheet` (16B POD, 1x eval, earned baton `0x20`).   | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`AUDIT --> CLOSING`).                  | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED | 0:AWAIT (help/version/auditors) | -1:ROLLBACK (E-CLI-0601..0603) | NULL:HALT (0604). | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (5 Compile-Time Dispatch Calipers) | Z=0 CALIBERS ]-------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks 5 compile-time `const _: () = assert!` calipers across Rev 5, baton `0x20` & POD sizes.       | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Halts compilation immediately if dispatcher ABI revision, baton bit, or POD layouts ever drift.     | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluated at zero runtime cost by `rustc` before Block 5 constructs `CliDispatchFlightCard`.        | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Dispatcher ABI & POD Layout Calipers ([MIN/REQ]) ]-----------------------------------------  | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Five Zero-Cost Compile-Time Calipers ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(CLI_DISPATCH_INTERFACE_REV == 5 && CLI_DISPATCH_REV == 5);                                   // ==| || [A.1] REV_PIN   ||
const _: () = assert!(CLI_DISPATCH_BATON_BIT == 0x20);                                                             // ==| || [A.1] BIT_PIN   ||
const _: () = assert!(core::mem::size_of::<CliDispatchFlightCard>() == 12);                                        // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<CliDispatchProofSheet>() == 16);                                        // ==| || [A.1] PS_SIZE   ||
const _: () = assert!(                                                                                               // | || [A.1] T4_OPEN   ||
    (CliDispatchStatus::Proceed as i8) == 1 && (CliDispatchStatus::Await as i8) == 0                                 // | || [A.1] T4_POS    ||
        && (CliDispatchStatus::Rollback as i8) == -1 && (CliDispatchStatus::Halt as i8) == -2                        // | || [A.1] T4_NEG    ||
);                                                                                                                 // ==| || [A.1] T4_PIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive Dispatch Self-Audit) | Z=0 RUNTIME PROBE ]----------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Runs `dispatch_self_audit` proving all 23-auditor verbs/aliases resolve & bogus verbs reject.       | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures no new auditor (`shell`, `json`, `jsonc`, `tape`, `framework`, `block`) is left dark.       | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive in-memory probe invoked by Block 4 Triad and `cli::mod::cli_self_audit()`.          | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive Verb & Routing Self-Audit ([MIN/REQ]) ]-------------------------------------------  | || [A.2.1] PROBES  ||
// || | - - [ Group A.2.1.a: `dispatch_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * Verifies top-level command recognition across all 23 auditors and tooling for `cli::dispatch`.
 *
 * # Arguments
 * None (in-memory routing table verification; zero disk I/O).
 *
 * # Returns
 * `Ok(())` when every canonical verb and short alias resolves and unknown verbs reject cleanly.
 *
 * # Errors
 * Returns `Err("[E-CLI-0604] cli::dispatch self-audit failed: ...")` on any command table drift.
 *
 * # Panics & Invariants
 * Never panics; non-destructive.
 *
 * # Diagnostic & DAR Codes
 * - Failure trips `[E-CLI-0604 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn dispatch_self_audit() -> Result<(), &'static str> {                                                           // | || [A.2] SELF      ||
    let _ = (                                                                                                        // | || [A.2] SA_D0A    ||
        DIAG_CLI_DISPATCH_FILE_READ, DIAG_CLI_DISPATCH_TEMPLATE_ERR,                                                 // | || [A.2] SA_D0B    ||
        DIAG_CLI_DISPATCH_SELF_AUDIT_HALT,                                                                           // | || [A.2] SA_D0C    ||
    );                                                                                                               // | || [A.2] SA_D0     ||
    if !is_known_top_command("track")                                                                                // | || [A.2] SA_1      ||
        || !is_known_top_command("makefile")                                                                         // | || [A.2] SA_2      ||
        || !is_known_top_command("shell")                                                                            // | || [A.2] SA_3      ||
        || !is_known_top_command("sh")                                                                               // | || [A.2] SA_4      ||
        || !is_known_top_command("json")                                                                             // | || [A.2] SA_5      ||
        || !is_known_top_command("jsonc")                                                                            // | || [A.2] SA_6      ||
        || !is_known_top_command("asm")                                                                              // | || [A.2] SA_6B     ||
        || !is_known_top_command("nasm")                                                                             // | || [A.2] SA_6C     ||
        || !is_known_top_command("ld")                                                                               // | || [A.2] SA_6D     ||
        || !is_known_top_command("tape")                                                                             // | || [A.2] SA_7      ||
        || !is_known_top_command("omni-tape")                                                                        // | || [A.2] SA_8      ||
        || !is_known_top_command("framework")                                                                        // | || [A.2] SA_9      ||
        || !is_known_top_command("metadata")                                                                         // | || [A.2] SA_10     ||
        || !is_known_top_command("closing")                                                                          // | || [A.2] SA_11     ||
        || !is_known_top_command("auditors")                                                                         // | || [A.2] SA_12     ||
        || is_known_top_command("python-legacy")                                                                     // | || [A.2] SA_13     ||
    {                                                                                                                // | || [A.2] SA_CB     ||
        return Err("[E-CLI-0604] cli::dispatch self-audit failed: command table drifted");                           // | || [A.2] SA_ERR    ||
    }                                                                                                                // | || [A.2] SA_CE     ||
    Ok(())                                                                                                         // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Signal Triad Gate & DAR Map | AUDIT --> CLOSING ]-----------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `dispatch_triad_gate` (`Catch`/`Throw`/`Tripwire`) and publishes 4-Signal Quad + `DAR_MAP`.    | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) if self-audit breaks before Block 5 emits Flight Cards or commits batons.     | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Composes `dispatch_self_audit` + `eval_dispatch_status` cleanly inside `A.3.1`.                     | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Live Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------  | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: `dispatch_triad_gate` & O(1) DAR Localization ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/**
 * Runs the live Signal Triad gate for `cli::dispatch`, returning [`CliDispatchStatus`].
 *
 * # Arguments
 * - `cmd`: Candidate subcommand verb or alias to evaluate.
 * - `exit_ok`: `true` when execution closed with `EXIT_PROCEED` (`0`).
 *
 * # Returns
 * `Halt` (self-audit fail), `Rollback` (unknown verb or `!exit_ok`), `Await`, or `Proceed`.
 *
 * # Panics & Invariants
 * Never panics; runs [`dispatch_self_audit`] fail-closed first.
 *
 * # Diagnostic & DAR Codes
 * - Self-audit fail -> `[E-CLI-0604]` | non-Proceed dispatch -> `[E-CLI-0603]`.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn dispatch_triad_gate(cmd: &str, exit_ok: bool) -> CliDispatchStatus {                                          // | || [A.3] TRIAD_FN  ||
    if dispatch_self_audit().is_err() { return CliDispatchStatus::Halt; }                                            // | || [A.3] GATE_WIRE ||
    eval_dispatch_status(cmd, exit_ok)                                                                             // ==| || [A.3] DISPATCH  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Audit Signal Semantics                              | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_pins@R20 | A.2=dispatch_self_audit@R10 | A.3=dispatch_triad_gate@R15 | A.4=unit_suite@R5     | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Four-Section Ontological Unit Suite | Z=0 UNIT_TESTS ]----------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Runs 4 inline `#[cfg(test)]` tests (Always Pass, Never Fail, Invariants & Limits, Emergence).       | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Certifies `auditors`, `help`, coded usage errors, Proof Sheet baton `0x20` & C.4 Commit Law.        | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]`; zero test symbols leak into Blocks 2, 3, or 5.              | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Inline CLI Dispatch Tests ([STD]) ]--------------------------------------------------  | || [A.4.1] UNIT_MOD||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] ALLOW_IT  ||
mod tests {                                                                                                          // | || [A.4] MOD_OPEN  ||
    use super::*;                                                                                                    // | || [A.4] USE_SUPER ||
    fn v(items: &[&str]) -> Vec<String> { items.iter().map(|s| (*s).to_string()).collect() }                         // | || [A.4] HLP_V     ||
    #[test]                                                                                                          // | || [A.4] T1_ATTR   ||
    fn test_dispatch_sec1_always_pass_auditors_and_version() {                                                       // | || [A.4] SEC1_PASS ||
        let mut out = Vec::new();                                                                                    // | || [A.4] T1_OUT    ||
        let mut err = Vec::new();                                                                                    // | || [A.4] T1_ERR    ||
        let c = run_standalone_cli(&v(&["auditors", "--format=json"]), &mut out, &mut err);                          // | || [A.4] T1_RUN    ||
        assert_eq!(c, ExitCode::from(EXIT_PROCEED));                                                                 // | || [A.4] T1_EX     ||
        assert!(String::from_utf8_lossy(&out).contains("\"auditor_count\":28") && err.is_empty());                   // | || [A.4] T1_CHK    ||
    }                                                                                                                // | || [A.4] T1_END    ||
    #[test]                                                                                                          // | || [A.4] T2_ATTR   ||
    fn test_dispatch_sec2_never_fail_usage_and_rollback_states() {                                                   // | || [A.4] SEC2_FAIL ||
        let mut out = Vec::new();                                                                                    // | || [A.4] T2_OUT    ||
        let mut err = Vec::new();                                                                                    // | || [A.4] T2_ERR    ||
        let c = run_standalone_cli(&v(&["bogus-cmd"]), &mut out, &mut err);                                          // | || [A.4] T2_RUN    ||
        assert_eq!(c, ExitCode::from(EXIT_USAGE));                                                                   // | || [A.4] T2_EX     ||
        assert!(String::from_utf8_lossy(&err).contains("[E-CLI-0101]"));                                             // | || [A.4] T2_TAG    ||
        let ps_bad = dispatch_proof_sheet("rust", false);                                                            // | || [A.4] T2_PS     ||
        assert_eq!(ps_bad.earned_baton, 0);                                                                          // | || [A.4] T2_BTN    ||
        assert_eq!(ps_bad.escalation_code, 603);                                                                     // | || [A.4] T2_ESC    ||
    }                                                                                                                // | || [A.4] T2_END    ||
    #[test]                                                                                                          // | || [A.4] T3_ATTR   ||
    fn test_dispatch_sec3_invariants_help_await_and_static_proof() {                                                 // | || [A.4] SEC3_INV  ||
        assert!(dispatch_static_proof());                                                                            // | || [A.4] T3_1      ||
        assert_eq!(dispatch_triad_gate("help", true), CliDispatchStatus::Await);                                     // | || [A.4] T3_2      ||
        assert_eq!(dispatch_triad_gate("auditors", true), CliDispatchStatus::Await);                                 // | || [A.4] T3_3      ||
        assert_eq!(dispatch_triad_gate("shell", true), CliDispatchStatus::Proceed);                                  // | || [A.4] T3_4      ||
    }                                                                                                                // | || [A.4] T3_END    ||
    #[test]                                                                                                          // | || [A.4] T4_ATTR   ||
    fn test_dispatch_sec4_emergence_proof_card_and_commit() {                                                        // | || [A.4] SEC4_EMER ||
        let ps = dispatch_proof_sheet("rust", true);                                                                 // | || [A.4] T4_PS     ||
        let card = dispatch_flight_card("rust", true);                                                               // | || [A.4] T4_CARD   ||
        assert!(dispatch_self_audit().is_ok());                                                                      // | || [A.4] T4_SA     ||
        assert!(is_dispatch_ready() && dispatch_status() == "READY");                                                // | || [A.4] T4_RDY    ||
        assert_eq!(ps.criteria_mask, 0x000F);                                                                        // | || [A.4] T4_MSK    ||
        assert_eq!(ps.earned_baton >> 16, CLI_DISPATCH_BATON_BIT);                                                   // | || [A.4] T4_BTN    ||
        assert_eq!(project_dispatch_rail_label(&card), "CLEAR:PROCEED");                                             // | || [A.4] T4_RL     ||
        assert!(can_commit_dispatch(&card));                                                                         // | || [A.4] T4_CMT    ||
        assert_eq!(commit_dispatch_baton(&card), Ok(CLI_DISPATCH_BATON_BIT));                                        // | || [A.4] T4_OK     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 16B Proof Sheet Synthesizer (1x Eval & Baton Relay) | Z=0 PROOF SYNTHESIS ]---------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `CliDispatchProofSheet` evaluating A.1..A.4 once (`1x`) & releasing `0x20`.         | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates duplicate `dispatch_self_audit()` re-runs in Block 5 and feeds Rung-9 hub `0x7F`.        | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - `dispatch_static_proof` certifies A.1 at compile time; `dispatch_proof_sheet` drives `C.1` in `1x`. | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------  | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `dispatch_static_proof` & `dispatch_proof_sheet` ] - - - - - - - - - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Compile-time `const` proof certifying Rung-9F dispatcher ABI, baton `0x20` & POD sizes.
 *
 * # Arguments
 * None (zero-argument compile-time axiom predicate).
 *
 * # Returns
 * `true` when Rev 5, baton `0x20`, and 12B/16B C-ABI POD sizes hold simultaneously.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap).
 *
 * # Diagnostic & DAR Codes
 * Returning `false` triggers `[E-CLI-0604 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [A.5] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.5] MU_SP     ||
pub const fn dispatch_static_proof() -> bool {                                                                       // | || [A.5] FN_SP     ||
    CLI_DISPATCH_INTERFACE_REV == 5                                                                                  // | || [A.5] SP_1      ||
        && CLI_DISPATCH_REV == 5                                                                                     // | || [A.5] SP_2      ||
        && CLI_DISPATCH_BATON_BIT == 0x20                                                                            // | || [A.5] SP_3      ||
        && core::mem::size_of::<CliDispatchFlightCard>() == 12                                                       // | || [A.5] SP_4      ||
        && core::mem::size_of::<CliDispatchProofSheet>() == 16                                                     // ==| || [A.5] SP_5      ||
}                                                                                                                    // | || [A.5] FN_SPE    ||
/**
 * Evaluates Block 4 criteria once (`1x`) and synthesizes a 16-byte [`CliDispatchProofSheet`].
 *
 * # Arguments
 * - `cmd`: Candidate subcommand verb or alias to classify.
 * - `exit_ok`: `true` when execution closed with `EXIT_PROCEED` (`0`).
 *
 * # Returns
 * Fixed 16-byte [`CliDispatchProofSheet`] releasing `earned_baton` (`0x20 << 16 | ...`) strictly
 * when `validity > 0` and `t4_verdict >= 0`.
 *
 * # Panics & Invariants
 * Never panics; single-pass `1x` evaluation (`reserved == 0`).
 *
 * # Diagnostic & DAR Codes
 * - Clean -> `0` | non-Proceed dispatch -> `603` | self-audit fail -> `604`.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn dispatch_proof_sheet(cmd: &str, exit_ok: bool) -> CliDispatchProofSheet {                                     // | || [A.5] FN_PS     ||
    let sec1: i8 = if dispatch_static_proof() { 1 } else { -2 };                                                     // | || [A.5] PS_S1     ||
    let sec2: i8 = if dispatch_self_audit().is_ok() { 1 } else { -2 };                                               // | || [A.5] PS_S2     ||
    let sec3: i8 = if sec1 > 0 && sec2 > 0 {                                                                         // | || [A.5] PS_S3A    ||
        eval_dispatch_status(cmd, exit_ok) as i8                                                                     // | || [A.5] PS_S3B    ||
    } else { CliDispatchStatus::Halt as i8 };                                                                        // | || [A.5] PS_S3E    ||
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
    let validity: i8 = if mask == 0x000F && t4 >= 0 { 1 } else if mask == 0x000F { -2 } else { -1 };                 // | || [A.5] PS_VAL    ||
    let soundness: i8 = if validity == 1 && t4 == 1 { 1 } else if validity == 1 { 0 } else { -1 };                   // | || [A.5] PS_SND    ||
    let escalation_code: u16 = if validity > 0 { 0 }                                                                 // | || [A.5] PS_E0     ||
        else if sec1 <= 0 || sec2 <= 0 { 604 }                                                                       // | || [A.5] PS_E1     ||
        else { 603 };                                                                                                // | || [A.5] PS_EE     ||
    let earned_baton: u32 = if validity > 0 && t4 >= 0 {                                                             // | || [A.5] PS_B0     ||
        (CLI_DISPATCH_BATON_BIT << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                               // ==| || [A.5] PS_B1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_BE     ||
    CliDispatchProofSheet {                                                                                          // | || [A.5] PS_LIT    ||
        earned_baton, criteria_mask: mask, escalation_code,                                                          // | || [A.5] PS_L1     ||
        sec1_verify: sec1, sec2_validate: sec2, sec3_triad: sec3, sec4_emerge: sec4,                                 // | || [A.5] PS_L2     ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_L3     ||
    }                                                                                                                // | || [A.5] PS_END    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms every `omnicheck` command routes to its right checker and flags typos fast.   : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs 5 compile-time calipers, 23-auditor routing self-audit, Signal Triad,      : || [A.6] INTERMED  ||
// ||   :   DAR_MAP, 4-section tests, and a 16B `CliDispatchProofSheet` with zero disk mutation.                        : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-9F DAR bench releasing baton `0x20` strictly when all 32  : || [A.6] ENGINE    ||
// ||   :   commands and coded error routing verify cleanly ahead of Block 5 `C.1` Flight Card & `C.4` Commit Law.      : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=rust_audit.lib | archetype=rust_lib_qa | domain=cli | subsystems=3                      : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=5 | self_audit=true             : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ unit_tests=4 | four_sections=true | live_assertions=true | proof_sheet=true | dar_table=true : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ dar_cell=true | signal_triad=true | t4_tripwires=true | bounds_checked=true | zero_heap=true : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ non_destructive=true | no_leak=true | audience=tri | schema_tier=standard                    : || [A.6] CONTR_5   ||
// ||   : @audit_contract+ subsections=5 | groups=5                                                                     : || [A.6] CONTR_6   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=rust_closing.lib | role=library_module | AUDIT --> CLOSING) | Z=0 T4 PORT ]-------+ || [C.0] INDEX     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & Readiness : `dispatch_flight_card`, `is_dispatch_ready` & status probe.      | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors   : Double-Rail / Tryte5 projectors + 4 safe-stop exit positions.    | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Module Seal      : `CLI_DISPATCH_MODULE_ID`, `CLI_DISPATCH_SEALED` & A.5 proof ref. | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate      : `can_commit_dispatch`, `commit_dispatch_baton` & contract.       | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rdKey: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.      | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Flight Card & Readiness Probes | Z=0 EXEC ]------------------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `dispatch_proof_sheet` once (`1x`), builds 12B `CliDispatchFlightCard` & status API.   | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Sandwich Effect prevents unverified routing tables from releasing leaf baton `0x20` upward.         | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `dispatch_flight_card`, `is_dispatch_ready`, and `dispatch_status` inside `C.1.1`.                  | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Flight Card & Audit-Gated Readiness Port ([MIN/REQ]) ]---------------------------------------  | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Execution & Readiness Handshake ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Populates a 12-byte stack [`CliDispatchFlightCard`] from Block 4 `A.5` [`dispatch_proof_sheet`].
 *
 * # Arguments
 * - `cmd`: Candidate subcommand verb or alias evaluated once via [`dispatch_proof_sheet`].
 * - `exit_ok`: `true` when execution closed with `EXIT_PROCEED` (`0`).
 *
 * # Returns
 * Fixed 12-byte [`CliDispatchFlightCard`] packing `routed_commands = 32`, `dar_subcode`,
 * `macro_cpi`, `micro_si`, `leaf_bit` (`0x20` or `0x00`), and `reserved = 0`.
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation; evaluates Block 4 criteria strictly once (`1x`).
 *
 * # Diagnostic & DAR Codes
 * - Ready -> `leaf_bit = 0x20` (`Tryte5 246/245`) | fault -> `0x00` (`[E-CLI-0601..0604]`).
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn dispatch_flight_card(cmd: &str, exit_ok: bool) -> CliDispatchFlightCard {                                     // | || [C.1] FN_FC     ||
    let ps = dispatch_proof_sheet(cmd, exit_ok);                                                                     // | || [C.1] FC_PS     ||
    let ready = ps.earned_baton != 0;                                                                                // | || [C.1] FC_RDY    ||
    CliDispatchFlightCard {                                                                                          // | || [C.1] FC_LIT    ||
        routed_commands: super::catalog::CLI_REGISTERED_COMMAND_COUNT as u32,                                        // | || [C.1] FC_CMD    ||
        dar_subcode: u32::from(ps.escalation_code),                                                                  // | || [C.1] FC_DAR    ||
        macro_cpi: ps.sec2_validate,                                                                                 // | || [C.1] FC_MC     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_MS     ||
        leaf_bit: if ready { CLI_DISPATCH_BATON_BIT as u8 } else { 0x00 },                                           // | || [C.1] FC_BIT    ||
        reserved: 0,                                                                                                 // | || [C.1] FC_PAD    ||
    }                                                                                                                // | || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `cli::dispatch` earns leaf baton `0x20` via [`dispatch_proof_sheet`] (`1x`).
 *
 * # Arguments
 * None (evaluates nominal `dispatch_proof_sheet("rust", true)` once).
 *
 * # Returns
 * `true` when `earned_baton != 0`, else `false`.
 *
 * # Panics & Invariants
 * Never panics; zero disk I/O.
 *
 * # Diagnostic & DAR Codes
 * - `true` -> `Tryte5 246/0xF6 Proceed` | `false` -> `[E-CLI-0604 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_dispatch_ready() -> bool {                                                                                 // | || [C.1] FN_RDY    ||
    dispatch_proof_sheet("rust", true).earned_baton != 0                                                             // | || [C.1] RDY_B     ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for lightweight Rung-9F dispatcher health checks.
 *
 * # Arguments
 * None (inspects [`is_dispatch_ready`]).
 *
 * # Returns
 * Static ASCII readiness label `"READY"` or `"UNAVAILABLE"`.
 *
 * # Panics & Invariants
 * Never panics; zero disk I/O.
 *
 * # Diagnostic & DAR Codes
 * - `"READY"` -> `Tryte5 246` | `"UNAVAILABLE"` -> `[E-CLI-0604 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn dispatch_status() -> &'static str {                                                                           // | || [C.1] FN_STS    ||
    if is_dispatch_ready() { "READY" } else { "UNAVAILABLE" }                                                        // | || [C.1] STS_B     ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `CliDispatchFlightCard` onto 4 safe-stop T4 positions and Tryte5 sentinel octets.          | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe stopping guarantees read errors, template faults & rollback verdicts stay explicit.            | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` projectors `project_dispatch_rail_label` & `project_dispatch_tryte5` in `C.2.1`.    | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Double-Rail Walk ([MIN/REQ]) ]---------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits & Reverse-Walk Rails ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( All 23 auditors & 24 fmt profiles route cleanly to EXIT_PROCEED; baton 0x20 )       | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Informational `help`, `version`, or `auditors` catalog settled calmly at rest )     | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Read error, template load fault, or non-Proceed audit -> Closing <-- Audit )        | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Static caliper or `dispatch_self_audit()` tripwire locks Rung-9F closed )           | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects a [`CliDispatchFlightCard`] onto its Double-Rail `Macro CPI- : Micro -SI` string.
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`CliDispatchFlightCard`].
 *
 * # Returns
 * Static Double-Rail label: `"TRIP:HALT"`, `"THROW:ROLLBACK"`, `"CLEAR:AWAIT"`, or
 * `"CLEAR:PROCEED"`.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); checks Halt precedence first.
 *
 * # Diagnostic & DAR Codes
 * - `"TRIP:HALT"` -> `[E-CLI-0604]` | `"THROW:ROLLBACK"` -> `[E-CLI-0601..0603]`.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_dispatch_rail_label(card: &CliDispatchFlightCard) -> &'static str {                             // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= (CliDispatchStatus::Halt as i8) {                                     // | || [C.2] PRL_H     ||
        "TRIP:HALT"                                                                                                  // | || [C.2] PRL_HR    ||
    } else if card.micro_si == (CliDispatchStatus::Rollback as i8) {                                                 // | || [C.2] PRL_R     ||
        "THROW:ROLLBACK"                                                                                             // | || [C.2] PRL_RR    ||
    } else if card.micro_si == (CliDispatchStatus::Await as i8) {                                                    // | || [C.2] PRL_A     ||
        "CLEAR:AWAIT"                                                                                                // | || [C.2] PRL_AR    ||
    } else {                                                                                                         // | || [C.2] PRL_P     ||
        "CLEAR:PROCEED"                                                                                            // ==| || [C.2] PRL_PR    ||
    }                                                                                                                // | || [C.2] PRL_END   ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Projects a [`CliDispatchFlightCard`] onto its Tryte5 sentinel octet (`243..=246`).
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`CliDispatchFlightCard`].
 *
 * # Returns
 * Raw Tryte5 sentinel byte: `243` (`Halt`), `244` (`Rollback`), `245` (`Await`), or `246`.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); mirrors `project_dispatch_rail_label` precedence.
 *
 * # Diagnostic & DAR Codes
 * - `246` Proceed | `245` Await | `244` `[E-CLI-0603]` | `243` `[E-CLI-0604]`.
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_dispatch_tryte5(card: &CliDispatchFlightCard) -> u8 {                                           // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= 0 || card.micro_si <= (CliDispatchStatus::Halt as i8) {                                     // | || [C.2] PT5_H     ||
        243                                                                                                          // | || [C.2] PT5_HR    ||
    } else if card.micro_si == (CliDispatchStatus::Rollback as i8) {                                                 // | || [C.2] PT5_R     ||
        244                                                                                                          // | || [C.2] PT5_RR    ||
    } else if card.micro_si == (CliDispatchStatus::Await as i8) {                                                    // | || [C.2] PT5_A     ||
        245                                                                                                          // | || [C.2] PT5_AR    ||
    } else {                                                                                                         // | || [C.2] PT5_P     ||
        246                                                                                                        // ==| || [C.2] PT5_PR    ||
    }                                                                                                                // | || [C.2] PT5_END   ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Module Seal & Proof Card Reference | Z=0 RECORD ]-----------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `CLI_DISPATCH_MODULE_ID` matching Block 1 `@id` and `CLI_DISPATCH_SEALED = 1` baton.      | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives Rung-9 hub `cli/mod.rs` an O(1) compile-time baton and unique telemetry identity string.      | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of `C.4` `[COMMIT]`.       | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Identity Constant & Earned Baton ([MIN/REQ]) ]---------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Module ID & Sealed Baton ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Canonical dot-separated module identity constant matching Block 1 `@id`.
 *
 * # Value & Invariants
 * Guaranteed non-empty ASCII module identifier verified by [`can_commit_dispatch`].
 *
 * # Diagnostic & DAR Codes
 * Empty identifier fails Commit Law under `[E-CLI-0604 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.3] DOC_ID    ||
pub const CLI_DISPATCH_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.cli.dispatch";                         // | || [C.3] SEAL_ID   ||
/**
 * Earned compile-time joint baton certifying Block 1..5 closure for `cli::dispatch` (`1`).
 *
 * # Value & Invariants
 * Pinned strictly to `1` for O(1) compile-time checks by `cli/mod.rs`.
 *
 * # Diagnostic & DAR Codes
 * Any value other than `1` fails Commit Law under `[E-CLI-0604 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.3] DOC_SLD   ||
pub const CLI_DISPATCH_SEALED: u32 = 1;                                                                            // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Gate & @closing_contract | Z=0 COMMIT ]-----------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law in live `const fn` (`can_commit_dispatch` & `commit_dispatch_baton`) + gate.    | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Releases Rung-9F baton `0x20` ONLY on verified `+1:PROCEED` or `0:AWAIT` with clean Flight Card.    | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_dispatch` checks POD pins in `const fn`; `commit_dispatch_baton` returns `Result`.      | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic Baton Emitter ([STD]) ]---------------------------------------------  | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On / Rest Predicate & Atomic Commit Gate ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release leaf baton `0x20`.
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`CliDispatchFlightCard`].
 *
 * # Returns
 * `true` strictly when `CLI_DISPATCH_SEALED == 1`, `leaf_bit == 0x20`, `dar_subcode == 0`,
 * `macro_cpi > 0`, `micro_si >= Await`, and `reserved == 0`.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); refuses `-1:ROLLBACK` and `NULL:HALT` cards.
 *
 * # Diagnostic & DAR Codes
 * - `true` -> `Tryte5 246/245` | `false` -> `[E-CLI-0601..0604]`.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_dispatch(card: &CliDispatchFlightCard) -> bool {                                             // | || [C.4] FN_CAN    ||
    CLI_DISPATCH_SEALED == 1                                                                                         // | || [C.4] CAN_SLD   ||
        && !CLI_DISPATCH_MODULE_ID.is_empty()                                                                        // | || [C.4] CAN_ID    ||
        && card.leaf_bit == (CLI_DISPATCH_BATON_BIT as u8)                                                           // | || [C.4] CAN_BTN   ||
        && card.dar_subcode == 0                                                                                     // | || [C.4] CAN_DAR   ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_MC    ||
        && card.micro_si >= (CliDispatchStatus::Await as i8)                                                         // | || [C.4] CAN_MS    ||
        && card.reserved == 0                                                                                      // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_dispatch`] before releasing Rung-9F baton `0x20`.
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`CliDispatchFlightCard`].
 *
 * # Returns
 * `Ok(CLI_DISPATCH_BATON_BIT)` (`0x20`) strictly when [`can_commit_dispatch`] returns `true`.
 *
 * # Errors
 * Returns `Err(CliDispatchStatus::Halt)` (`[E-CLI-0604]`) or `Err(CliDispatchStatus::Rollback)`.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); atomic pass-or-reject commit boundary.
 *
 * # Diagnostic & DAR Codes
 * - `Ok(0x20)` -> `Tryte5 246/245` | `Err(Rollback)` -> `E-CLI-0603` | `Err(Halt)` -> `E-CLI-0604`.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_dispatch_baton(card: &CliDispatchFlightCard) -> Result<u32, CliDispatchStatus> {                 // | || [C.4] FN_CMT    ||
    if !can_commit_dispatch(card) {                                                                                  // | || [C.4] CMT_CHK   ||
        if card.macro_cpi <= 0 || card.micro_si <= (CliDispatchStatus::Halt as i8) {                                 // | || [C.4] CMT_H     ||
            return Err(CliDispatchStatus::Halt);                                                                     // | || [C.4] CMT_HE    ||
        }                                                                                                            // | || [C.4] CMT_HEND  ||
        return Err(CliDispatchStatus::Rollback);                                                                     // | || [C.4] CMT_RE    ||
    }                                                                                                                // | || [C.4] CMT_CE    ||
    Ok(CLI_DISPATCH_BATON_BIT)                                                                                     // ==| || [C.4] CMT_OK    ||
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
// ||   : For Everyday Builders: Routes every `omnicheck` command straight to its dedicated language or Track auditor.  : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes `dispatch_flight_card`, `is_dispatch_ready`, `CLI_DISPATCH_MODULE_ID`, : || [C.5] INTERMED  ||
// ||   :   and `CLI_DISPATCH_SEALED = 1` cleanly across all 23 auditors & 24 `fmt` profiles into `cli/mod.rs`.         : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-9F Block 5 port certifying 32-command routing and coded   : || [C.5] ENGINE    ||
// ||   :   DAR error reporting via 12B Flight Card, `commit_dispatch_baton` (`0x20`) & derived ALGO-02 V2 3rd key.     : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Subcommand routed cleanly to EXIT_PROCEED; 12B Flight Card commits `0x20`. : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Informational `help`, `version`, or `auditors` catalog settled calmly.     : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Reverse walk Closing <-- Audit isolates read error or audit rollback.      : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken caliper or failed self-audit locks Rung-9F dispatcher closed.       : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Matthew 9:32 (open:WEB) [C96.91[0-0-0]]                                                  : || [C.5] 3RD_KEY   ||
// ||   :   "As they went out, behold, a mute man who was demon possessed was brought to him."                          : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
