// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 7 omnicheck Lib Root (`0x1000`)  | [Z:+1] METADATA || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/lib.rs                                                                   | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.lib                                                          | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung 10 - Minimal-Root Validator Library Capstone Hub (`0x1000`)                         | || [M.2] LAYER     ||
// || | @archetype     rust_mod_hub | operational | std_only | zero_deps | zero_unsafe | tier_1_working                 | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ rust_vault_module ] | Option A 143+1 LF = 144 B | Rust 2024                           | || [M.2] ONTOLOGY  ||
// || | - - [ Group M.1.1.b: Version, Coordinate & Provenance ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.b   ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-11-21                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-29                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Rust Seams ([MIN/REQ]) ]------------------------------------ | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Clean-Room Track 7 Validator (`omnicheck`)                                              | || [M.4] SYSTEM    ||
// || | @role          Unite 8 Downward Domain Hubs (23 Auditors, 24 fmt, V2 Seal, 32-Verb CLI) & Live Self-Audit       | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-10 Library Capstone Hub)                     | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(1) flat 1x hub rollup across 8 domains + O(F) deterministic recursive crate source walk        | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0x0001 (Error) | IDEAL=0x00FF (8 Hubs) | MAX=0x1000 (Crate Lib Capstone)    | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.mod_hub schema_tier:standard                                | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         in: error,common,core,rules,scripture,fmt,auditors,cli | out: main.rs, omnitool.rs, 4-tier tests | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Minimal src/ root ({core,lib,main} + 8 folders); zero external Rust crate deps (`std`-only).  | || [M.6] INVAR 2   ||
// || |                3. Flat 1x-per-hub rollup (0xFF) & deterministic sorted walk of Cargo/slate/build/registry/src.  | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Exodus 33:10                                                                                   : || [Z:-1] KJV (0)  ||
// ||   :   "And all the people saw the cloudy pillar stand at the tabernacle door: and all the people rose up and      : || [Z:-1] KJV_TXT  ||
// ||   :   worshipped, every man in his tent door." [C10.53[-0+++]]                                                    : || [Z:-1] KJV_TXT2 ||
// ||   : @scripture_web Psalms 24:9                                                                                    : || [Z:-1] WEB (+1) ||
// ||   :   "Lift up your heads, you gates; yes, lift them up, you everlasting doors, and the King of glory will come   : || [Z:-1] WEB_TXT  ||
// ||   :   in." [C58.156[0++0-]]                                                                                       : || [Z:-1] WEB_TXT2 ||
// ||   :   Coordinates: [C10.53[-0+++]] (Exodus 33:10) | [C58.156[0++0-]] (Psalms 24:9) dual-witness coordinates       : || [Z:-1] ANCHOR   ||
// ||   : @principle     Minimal-root library facade unites eight downward domain hubs under one deterministic gate     : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:611502f7830cdf5970a895b6:bfc3df1007f7cf7e8bcb42ba30d33b81774b99125f60535d      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Unites OmniCode's building inspector into one zero-dependency library verifying      : || [M.8] HUMAN     ||
// ||   :     plain ASCII, 5-Block walls, formatting, Scripture seals, and cross-file links offline on any machine.     : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Mounts all 8 domain hubs (`error`, `common`, `core`, `rules`, `scripture`,     : || [M.8] INTERMED  ||
// ||   :     `fmt`, `auditors`, `cli`), walks crate sources dynamically, and renders the 62-col telemetry dump card.   : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Rung-10 `rust_mod_hub` (`0x1000`) enforcing flat 1x-per-hub batons    : || [M.8] ENGINE    ||
// ||   :     (`0xFF`), `DIAG_LIB_*` codes, 12B Flight Card, 16B Proof Sheet, C.2 projectors & C.4 baton commit gate.   : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.mod_hub | modules=10 | tags=24 | seal=V2 | no_leak=true            : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, bounded Rust ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.      : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | omnicheck Library Root DAG        | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Hub Doc | O.2 8 Hubs | O.3 Bitmasks | O.4 Lib Card | O.5 Model | O.6 Gate       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Library Capstone Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]----------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.mod_hub : Rung-10 minimal-root library capstone (`0x1000`) uniting 8 domain hubs.       | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Crate Rustdoc    : Closed `/*! ... */` crate root docs + `DIAG_LIB_0901..0904` codes.      | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] 8 Domain Hubs    : Mounts `error..cli` strictly downward + internal `std`/auditor imports. | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Baton Bitmasks   : Rev 5, crate metadata pins, 8 hub bits (`0x01..0x80`) & `0xFF`/`0x1000`.| || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Lib Telemetry    : `LibStatus`, 12B `LibFlightCard` & 16B `LibProofSheet` PODs.            | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Model & Gate     : Tri-Audience projection + verified `@intake_posture`.                   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Library Capstone Crate Documentation | Z=0 THRESHOLD ]-------------------------------------------------+ || [O.1] HUB_DOC   ||
// || | DOC: WHAT - Documents the zero-dependency `omnicheck` library facade across all 8 downward domain hubs.         | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Gives builders, IDE tooltips, and `cargo doc -D warnings` one accurate crate-root overview.         | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed Option A `/*! ... */` crate doc cleanly inside `O.1.1`.                                      | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Crate-Root Documentation ([MIN/REQ]) ]------------------------------------------------------ | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Inner Crate Documentation ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * # `omnicheck`: Track 7 Zero-Dependency Structural Validator & DAR Agent Library
 *
 * Pure standard-library Rust library powering Track 7 validation across clean-room `omnicode/`
 * tracks, AsciiDoc/Markdown manuals, TOML/CMake/Make/JSON/JSONC/Shell manifests, `.frame`/`.slate`
 * switchboards, `.tablet` passive vaults, and native `.omni`/`.tape` ribbons.
 *
 * ## For Everyday Builders & Non-Programmers
 * `omnicheck` inspects documents, manifests, data vaults, and source files like an impartial
 * building inspector -- verifying plain ASCII, 5-Block walls, formatting, and Scripture seals
 * offline with zero third-party crate dependencies.
 *
 * ## For Systems Engineers & CPI-SI DAR Agents
 * Orchestrates strictly downward from minimal root `{core.rs, lib.rs, main.rs}` into `8` hubs:
 * - [`error`]: Tryte5 `243..=255` trunks, `346` [`OmniDiagCode`] presets, [`DarRepairTicket`],
 *   and [`StructuredLogRecord`] JSON/ASCII emitters.
 * - [`common`] & [`core`]: Shared ontology, geometry rulers, [`CheckReport`], and path/lex/vault
 *   primitives.
 * - [`rules`], [`scripture`], & [`fmt`]: Data-driven rules, Mode A/B public Track 3 study + local
 *   cipher seam, and `24` Option A formatter profiles (`108` embedded templates).
 * - [`auditors`] & [`cli`]: `23` active auditors across `framework/` (`5`), `traditional/` (`11`),
 *   `omnicode/` (`6`), and `track/` (`1`), plus the `32`-verb dual-mode POSIX CLI.
 *
 * ## Diagnostic & DAR Codes
 * - `[E-CLI-0901 | Tryte5 248/0xF8 TrapBus      | -1:ROLLBACK]`: Crate self-read I/O failure.
 * - `[E-CLI-0902 | Tryte5 251/0xFB TrapParityCrc| -1:ROLLBACK]`: Disk vs builtin rule drift.
 * - `[E-CLI-0903 | Tryte5 244/0xF4 Rollback     | -1:ROLLBACK]`: Pre-flight self-audit fault.
 * - `[E-CLI-0904 | Tryte5 243/0xF3 Halt         | NULL:HALT]`: Library hub invariants halt.
 */                                                                                                                  // | || [O.1] HUB_DOC   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Downward-DAG 8-Hub Module Mounts & Internal Import Firewall | Z=0 FIREWALL ]---------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Mounts all 8 public domain hubs (`auditors..scripture`) and imports internal std & auditor facades. | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict downward DAG (`Rung 1..9 -> Rung 10 lib.rs`) with zero external crate dependencies. | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Public module declarations + internal `use` statements confined inside `O.2.1`.                     | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Public Domain Modules & Internal Audit Imports ([MIN/REQ]) ]--------------------------------------- | || [O.2.1] MOD_LIST||
// || | - - [ Group O.2.1.a: Eight Public Domain Hubs & Internal Crate Imports ] - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
pub mod auditors;                                                                                                    // | || [O.2] MOD_AUD   ||
pub mod cli;                                                                                                         // | || [O.2] MOD_CLI   ||
pub mod common;                                                                                                      // | || [O.2] MOD_CMN   ||
pub mod core;                                                                                                        // | || [O.2] MOD_COR   ||
pub mod error;                                                                                                       // | || [O.2] MOD_ERR   ||
pub mod fmt;                                                                                                         // | || [O.2] MOD_FMT   ||
pub mod rules;                                                                                                       // | || [O.2] MOD_RUL   ||
pub mod scripture;                                                                                                   // | || [O.2] MOD_SCR   ||
use std::fs;                                                                                                         // | || [O.2] USE_FS    ||
use std::path::{Path, PathBuf};                                                                                      // | || [O.2] USE_PTH   ||
use crate::auditors::auditors_self_audit;                                                                            // | || [O.2] USE_ASA   ||
use crate::auditors::rust_src::audit_rust_content;                                                                   // | || [O.2] USE_RST   ||
use crate::auditors::slate::audit_slate_content;                                                                     // | || [O.2] USE_SLT   ||
use crate::auditors::tablet::{audit_tablet_content, audit_tablet_with_pair_with_rules};                              // | || [O.2] USE_TAB   ||
use crate::auditors::toml::{audit_toml_content, audit_toml_content_with_rules};                                      // | || [O.2] USE_TML   ||
use crate::core::{audit_common_hygiene, core_self_audit, url_decode_ascii};                                          // | || [O.2] USE_COR   ||
use crate::error::{                                                                                                  // | || [O.2] USE_ER0   ||
    DIAG_LIB_INVARIANTS_HALT, DIAG_LIB_PREFLIGHT_ROLLBACK, DIAG_LIB_RULE_PARITY_DRIFT,                               // | || [O.2] USE_ER1   ||
    DIAG_LIB_SELF_READ_FAIL,                                                                                         // | || [O.2] USE_ER2   ||
};                                                                                                                   // | || [O.2] USE_ERE   ||
use crate::rules::{load_ruleset_from_dir_with, rules_self_audit};                                                  // ==| || [O.2] USE_RUL   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Crate Identity, Revision & 8-Hub Baton Bitmask Pins | Z=0 PINS ]-----------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks crate version/standard, Rev 5, Rung-10 baton `0x1000` & 8 disjoint hub bits (`0x01..0x80`).   | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - O(1) bitmask rollups let binaries & 4-tier tests verify all 8 hubs cleanly with zero 2^k re-climbs. | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Const pins verified compile-time in Block 4 `A.1`.                                                  | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Crate Identity, Hub Bit Positions & Capstone Masks ([MIN/REQ]) ]----------------------------------- | || [O.3.1] MASKS   ||
// || | - - [ Group O.3.1.a: Version, Standard, Local Cipher Seam & 8-Hub Bitmask ] - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
/**
 * Crate semantic version compiled from `Cargo.toml` package metadata.
 *
 * # Value & Invariants
 * Non-empty SemVer string pinned from `CARGO_PKG_VERSION`, checked in `audit_library_invariants`.
 *
 * # Diagnostic & DAR Codes
 * Empty string trips `[E-CLI-0904 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.3] DOC_VER   ||
pub const CRATE_VERSION: &str = env!("CARGO_PKG_VERSION");                                                         // ==| || [PIN] VER       ||
/**
 * Ontological standard enforced across every module in this library crate.
 *
 * # Value & Invariants
 * Must retain `"Rust 2024"` and `"OmniCode"` markers; verified in `audit_library_invariants`.
 *
 * # Diagnostic & DAR Codes
 * Missing markers trip `[E-CLI-0904 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.3] DOC_STD   ||
pub const CRATE_STANDARD: &str = "Rust 2024 Edition | OmniCode Rev 5 5-Block Architecture";                        // ==| || [PIN] STD       ||
/**
 * Relative path of the optional local-only ALGO-02 private cipher file (audited in Mode A).
 *
 * # Value & Invariants
 * Checked only via `Path::is_file()` during crate self-audit; gracefully omitted in Mode B.
 *
 * # Diagnostic & DAR Codes
 * Unreadable Mode A cipher file logs `[E-CLI-0901 | Tryte5 248/0xF8 TrapBus]`.
 */                                                                                                                  // | || [O.3] DOC_CIP   ||
pub const OMNICHECK_LOCAL_CIPHER_FILE: &str = "src/scripture/cipher.rs";                                             // | || [PIN] CIPHER    ||
/**
 * Library capstone interface ABI revision pin (`Rev 5`).
 *
 * # Value & Invariants
 * Fixed at `5u32`; asserted compile-time in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * Drift trips `[E-CLI-0904 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const LIB_INTERFACE_REV: u32 = 5;                                                                              // ==| || [PIN] REV=5     ||
/**
 * Rung-10 crate capstone baton bit matching `src/registry.toml` (`0x1000`).
 *
 * # Value & Invariants
 * Earned strictly when all 8 hubs (`0xFF`) clear `lib_proof_sheet` in 1x pass.
 *
 * # Diagnostic & DAR Codes
 * Withheld (`0`) on `[E-CLI-0903]` or `[E-CLI-0904]`.
 */                                                                                                                  // | || [O.3] DOC_R10   ||
pub const LIB_BATON_RUNG10: u32 = 0x1000;                                                                          // ==| || [PIN] BTN=1000  ||
/** Disjoint hub bit for `error` (`0x01`). */                                                                        // | || [O.3] DOC_B0    ||
pub const LIB_BIT_ERROR: u32 = 0x01;                                                                                 // | || [PIN] BIT_01    ||
/** Disjoint hub bit for `common` (`0x02`). */                                                                       // | || [O.3] DOC_B1    ||
pub const LIB_BIT_COMMON: u32 = 0x02;                                                                                // | || [PIN] BIT_02    ||
/** Disjoint hub bit for `core` (`0x04`). */                                                                         // | || [O.3] DOC_B2    ||
pub const LIB_BIT_CORE: u32 = 0x04;                                                                                  // | || [PIN] BIT_04    ||
/** Disjoint hub bit for `rules` (`0x08`). */                                                                        // | || [O.3] DOC_B3    ||
pub const LIB_BIT_RULES: u32 = 0x08;                                                                                 // | || [PIN] BIT_08    ||
/** Disjoint hub bit for `scripture` (`0x10`). */                                                                    // | || [O.3] DOC_B4    ||
pub const LIB_BIT_SCRIPTURE: u32 = 0x10;                                                                             // | || [PIN] BIT_10    ||
/** Disjoint hub bit for `fmt` (`0x20`). */                                                                          // | || [O.3] DOC_B5    ||
pub const LIB_BIT_FMT: u32 = 0x20;                                                                                   // | || [PIN] BIT_20    ||
/** Disjoint hub bit for `auditors` (`0x40`). */                                                                     // | || [O.3] DOC_B6    ||
pub const LIB_BIT_AUDITORS: u32 = 0x40;                                                                              // | || [PIN] BIT_40    ||
/** Disjoint hub bit for `cli` (`0x80`). */                                                                          // | || [O.3] DOC_B7    ||
pub const LIB_BIT_CLI: u32 = 0x80;                                                                                   // | || [PIN] BIT_80    ||
/**
 * Complete 8-hub cumulative readiness bitmask (`0xFF`).
 *
 * # Value & Invariants
 * Bitwise union `LIB_BIT_ERROR..=LIB_BIT_CLI == 0xFF`, verified statically in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * Zero missing bits clears `+1:PROCEED`; missing hub degrades cleanly into `0:AWAIT`/`-1:ROLLBACK`.
 */                                                                                                                  // | || [O.3] DOC_FL    ||
pub const LIB_FULL_HUB_MASK: u32 = LIB_BIT_ERROR | LIB_BIT_COMMON | LIB_BIT_CORE | LIB_BIT_RULES                     // | || [PIN] FULL_0    ||
    | LIB_BIT_SCRIPTURE | LIB_BIT_FMT | LIB_BIT_AUDITORS | LIB_BIT_CLI;                                            // ==| || [PIN] FULL=FF   ||
/** Count of downward-mounted domain hubs inside `omnicheck` (`8`). */                                               // | || [O.3] DOC_HC    ||
pub const LIB_HUB_COUNT: u8 = 8;                                                                                   // ==| || [PIN] HUBS=8    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Library Quad-State Status, 12B Flight Card & 16B Proof Sheet PODs | Z=0 ONTOLOGY ]---------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `LibStatus` (`+1/0/-1/-2`), `LibFlightCard` (12B), and `LibProofSheet` (16B).               | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Gives binaries & 4-tier tests zero-heap C-ABI telemetry over all 8 downward domain hubs.            | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(C)]` PODs pinned statically to `12` and `16` bytes in Block 4 `A.1`.                        | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: `LibStatus`, `LibFlightCard` & `LibProofSheet` ([STD]) ]------------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: Quad-State Enum & Exact 12B/16B Capstone PODs ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/**
 * Quad-state T4 outcome governing `omnicheck` library hub rollup (`+1/0/-1/-2`).
 *
 * # Variants
 * - `Proceed (+1)`: All `8` hubs active (`0xFF`) and preflight clean.
 * - `Await (0)`: Partial non-zero subset active cleanly.
 * - `Rollback (-1)`: Zero active hubs or self-audit rollback (`E-CLI-0903`).
 * - `Halt (-2)`: Zero expected mask or library invariants halt (`E-CLI-0904`).
 *
 * # ABI & Memory Layout
 * `#[repr(i8)]` (`1` byte, alignment `1`).
 *
 * # Diagnostic & DAR Codes
 * Maps onto `DIAG_LIB_SELF_READ_FAIL..DIAG_LIB_INVARIANTS_HALT`.
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum LibStatus {                                                                                                 // | || [O.4] ST_DEF    ||
    /** Full 8-hub `0xFF` parity (`+1:PROCEED`). */                                                                  // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /** Partial non-zero subset (`0:AWAIT`). */                                                                      // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /** Zero active hubs or audit rollback (`[E-CLI-0903 | -1:ROLLBACK]`). */                                        // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /** Invariant or expected-mask lockout (`[E-CLI-0904 | NULL:HALT]`). */                                          // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Capstone Flight Card POD for `omnicheck::lib`.
 *
 * # Fields
 * - `active_mask`, `expected_mask`: Observed vs required (`0xFF`) 8-hub bitmask.
 * - `macro_cpi`, `micro_si`: Double-Rail CPI-SI posture (`+1/0/-1/-2`).
 * - `hub_count`, `reserved`: Mounted hub count (`8`) and zero alignment tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact `12` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * Projected via `C.2` onto Double-Rail label, missing hub mask, and Tryte5 octet.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct LibFlightCard {                                                                                           // | || [O.4] FC_DEF    ||
    /** Observed cumulative 8-hub readiness bitmask (`0x00..=0xFF`). */                                              // | || [O.4] FC_F1     ||
    pub active_mask: u32,                                                                                            // | || [POD] ACTIVE    ||
    /** Expected complete hub bitmask (`LIB_FULL_HUB_MASK == 0xFF`). */                                              // | || [O.4] FC_F2     ||
    pub expected_mask: u32,                                                                                          // | || [POD] EXPECT    ||
    /** Macro CPI- invariant posture (`+1` clear, `-2` halt). */                                                     // | || [O.4] FC_F3     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /** Micro -SI rollup verdict (`+1`, `0`, `-1`, `-2`). */                                                         // | || [O.4] FC_F4     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /** Mounted downward domain hub count (`LIB_HUB_COUNT == 8`). */                                                 // | || [O.4] FC_F5     ||
    pub hub_count: u8,                                                                                               // | || [POD] COUNT     ||
    /** Explicit zero alignment tail locking exact 12-byte C-ABI size (`0`). */                                      // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Proof Sheet POD synthesized in Block 4 `A.5`.
 *
 * # Fields
 * - `earned_baton`, `criteria_mask`, `escalation_code`: Rung-10 baton (`0x1000`), `0x000F`, code.
 * - `sec1_verify..sec4_emerge`, `validity`, `soundness`, `t4_verdict`, `reserved`: Proof tuple.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact `16` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * `escalation_code == 0` on pass, else `903` or `904`.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct LibProofSheet {                                                                                           // | || [O.4] PS_DEF    ||
    /** Earned Rung-10 baton (`0x1000` when valid and sound, else `0`). */                                           // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /** Four-bit pass mask across `A.1..A.4` (`0x000F` full pass). */                                                // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /** Zero when clean, else DAR subcode (`903` or `904`). */                                                       // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /** Section 1 static calipers verdict (`+1` or `-2`). */                                                         // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /** Section 2 library invariants verdict (`+1` or `-2`). */                                                      // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /** Section 3 live 8-hub rollup verdict (`+1`, `0`, `-1`, or `-2`). */                                           // | || [O.4] PS_F6     ||
    pub sec3_triad: i8,                                                                                              // | || [POD] PS_S3     ||
    /** Section 4 emergent capstone readiness verdict (`+1`, `0`, `-1`, or `-2`). */                                 // | || [O.4] PS_F7     ||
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
// ||   : For Everyday Builders: Opens one clean front door to every validator, formatter, and Scripture sealing tool.  : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Mounts all 8 domain hubs downward and locks 0xFF/0x1000 batons ahead of Block 3  : || [O.5] INTERMED  ||
// ||   :   curated re-exports, dynamic recursive crate walking, and flat 1x-per-hub rollup.                            : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-10 `rust_opening.mod_hub` (`0x1000`) eliminating static   : || [O.5] ENGINE    ||
// ||   :   file-list drift and O(2^k) leaf re-audits via flat 8-hub C-ABI telemetry (`LibFlightCard`/`LibProofSheet`). : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.mod_hub | zero_deps=true | repr_c=true | zero_unsafe=true | no_leak=true   : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Facade, Dynamic Source Walk & Hub Rollup  | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Re-Exports | [B.2] Dynamic Source Walk | [B.3] 8-Hub Rollup | [B.4] Contract  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.mod_hub | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION ]-----+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] Curated Facade  : Public re-exports from `core`, `error`, `rules` + rule pre-audit.| || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Source Walk     : `audit_crate_sources` walking Cargo/slate/build/registry/`src/`. | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     8-Hub Rollup    : Flat 1x `lib_active_hub_mask` (`0xFF`) & `eval_lib_status`.      | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate: Minimal-root capstone body free of duplicated leaf logic.        | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Curated Public Re-Exports & Rule Pre-Audit Seam | Z=0 FACADE ]--------------------------------+ || [B.1] REEXPORTS ||
// || | DOC: WHAT - Publishes curated core/error/rules symbols and internal `.toml`/`.tablet` rule pre-audit hook.      | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps downstream binaries and 4-tier tests importing stable root types cleanly with zero globs.     | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Explicit named `pub use` items plus `pub(crate) fn full_auditor_rule_preaudit` inside `B.1.1`.      | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Named Root Re-Exports & Rule Pre-Audit Adapter ([MIN/REQ]) ]--------------------------------------- | || [B.1.1] PUB_USE ||
// || | - - [ Group B.1.1.a: `core`, `error`, `rules` Exports & `full_auditor_rule_preaudit` ] - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
pub use crate::core::{                                                                                               // | || [B.1] EXP_C0    ||
    AuditTier, BodyTier, CheckIssue, CheckReport, ClosingTier, MetadataTier, OpeningTier,                            // | || [B.1] EXP_C1    ||
    Severity, T4Verdict,                                                                                             // | || [B.1] EXP_C2    ||
};                                                                                                                   // | || [B.1] EXP_CE    ||
pub use crate::error::{                                                                                              // | || [B.1] EXP_E0    ||
    DarRepairTicket, DarRepairTier, DiagCoord, DiagDomain, DiagLevel, OmniDiagCode,                                  // | || [B.1] EXP_E1    ||
    StructuredLogRecord, Tryte5Trunk,                                                                                // | || [B.1] EXP_E2    ||
};                                                                                                                   // | || [B.1] EXP_EE    ||
pub use crate::rules::{RuleSet, RuleSource, TrackLayer, TrackPolicy};                                              // ==| || [B.1] EXP_R0    ||
/**
 * Crate-internal [`crate::rules::RuleFilePreAuditor`] wiring full `.toml`/`.tablet` pre-audits.
 *
 * # Arguments
 * - `path`: Path of the rule file being loaded from disk.
 * - `bytes`: Raw UTF-8/ASCII file payload.
 * - `is_tablet`: `true` for `.tablet` stone vaults; `false` for `.toml` rule manifests.
 * - `bootstrap`: Compiled Rev 5 bootstrap [`RuleSet`] governing initial structural checks.
 * - `report`: Accumulating [`CheckReport`] recording any structural violations.
 *
 * # Returns
 * `()` (records any findings directly into `report`).
 *
 * # Panics & Invariants
 * Never panics; breaks the historical `rules <-> auditors` cycle via callback injection.
 *
 * # Diagnostic & DAR Codes
 * Routes rule file issues into coded `auditors::toml` / `auditors::tablet` DAR entries.
 */                                                                                                                  // | || [B.1] DOC_PRE   ||
pub(crate) fn full_auditor_rule_preaudit(                                                                            // | || [B.1] FN_PRE0   ||
    path: &Path, bytes: &[u8], is_tablet: bool, bootstrap: &RuleSet, report: &mut CheckReport,                       // | || [B.1] FN_PRE1   ||
) {                                                                                                                  // | || [B.1] FN_PRE    ||
    if is_tablet {                                                                                                   // | || [B.1] PRE_T0    ||
        audit_tablet_with_pair_with_rules(path, bytes, bootstrap, report);                                           // | || [B.1] PRE_T1    ||
    } else {                                                                                                         // | || [B.1] PRE_E0    ||
        audit_toml_content_with_rules(path, bytes, bootstrap, report);                                               // | || [B.1] PRE_E1    ||
    }                                                                                                                // | || [B.1] PRE_END   ||
}                                                                                                                    // | || [B.1] FN_PREE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Deterministic Recursive Crate Source Walker | Z=0 SOURCE_WALK ]-----------------------------+ || [B.2] WALK      ||
// || | DOC: WHAT - Walks `Cargo.toml`, `cargo.slate`, `build.rs`, `src/registry.toml` & sorted `src/**/*.rs`.          | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates stale static file arrays so every new leaf and local Mode A `cipher.rs` is auto-audited. | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Sorts directory entries lexicographically and routes `.toml`/`.slate`/`.rs` to their domain auditors| || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Sorted Recursive `.rs` Collector & Crate Source Auditor ([MIN/REQ]) ]------------------------------ | || [B.2.1] WLK_FNS ||
// || | - - [ Group B.2.1.a: `collect_sorted_rust_sources` & `audit_crate_sources` ] - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
/**
 * Recursively collects all `.rs` file paths under `dir` in deterministic lexicographical order.
 *
 * # Arguments
 * - `dir`: Root directory (typically `<manifest_dir>/src`) to traverse.
 * - `out`: Destination vector receiving discovered `.rs` paths.
 *
 * # Returns
 * `Ok(())` after sorting and recursing through every child entry under `dir`.
 *
 * # Errors
 * Propagates `std::io::Error` if `dir` or any subdirectory cannot be read.
 *
 * # Panics & Invariants
 * Never panics; deterministic sorted traversal across filesystems (includes `cipher.rs` in Mode A).
 *
 * # Diagnostic & DAR Codes
 * Read errors map to `[E-CLI-0901 | Tryte5 248/0xF8 TrapBus]` inside [`audit_crate_sources`].
 */                                                                                                                  // | || [B.2] DOC_COL   ||
fn collect_sorted_rust_sources(dir: &Path, out: &mut Vec<PathBuf>) -> std::io::Result<()> {                          // | || [B.2] FN_COL    ||
    let mut entries: Vec<PathBuf> = Vec::new();                                                                      // | || [B.2] COL_ENT   ||
    for entry in fs::read_dir(dir)? {                                                                                // | || [B.2] COL_RD    ||
        entries.push(entry?.path());                                                                                 // | || [B.2] COL_PSH   ||
    }                                                                                                                // | || [B.2] COL_RDE   ||
    entries.sort();                                                                                                  // | || [B.2] COL_SRT   ||
    for path in entries {                                                                                            // | || [B.2] COL_LP    ||
        if path.is_dir() {                                                                                           // | || [B.2] COL_D0    ||
            collect_sorted_rust_sources(&path, out)?;                                                                // | || [B.2] COL_D1    ||
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {                                          // | || [B.2] COL_F0    ||
            out.push(path);                                                                                          // | || [B.2] COL_F1    ||
        }                                                                                                            // | || [B.2] COL_DE    ||
    }                                                                                                                // | || [B.2] COL_LPE   ||
    Ok(())                                                                                                         // ==| || [B.2] COL_RET   ||
}                                                                                                                    // | || [B.2] FN_COLE   ||
/**
 * Reads and audits crate manifests (`Cargo.toml`, `cargo.slate`, `src/registry.toml`), `build.rs`,
 * and every `.rs` source module under `<manifest_dir>/src/` in deterministic sorted order.
 *
 * # Arguments
 * - `manifest_dir`: Crate root directory hosting `Cargo.toml`, `build.rs`, and `src/`.
 * - `report`: Mutable [`CheckReport`] collecting checked counts, traces, and coded DAR errors.
 *
 * # Returns
 * `()` (records all findings directly into `report` with zero panics).
 *
 * # Panics & Invariants
 * Never panics; audits local `src/scripture/cipher.rs` automatically when present (Mode A) and
 * skips cleanly when absent (Mode B).
 *
 * # Diagnostic & DAR Codes
 * - Unreadable manifest/source or missing `src/` -> `[E-CLI-0901 | Tryte5 248/0xF8 TrapBus]`.
 */                                                                                                                  // | || [B.2] DOC_ACS   ||
pub fn audit_crate_sources(manifest_dir: &Path, report: &mut CheckReport) {                                          // | || [B.2] FN_ACS    ||
    for rel in ["Cargo.toml", "cargo.slate", "build.rs", "src/registry.toml"] {                                      // | || [B.2] ACS_ROOT  ||
        let p = manifest_dir.join(rel);                                                                              // | || [B.2] ACS_RP    ||
        match fs::read(&p) {                                                                                         // | || [B.2] ACS_RD    ||
            Ok(bytes) if rel.ends_with(".toml") => audit_toml_content(&p, &bytes, report),                           // | || [B.2] ACS_TML   ||
            Ok(bytes) if rel.ends_with(".slate") => audit_slate_content(&p, &bytes, report),                         // | || [B.2] ACS_SLT   ||
            Ok(bytes) => audit_rust_content(&p, &bytes, report),                                                     // | || [B.2] ACS_RS    ||
            Err(e) => report.push_coded_error(                                                                       // | || [B.2] ACS_ER0   ||
                &p, None, DIAG_LIB_SELF_READ_FAIL, format!("Self-read failed: {e}"),                                 // | || [B.2] ACS_ER1   ||
            ),                                                                                                       // | || [B.2] ACS_ERE   ||
        }                                                                                                            // | || [B.2] ACS_RDE   ||
    }                                                                                                                // | || [B.2] ACS_RLPE  ||
    let src_dir = manifest_dir.join("src");                                                                          // | || [B.2] ACS_SRC   ||
    let mut rs_files = Vec::new();                                                                                   // | || [B.2] ACS_VEC   ||
    if let Err(e) = collect_sorted_rust_sources(&src_dir, &mut rs_files) {                                           // | || [B.2] ACS_WLK   ||
        report.push_coded_error(                                                                                     // | || [B.2] ACS_WE0   ||
            &src_dir, None, DIAG_LIB_SELF_READ_FAIL, format!("Source walk failed: {e}"),                             // | || [B.2] ACS_WE1   ||
        );                                                                                                           // | || [B.2] ACS_WEE   ||
        return;                                                                                                      // | || [B.2] ACS_WRET  ||
    }                                                                                                                // | || [B.2] ACS_WLKE  ||
    if rs_files.is_empty() {                                                                                         // | || [B.2] ACS_EMP0  ||
        report.push_coded_error(                                                                                     // | || [B.2] ACS_EMP1  ||
            &src_dir, None, DIAG_LIB_SELF_READ_FAIL, "No .rs source files found under src/",                         // | || [B.2] ACS_EMP2  ||
        );                                                                                                           // | || [B.2] ACS_EMPE  ||
        return;                                                                                                      // | || [B.2] ACS_ERET  ||
    }                                                                                                                // | || [B.2] ACS_EEND  ||
    for p in rs_files {                                                                                              // | || [B.2] ACS_LP    ||
        match fs::read(&p) {                                                                                         // | || [B.2] ACS_FRD   ||
            Ok(bytes) => audit_rust_content(&p, &bytes, report),                                                     // | || [B.2] ACS_FOK   ||
            Err(e) => report.push_coded_error(                                                                       // | || [B.2] ACS_FE0   ||
                &p, None, DIAG_LIB_SELF_READ_FAIL, format!("Self-read failed: {e}"),                                 // | || [B.2] ACS_FE1   ||
            ),                                                                                                       // | || [B.2] ACS_FEE   ||
        }                                                                                                            // | || [B.2] ACS_FRDE  ||
    }                                                                                                                // | || [B.2] ACS_LPE   ||
}                                                                                                                    // | || [B.2] FN_ACSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Single-Pass 8-Hub Readiness Rollup & Status Selector | Z=0 HUB_ROLLUP ]-----------------------+ || [B.3] HUB_ROLL  ||
// || | DOC: WHAT - Polls each of the 8 mounted hubs once (`1x`) into `0x00..=0xFF` and classifies `LibStatus`.         | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Replaces flat leaf re-audits with O(1) hub baton rollups while pinpointing exact failing domains.   | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - `lib_active_hub_mask()` checks all 8 hub `is_*_ready()` ports once; `eval_lib_status` grades masks. | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: 8-Hub Bitmask Aggregator & Quad-State Classifier ([STD]) ]----------------------------------------- | || [B.3.1] ROLL_FN ||
// || | - - [ Group B.3.1.a: `lib_active_hub_mask` & `eval_lib_status` ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/**
 * Aggregates readiness across all `8` downward domain hubs once (`1x`) into a `u32` bitmask.
 *
 * # Arguments
 * Takes no arguments; polls `error`, `common`, `core`, `rules`, `scripture`, `fmt`, `auditors`,
 * and `cli` readiness ports once each.
 *
 * # Returns
 * Bitmask (`0x00..=LIB_FULL_HUB_MASK`) setting bits `0x01..=0x80` for every ready hub.
 *
 * # Panics & Invariants
 * Never panics; strictly 1x per mounted hub (zero redundant leaf re-climbs).
 *
 * # Diagnostic & DAR Codes
 * - `0xFF` -> `+1:PROCEED` | partial -> `0:AWAIT` | `0x00` -> `[E-CLI-0903 | -1:ROLLBACK]`.
 */                                                                                                                  // | || [B.3] DOC_MSK   ||
#[must_use]                                                                                                          // | || [B.3] MU_MSK    ||
pub fn lib_active_hub_mask() -> u32 {                                                                                // | || [B.3] FN_MSK    ||
    let mut mask: u32 = 0;                                                                                           // | || [B.3] MSK_0     ||
    if crate::error::is_error_ready() { mask |= LIB_BIT_ERROR; }                                                     // | || [B.3] MSK_1     ||
    if crate::common::is_common_ready() { mask |= LIB_BIT_COMMON; }                                                  // | || [B.3] MSK_2     ||
    if crate::core::is_core_ready() { mask |= LIB_BIT_CORE; }                                                        // | || [B.3] MSK_3     ||
    if crate::rules::is_rules_ready() { mask |= LIB_BIT_RULES; }                                                     // | || [B.3] MSK_4     ||
    if crate::scripture::is_scripture_public_ready() { mask |= LIB_BIT_SCRIPTURE; }                                  // | || [B.3] MSK_5     ||
    if crate::fmt::is_fmt_ready() { mask |= LIB_BIT_FMT; }                                                           // | || [B.3] MSK_6     ||
    if crate::auditors::is_auditors_suite_ready() { mask |= LIB_BIT_AUDITORS; }                                      // | || [B.3] MSK_7     ||
    if crate::cli::is_cli_ready() { mask |= LIB_BIT_CLI; }                                                           // | || [B.3] MSK_8     ||
    mask                                                                                                           // ==| || [B.3] MSK_RET   ||
}                                                                                                                    // | || [B.3] FN_MSKE   ||
/**
 * Classifies an observed 8-hub bitmask against an expected bitmask into [`LibStatus`].
 *
 * # Arguments
 * - `active`: Observed cumulative hub mask from [`lib_active_hub_mask`].
 * - `expected`: Required non-zero hub bitmask (normally `LIB_FULL_HUB_MASK == 0xFF`).
 *
 * # Returns
 * [`LibStatus::Halt`], [`LibStatus::Proceed`], [`LibStatus::Rollback`], or `Await`.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); checks `expected == 0` Halt trap first.
 *
 * # Diagnostic & DAR Codes
 * - `expected == 0` -> `Halt` (`[E-CLI-0904 | 243]`) | full -> `Proceed`.
 * - `active == 0` -> `Rollback` (`[E-CLI-0903 | 244]`) | partial -> `Await`.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub const fn eval_lib_status(active: u32, expected: u32) -> LibStatus {                                              // | || [B.3] FN_EV     ||
    if expected == 0 {                                                                                               // | || [B.3] EV_H0     ||
        return LibStatus::Halt;                                                                                      // | || [B.3] EV_H1     ||
    }                                                                                                                // | || [B.3] EV_HE     ||
    if (active & expected) == expected {                                                                             // | || [B.3] EV_P0     ||
        LibStatus::Proceed                                                                                         // ==| || [B.3] EV_P1     ||
    } else if active == 0 {                                                                                          // | || [B.3] EV_R0     ||
        LibStatus::Rollback                                                                                          // | || [B.3] EV_R1     ||
    } else {                                                                                                         // | || [B.3] EV_A0     ||
        LibStatus::Await                                                                                           // ==| || [B.3] EV_A1     ||
    }                                                                                                                // | || [B.3] EV_END    ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Automatically discovers and verifies every validator source file with zero drift.      : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Publishes curated root re-exports, sorted `Cargo.toml`/`cargo.slate`/`src/` walk : || [B.4] INTERMED  ||
// ||   :   and single-pass 8-hub rollup (`0xFF`) cleanly inside `class=rust_body.mod_hub`.                             : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-10 downward-DAG capstone body (`0x1000`) eliminating      : || [B.4] ENGINE    ||
// ||   :   hardcoded file arrays and redundant sub-leaf audit climbs cleanly ahead of Block 4.                         : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.mod_hub | archetype=split_orchestrator | subsystems=3 | zero_deps=true         : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri | schema_tier=standard                         : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ subsections=3 | groups=3                                                                      : || [B.4] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Library Capstone 4x4    | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Library Capstone 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]------------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.mod_hub : Rung-10 `src/lib.rs` capstone bench verifying all 8 downward hubs (`0xFF`).      | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 7 compile-time calipers pinning Rev 5, `0x1000`, `0xFF`, 8 seals & POD sizes.| || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : Flat `1x` `audit_library_invariants`, `run_self_audit` & `self_audit`.       | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `lib_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP` fault pointers.    | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Unit Suite  : 4-section `#[cfg(test)]` suite over invariants, missing dir, 62-col & audit. | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `lib_proof_sheet` (16B POD, 1x eval, Rung-10 baton `0x1000`).     | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`archetype=rust_mod_hub_qa`).          | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED (`0xFF`) | 0:AWAIT (partial) | -1:ROLLBACK (`E-CLI-0903`) | NULL:HALT (`E-CLI-0904`).  | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (7 Compile-Time Capstone Calipers) | Z=0 CALIBERS ]-------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks 7 compile-time assertions for Rev 5, `0x1000`, `0xFF`, all 8 hub seals & 12B/16B POD sizes.   | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees zero overlapping hub bits and compile-time closure of all 8 downward hubs before link.   | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Zero runtime cost; paired with `lib_static_proof()` cleanly inside `A.1.1`.                         | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static 8-Hub Disjointness, Seal & Layout Calipers ([MIN/REQ]) ]------------------------------------ | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Seven Compile-Time Capstone Calipers & Static Proof Latch ] - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(LIB_INTERFACE_REV == 5 && LIB_BATON_RUNG10 == 0x1000);                                       // ==| || [A.1] REV_PIN   ||
const _: () = assert!(LIB_HUB_COUNT == 8 && LIB_FULL_HUB_MASK == 0xFF);                                            // ==| || [A.1] HUB_PIN   ||
const _: () = assert!(                                                                                               // | || [A.1] DISJ_0    ||
    (LIB_BIT_ERROR + LIB_BIT_COMMON + LIB_BIT_CORE + LIB_BIT_RULES                                                   // | || [A.1] DISJ_1    ||
        + LIB_BIT_SCRIPTURE + LIB_BIT_FMT + LIB_BIT_AUDITORS + LIB_BIT_CLI) == LIB_FULL_HUB_MASK                     // | || [A.1] DISJ_2    ||
);                                                                                                                 // ==| || [A.1] DISJ_PIN  ||
const _: () = assert!(                                                                                               // | || [A.1] SLD_0     ||
    crate::error::ERROR_SEALED == 1 && crate::common::COMMON_SEALED == 1                                             // | || [A.1] SLD_1     ||
        && crate::core::CORE_SEALED == 1 && crate::rules::RULES_SEALED == 1                                          // | || [A.1] SLD_2     ||
        && crate::scripture::SCRIPTURE_SEALED == 1 && (crate::fmt::FMT_SEALED as u32) == 1                           // | || [A.1] SLD_3     ||
        && crate::auditors::AUDITORS_SEALED == 1 && crate::cli::CLI_SEALED == 1                                      // | || [A.1] SLD_4     ||
);                                                                                                                 // ==| || [A.1] SLD_PIN   ||
const _: () = assert!(std::mem::size_of::<LibFlightCard>() == 12);                                                 // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(std::mem::size_of::<LibProofSheet>() == 16);                                                 // ==| || [A.1] PS_SIZE   ||
const _: () = assert!(                                                                                               // | || [A.1] T4_OPEN   ||
    (LibStatus::Proceed as i8) == 1 && (LibStatus::Await as i8) == 0                                                 // | || [A.1] T4_POS    ||
        && (LibStatus::Rollback as i8) == -1 && (LibStatus::Halt as i8) == -2                                        // | || [A.1] T4_NEG    ||
);                                                                                                                 // ==| || [A.1] T4_PIN    ||
/**
 * Compile-time static proof latch certifying Rung-10 capstone invariants & 8 sealed hubs (`true`).
 *
 * # Arguments
 * Takes no arguments (`const fn`).
 *
 * # Returns
 * `true` iff Rev 5, `0x1000`, `0xFF`, all `8` hub seals (`== 1`), and 12B/16B POD sizes hold.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap).
 *
 * # Diagnostic & DAR Codes
 * `false` trips `[E-CLI-0904 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [A.1] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.1] MU_SP     ||
pub const fn lib_static_proof() -> bool {                                                                            // | || [A.1] FN_SP     ||
    LIB_INTERFACE_REV == 5                                                                                           // | || [A.1] SP_1      ||
        && LIB_BATON_RUNG10 == 0x1000                                                                                // | || [A.1] SP_2      ||
        && LIB_HUB_COUNT == 8                                                                                        // | || [A.1] SP_3      ||
        && LIB_FULL_HUB_MASK == 0xFF                                                                                 // | || [A.1] SP_4      ||
        && crate::error::ERROR_SEALED == 1                                                                           // | || [A.1] SP_5      ||
        && crate::common::COMMON_SEALED == 1                                                                         // | || [A.1] SP_6      ||
        && crate::core::CORE_SEALED == 1                                                                             // | || [A.1] SP_7      ||
        && crate::rules::RULES_SEALED == 1                                                                           // | || [A.1] SP_8      ||
        && crate::scripture::SCRIPTURE_SEALED == 1                                                                   // | || [A.1] SP_9      ||
        && (crate::fmt::FMT_SEALED as u32) == 1                                                                      // | || [A.1] SP_10     ||
        && crate::auditors::AUDITORS_SEALED == 1                                                                     // | || [A.1] SP_11     ||
        && crate::cli::CLI_SEALED == 1                                                                               // | || [A.1] SP_12     ||
        && std::mem::size_of::<LibFlightCard>() == 12                                                                // | || [A.1] SP_13     ||
        && std::mem::size_of::<LibProofSheet>() == 16                                                              // ==| || [A.1] SP_14     ||
}                                                                                                                    // | || [A.1] FN_SPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Flat 1x Hub Cascade & 4-Section Self-Audit) | Z=0 RUNTIME PROBE ]---+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Runs flat 1x-per-hub `audit_library_invariants()`, 4-section `run_self_audit()`, and `self_audit()`.| || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates O(2^k) leaf re-audits while verifying every crate source file & disk `rules/` parity.    | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Cascades the 8 domain hub self-audits once each, runs 4 ontological probes & walks live crate tree. | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Library Invariants Cascade & Full 4-Section Self-Audit ([MIN/REQ]) ]------------------------------- | || [A.2.1] PROBES  ||
// || | - - [ Group A.2.1.a: `audit_library_invariants`, `run_self_audit` & `self_audit` ] - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * Verifies library identity constants and cascades all `8` downward domain hub self-audits (`1x`).
 *
 * # Arguments
 * Takes no arguments; polls each downward domain hub self-audit strictly once (`1x`), plus local
 * Mode A `scripture_self_audit()` when `omni_has_local_cipher` is active.
 *
 * # Returns
 * `Ok(())` when crate markers and all `8` downward domain hubs clear cleanly.
 *
 * # Errors
 * Returns a static diagnostic string if static calipers, crate identity markers, or any downward
 * domain hub (`error`, `core`, `common`, `rules`, `scripture`, `fmt`, `auditors`, `cli`) fails.
 *
 * # Panics & Invariants
 * Never panics; non-destructive, zero redundant leaf re-climbs.
 *
 * # Diagnostic & DAR Codes
 * - Failure surfaces `[E-CLI-0904 | Tryte5 243/0xF3 Halt]` inside [`run_self_audit`].
 */                                                                                                                  // | || [A.2] DOC_INV   ||
pub fn audit_library_invariants() -> Result<(), &'static str> {                                                      // | || [A.2] FN_INV    ||
    if !lib_static_proof() {                                                                                         // | || [A.2] INV_SP0   ||
        return Err("LIB_STATIC_PROOF invariant violated: capstone calipers drifted");                                // | || [A.2] INV_SP1   ||
    }                                                                                                                // | || [A.2] INV_SPE   ||
    if CRATE_VERSION.is_empty() {                                                                                    // | || [A.2] INV_V0    ||
        return Err("CRATE_VERSION invariant violated: empty version string");                                        // | || [A.2] INV_V1    ||
    }                                                                                                                // | || [A.2] INV_VE    ||
    if !CRATE_STANDARD.contains("Rust 2024") || !CRATE_STANDARD.contains("OmniCode") {                               // | || [A.2] INV_S0    ||
        return Err("CRATE_STANDARD invariant violated: missing standard markers");                                   // | || [A.2] INV_S1    ||
    }                                                                                                                // | || [A.2] INV_SE    ||
    crate::error::error_self_audit()?;                                                                               // | || [A.2] HUB_1     ||
    core_self_audit()?;                                                                                              // | || [A.2] HUB_2     ||
    crate::common::common_self_audit()?;                                                                             // | || [A.2] HUB_3     ||
    rules_self_audit()?;                                                                                             // | || [A.2] HUB_4     ||
    crate::scripture::scripture_public_self_audit()?;                                                                // | || [A.2] HUB_5     ||
    #[cfg(omni_has_local_cipher)]                                                                                    // | || [A.2] HUB_5C0   ||
    crate::scripture::scripture_self_audit()?;                                                                       // | || [A.2] HUB_5C1   ||
    crate::fmt::fmt_self_audit()?;                                                                                   // | || [A.2] HUB_6     ||
    auditors_self_audit()?;                                                                                          // | || [A.2] HUB_7     ||
    crate::cli::cli_self_audit()                                                                                   // ==| || [A.2] HUB_8     ||
}                                                                                                                    // | || [A.2] FN_INVE   ||
/**
 * Runs all four ontological pre-flight sections across embedded fixtures, live crate sources, and
 * disk `validator/rules/` parity.
 *
 * # Arguments
 * Takes no arguments; executes Sec 1 (URL decode), Sec 2 (non-ASCII + 99-col tablet fault trap),
 * Sec 3 (zero-dep Cargo & ASCII guard), and Sec 4 (dynamic crate walk + disk `validator/rules/`).
 *
 * # Returns
 * Populated [`CheckReport`] carrying checked item counts, notes, traces, and coded DAR issues.
 *
 * # Panics & Invariants
 * Never panics; audits local `src/scripture/cipher.rs` automatically in Mode A and skips in Mode B.
 *
 * # Diagnostic & DAR Codes
 * - Invariant fail -> `[E-CLI-0904]` | probe fault -> `[E-CLI-0903]`.
 * - Read failure -> `[E-CLI-0901]` | disk rule drift -> `[E-CLI-0902]`.
 */                                                                                                                  // | || [A.2] DOC_RSA   ||
#[must_use]                                                                                                          // | || [A.2] MU_RSA    ||
pub fn run_self_audit() -> CheckReport {                                                                             // | || [A.2] FN_RSA    ||
    let mut report = CheckReport::default();                                                                         // | || [A.2] RSA_REP   ||
    if let Err(reason) = audit_library_invariants() {                                                                // | || [A.2] RSA_INV0  ||
        report.push_coded_error(                                                                                     // | || [A.2] RSA_INV1  ||
            Path::new("preflight.sec0.invariants"), None, DIAG_LIB_INVARIANTS_HALT, reason,                          // | || [A.2] RSA_INV2  ||
        );                                                                                                           // | || [A.2] RSA_INV3  ||
    }                                                                                                                // | || [A.2] RSA_INVE  ||
    let decoded = url_decode_ascii("%3CTRACK%200%3E%20%3A%20%7BA%2C%20B%7D");                                        // | || [A.2] RSA_S1    ||
    if decoded != "<TRACK 0> : {A, B}" {                                                                             // | || [A.2] RSA_S1C   ||
        report.push_coded_error(                                                                                     // | || [A.2] RSA_S1E0  ||
            Path::new("preflight.sec1.url"), None, DIAG_LIB_PREFLIGHT_ROLLBACK,                                      // | || [A.2] RSA_S1E1  ||
            format!("URL decoder drift: {decoded}"),                                                                 // | || [A.2] RSA_S1E2  ||
        );                                                                                                           // | || [A.2] RSA_S1E3  ||
    }                                                                                                                // | || [A.2] RSA_S1CE  ||
    report.items_checked += 1;                                                                                       // | || [A.2] RSA_S1N   ||
    let mut non_ascii_probe = CheckReport::default();                                                                // | || [A.2] RSA_S2A   ||
    audit_common_hygiene(                                                                                            // | || [A.2] RSA_S2B   ||
        Path::new("preflight.sec2.ascii"), b"BLOCK 1: \xE2\x80\x94", false, &mut non_ascii_probe,                    // | || [A.2] RSA_S2C   ||
    );                                                                                                               // | || [A.2] RSA_S2D   ||
    let bad_tablet_99 = format!(                                                                                     // | || [A.2] RSA_T0    ||
        "+{}+\n| BLOCK 1: METADATA | {} | [B1] METADATA        |\n+{}+",                                             // | || [A.2] RSA_T1    ||
        "=".repeat(98), "x".repeat(54), "=".repeat(98),                                                              // | || [A.2] RSA_T2    ||
    );                                                                                                               // | || [A.2] RSA_TE    ||
    let mut tablet_probe = CheckReport::default();                                                                   // | || [A.2] RSA_TP0   ||
    audit_tablet_content(                                                                                            // | || [A.2] RSA_TP1   ||
        Path::new("preflight.sec2.tablet"), bad_tablet_99.as_bytes(), &mut tablet_probe,                             // | || [A.2] RSA_TP2   ||
    );                                                                                                               // | || [A.2] RSA_TPE   ||
    if non_ascii_probe.error_count() == 0 || tablet_probe.error_count() == 0 {                                       // | || [A.2] RSA_S2CHK ||
        report.push_coded_error(                                                                                     // | || [A.2] RSA_S2E0  ||
            Path::new("preflight.sec2.faults"), None, DIAG_LIB_PREFLIGHT_ROLLBACK,                                   // | || [A.2] RSA_S2E1  ||
            "Fault inversion failed: non-ASCII octet or 99-col tablet wall escaped",                                 // | || [A.2] RSA_S2E2  ||
        );                                                                                                           // | || [A.2] RSA_S2E3  ||
    }                                                                                                                // | || [A.2] RSA_S2END ||
    report.items_checked += 1;                                                                                       // | || [A.2] RSA_S2N   ||
    let mut dep_probe = CheckReport::default();                                                                      // | || [A.2] RSA_S3A   ||
    let bad_cargo = concat!(                                                                                         // | || [A.2] RSA_S3B   ||
        "# BLOCK 1:\n# BLOCK 2:\n[dependencies]\nserde = \"1\"\n",                                                   // | || [A.2] RSA_S3C   ||
        "# BLOCK 3:\n# BLOCK 4:\n[package.metadata.audit]\n",                                                        // | || [A.2] RSA_S3D   ||
        "# BLOCK 5:\n[package.metadata.closing]\n",                                                                  // | || [A.2] RSA_S3E   ||
    );                                                                                                               // | || [A.2] RSA_S3F   ||
    audit_toml_content(Path::new("Cargo.toml"), bad_cargo.as_bytes(), &mut dep_probe);                               // | || [A.2] RSA_S3G   ||
    if dep_probe.error_count() == 0 || url_decode_ascii("guard_%80") != "guard_%80" {                                // | || [A.2] RSA_S3CHK ||
        report.push_coded_error(                                                                                     // | || [A.2] RSA_S3E0  ||
            Path::new("preflight.sec3.bounds"), None, DIAG_LIB_PREFLIGHT_ROLLBACK,                                   // | || [A.2] RSA_S3E1  ||
            "Invariant probe failed: dependency gate or ASCII %XX guard breached",                                   // | || [A.2] RSA_S3E2  ||
        );                                                                                                           // | || [A.2] RSA_S3E3  ||
    }                                                                                                                // | || [A.2] RSA_S3END ||
    report.items_checked += 1;                                                                                       // | || [A.2] RSA_S3N   ||
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));                                                        // | || [A.2] RSA_MDIR  ||
    audit_crate_sources(manifest_dir, &mut report);                                                                  // | || [A.2] RSA_WALK  ||
    let rules_dir = manifest_dir.join("../rules");                                                                   // | || [A.2] RSA_RDIR  ||
    if crate::rules::resolve_rule_file(&rules_dir, "structural_rulers", "toml").is_file() {                          // | || [A.2] RSA_RCHK  ||
        let (loaded, _src) =                                                                                         // | || [A.2] RSA_RL0   ||
            load_ruleset_from_dir_with(&rules_dir, full_auditor_rule_preaudit, &mut report);                         // | || [A.2] RSA_RL1   ||
        if loaded != RuleSet::builtin_rev5() {                                                                       // | || [A.2] RSA_RP0   ||
            report.push_coded_error(                                                                                 // | || [A.2] RSA_RP1   ||
                &rules_dir, None, DIAG_LIB_RULE_PARITY_DRIFT,                                                        // | || [A.2] RSA_RP2   ||
                "Disk rule parity check diverged from compiled builtin-rev5",                                        // | || [A.2] RSA_RP3   ||
            );                                                                                                       // | || [A.2] RSA_RP4   ||
        }                                                                                                            // | || [A.2] RSA_RPE   ||
    }                                                                                                                // | || [A.2] RSA_REND  ||
    report.notes.push("omnicheck passed all 4 ontological pre-flight sections".to_string());                         // | || [A.2] RSA_NOTE  ||
    report                                                                                                         // ==| || [A.2] RSA_RET   ||
}                                                                                                                    // | || [A.2] FN_RSAE   ||
/**
 * Binary convenience wrapper returning `Ok(())` when [`run_self_audit`] clears with `+1:PROCEED`.
 *
 * # Arguments
 * Takes no arguments; evaluates [`run_self_audit`] and inspects its T4 verdict.
 *
 * # Returns
 * `Ok(())` when `run_self_audit().verdict() == T4Verdict::Proceed`.
 *
 * # Errors
 * Returns `Err("omnicheck pre-flight self-audit failed")` on any blocking error.
 *
 * # Panics & Invariants
 * Never panics; non-destructive.
 *
 * # Diagnostic & DAR Codes
 * - Failure maps onto `[E-CLI-0903 | Tryte5 244/0xF4 Rollback]`.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn self_audit() -> Result<(), &'static str> {                                                                    // | || [A.2] FN_SA     ||
    if run_self_audit().verdict() == T4Verdict::Proceed {                                                            // | || [A.2] SA_CHK    ||
        Ok(())                                                                                                     // ==| || [A.2] SA_OK     ||
    } else {                                                                                                         // | || [A.2] SA_EL     ||
        Err("omnicheck pre-flight self-audit failed")                                                                // | || [A.2] SA_ERR    ||
    }                                                                                                                // | || [A.2] SA_END    ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Assertions, Signal Triad & DAR Map | AUDIT --> CLOSING ]----------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `lib_triad_gate` over `expected_mask` and pins 4-Signal Quad + `DAR_MAP` fault coordinates.    | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) when capstone invariants break before releasing Rung-10 baton `0x1000`.       | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `audit_library_invariants` then classifies `lib_active_hub_mask` against `expected_mask`.     | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Capstone Signal Triad Gate & DAR Coordinates ([STD]) ]--------------------------------------------- | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: `lib_triad_gate` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
/**
 * Runs the library capstone Signal Triad gate against `expected_mask`, returning [`LibStatus`].
 *
 * # Arguments
 * - `expected_mask`: Required non-zero 8-hub bitmask (normally `LIB_FULL_HUB_MASK == 0xFF`).
 *
 * # Returns
 * [`LibStatus::Halt`] on invariant failure or zero mask, else [`eval_lib_status`].
 *
 * # Panics & Invariants
 * Never panics; fails closed on invariant drift.
 *
 * # Diagnostic & DAR Codes
 * - `Halt` -> `[E-CLI-0904 | 243]` | `Rollback` -> `[E-CLI-0903 | 244]` | `Proceed` -> `246`.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] TG_MU     ||
pub fn lib_triad_gate(expected_mask: u32) -> LibStatus {                                                             // | || [A.3] TRIAD_FN  ||
    if audit_library_invariants().is_err() {                                                                         // | || [A.3] GATE_WIRE ||
        return LibStatus::Halt;                                                                                      // | || [A.3] HALT_RET  ||
    }                                                                                                                // | || [A.3] GATE_END  ||
    eval_lib_status(lib_active_hub_mask(), expected_mask)                                                          // ==| || [A.3] EVAL_RET  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Library Capstone Signal Semantics                   | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_hub_masks@R20 | A.2=audit_library_invariants@R10 | A.3=lib_triad_gate@R15 | A.4=lib_tests@R5 | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Four-Section Ontological Unit Suite | Z=0 UNIT_TESTS ]----------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Runs 4 inline `#[cfg(test)]` tests over 8-hub invariants, missing dir, 62-col card & full audit.    | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Certifies dynamic crate walking, 62-col card geometry, 16B Proof Sheet & `0x1000` baton commit.     | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]`; zero test symbols leak into Blocks 2, 3, or 5.              | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Inline Library Capstone Tests ([STD]) ]----------------------------------------------- | || [A.4.1] UNIT_MOD||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] ALLOW_IT  ||
mod tests {                                                                                                          // | || [A.4] MOD_OPEN  ||
    use super::*;                                                                                                    // | || [A.4] USE_SUPER ||
    #[test]                                                                                                          // | || [A.4] T1_ATTR   ||
    fn test_lib_sec1_always_pass_library_invariants_and_hub_mask() {                                                 // | || [A.4] SEC1_PASS ||
        assert!(lib_static_proof());                                                                                 // | || [A.4] T1_SP     ||
        assert!(audit_library_invariants().is_ok());                                                                 // | || [A.4] T1_INV    ||
        assert_eq!(CRATE_VERSION, "0.2.0");                                                                          // | || [A.4] T1_VER    ||
        assert!(CRATE_STANDARD.contains("Rev 5"));                                                                   // | || [A.4] T1_STD    ||
        assert_eq!(lib_active_hub_mask(), LIB_FULL_HUB_MASK);                                                        // | || [A.4] T1_MSK    ||
        assert_eq!(LIB_MODULE_ID, "omnicode.track7.validator.omnicheck.lib");                                        // | || [A.4] T1_ID     ||
    }                                                                                                                // | || [A.4] T1_END    ||
    #[test]                                                                                                          // | || [A.4] T2_ATTR   ||
    fn test_lib_sec2_never_fail_missing_manifest_dir_graceful() {                                                    // | || [A.4] SEC2_FAIL ||
        let mut r = CheckReport::default();                                                                          // | || [A.4] T2_REP    ||
        audit_crate_sources(Path::new("/nonexistent/omnicheck/manifest/root"), &mut r);                              // | || [A.4] T2_WLK    ||
        assert_eq!(r.error_count(), 5);                                                                              // | || [A.4] T2_ERR    ||
        assert_eq!(r.verdict(), T4Verdict::Rollback);                                                                // | || [A.4] T2_VER    ||
        assert_eq!(eval_lib_status(0, LIB_FULL_HUB_MASK), LibStatus::Rollback);                                      // | || [A.4] T2_RB     ||
        assert_eq!(lib_triad_gate(0), LibStatus::Halt);                                                              // | || [A.4] T2_HLT    ||
    }                                                                                                                // | || [A.4] T2_END    ||
    #[test]                                                                                                          // | || [A.4] T3_ATTR   ||
    fn test_lib_sec3_invariants_dump_card_geometry_60_inner_cols() {                                                 // | || [A.4] SEC3_INV  ||
        let ok_report = CheckReport { items_checked: 13, ..Default::default() };                                     // | || [A.4] T3_OKR    ||
        let ok_card = execute_omnicheck_dump_card(&ok_report);                                                       // | || [A.4] T3_OKC    ||
        assert!(ok_card.is_ascii());                                                                                 // | || [A.4] T3_OKA    ||
        assert!(ok_card.contains("READY (+1:PROCEED)"));                                                             // | || [A.4] T3_OKS    ||
        assert!(ok_card.contains("25 auditors"));                                                                    // | || [A.4] T3_OKG    ||
        assert!(ok_card.lines().all(|l| l.len() == 62));                                                             // | || [A.4] T3_OK62   ||
        let mut bad_report = CheckReport { items_checked: 1, ..Default::default() };                                 // | || [A.4] T3_BDR    ||
        bad_report.push_error(Path::new("bad.tablet"), Some(1), "column fracture");                                  // | || [A.4] T3_BDE    ||
        let bad_card = execute_omnicheck_dump_card(&bad_report);                                                     // | || [A.4] T3_BDC    ||
        assert!(bad_card.is_ascii());                                                                                // | || [A.4] T3_BDA    ||
        assert!(bad_card.contains("FAULT (-1:ROLLBACK)"));                                                           // | || [A.4] T3_BDS    ||
        assert!(bad_card.lines().all(|l| l.len() == 62));                                                            // | || [A.4] T3_BD62   ||
    }                                                                                                                // | || [A.4] T3_END    ||
    #[test]                                                                                                          // | || [A.4] T4_ATTR   ||
    fn test_lib_sec4_emergence_full_crate_self_audit_and_readiness() {                                               // | || [A.4] SEC4_EMER ||
        let r = run_self_audit();                                                                                    // | || [A.4] T4_RSA    ||
        assert_eq!(r.verdict(), T4Verdict::Proceed, "issues: {:?}", r.issues);                                       // | || [A.4] T4_VER    ||
        assert!(r.items_checked >= 150, "expected >=150 audited items, got {}", r.items_checked);                    // | || [A.4] T4_CNT    ||
        let ps = lib_proof_sheet(LIB_FULL_HUB_MASK);                                                                 // | || [A.4] T4_PS     ||
        assert_eq!(ps.earned_baton, LIB_BATON_RUNG10);                                                               // | || [A.4] T4_BTN    ||
        let card = lib_flight_card();                                                                                // | || [A.4] T4_CRD    ||
        assert_eq!(commit_lib_baton(&card), Ok(LIB_BATON_RUNG10));                                                   // | || [A.4] T4_CMT    ||
        assert!(auditors::is_auditors_suite_ready());                                                                // | || [A.4] T4_AUD    ||
        assert!(is_omnicheck_ready());                                                                               // | || [A.4] T4_RDY    ||
        assert_eq!(omnicheck_status(), "READY");                                                                     // | || [A.4] T4_STS    ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 16B Proof Sheet Synthesizer (1x Eval & `0x1000` Baton) | Z=0 PROOF SYNTHESIS ]------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `LibProofSheet` evaluating A.1..A.4 once (`1x`) and releasing Rung-10 `0x1000`.     | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Gives Block 5 `lib_flight_card` and downstream binaries O(1) capstone proof without re-climbs.      | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates calipers, 8-hub mask, expected-mask gate & seal once inside `A.5.1`.                      | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Capstone Proof Sheet Synthesizer ([STD]) ]------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `lib_proof_sheet` (16B POD) ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates Block 4 criteria once (`1x`) and synthesizes a 16-byte [`LibProofSheet`].
 *
 * # Arguments
 * - `expected_mask`: Required non-zero 8-hub bitmask (normally `LIB_FULL_HUB_MASK == 0xFF`).
 *
 * # Returns
 * Exact 16-byte [`LibProofSheet`] earning `0x1000` strictly when `validity > 0 && t4 >= 0`.
 *
 * # Panics & Invariants
 * Never panics; single-pass `1x` synthesis across all 8 hubs.
 *
 * # Diagnostic & DAR Codes
 * Encodes `0` on pass, `903` on rollback, or `904` on caliper/invariant/zero-mask halt.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn lib_proof_sheet(expected_mask: u32) -> LibProofSheet {                                                        // | || [A.5] FN_PS     ||
    let s1: i8 = if lib_static_proof() { 1 } else { -2 };                                                            // | || [A.5] PS_S1     ||
    let active = if s1 > 0 { lib_active_hub_mask() } else { 0 };                                                     // | || [A.5] PS_ACT    ||
    let s2: i8 = if s1 > 0 && eval_lib_status(active, LIB_FULL_HUB_MASK) == LibStatus::Proceed {                     // | || [A.5] PS_S2A    ||
        1                                                                                                            // | || [A.5] PS_S2B    ||
    } else {                                                                                                         // | || [A.5] PS_S2C    ||
        -2                                                                                                           // | || [A.5] PS_S2D    ||
    };                                                                                                               // | || [A.5] PS_S2E    ||
    let st = if s2 > 0 { eval_lib_status(active, expected_mask) } else { LibStatus::Halt };                          // | || [A.5] PS_ST     ||
    let s3 = st as i8;                                                                                               // | || [A.5] PS_S3     ||
    let s4: i8 = if s1 > 0 && s2 > 0 && s3 >= 0 && LIB_SEALED == 1 { s3 } else { s3.min(-1) };                       // | || [A.5] PS_S4     ||
    let mut mask: u16 = 0;                                                                                           // | || [A.5] PS_M0     ||
    if s1 >= 0 { mask |= 0x0001; }                                                                                   // | || [A.5] PS_M1     ||
    if s2 >= 0 { mask |= 0x0002; }                                                                                   // | || [A.5] PS_M2     ||
    if s3 >= 0 { mask |= 0x0004; }                                                                                   // | || [A.5] PS_M3     ||
    if s4 >= 0 { mask |= 0x0008; }                                                                                   // | || [A.5] PS_M4     ||
    let t4 = s1.min(s2).min(s3).min(s4);                                                                             // | || [A.5] PS_T4     ||
    let validity: i8 = if mask == 0x000F && t4 >= 0 { 1 }                                                            // | || [A.5] PS_VAL0   ||
        else if s1 <= 0 || s2 <= 0 { -2 } else { -1 };                                                               // | || [A.5] PS_VAL    ||
    let soundness: i8 = if validity == 1 && t4 == 1 { 1 }                                                            // | || [A.5] PS_SND0   ||
        else if validity == 1 && t4 == 0 { 0 } else { -1 };                                                          // | || [A.5] PS_SND    ||
    let esc: u16 = if validity > 0 { 0 }                                                                             // | || [A.5] PS_E0     ||
        else if st == LibStatus::Rollback { DIAG_LIB_PREFLIGHT_ROLLBACK.subcode }                                    // | || [A.5] PS_E1     ||
        else { DIAG_LIB_INVARIANTS_HALT.subcode };                                                                   // | || [A.5] PS_E2     ||
    let earned: u32 = if validity > 0 && t4 >= 0 { LIB_BATON_RUNG10 } else { 0 };                                    // | || [A.5] PS_BTN    ||
    LibProofSheet {                                                                                                  // | || [A.5] PS_R0     ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_R1     ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_R2     ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_R3     ||
    }                                                                                                              // ==| || [A.5] PS_RET    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms `omnicheck` verifies its own sources, rules, and all 8 subsystems cleanly.    : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs 7 compile-time calipers, flat 1x 8-hub cascade, dynamic walk & 4 tests.    : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-10 `rust_audit.mod_hub` certifying `0x1000` in 1x pass.   : || [A.6] ENGINE    ||
// ||   : @audit_contract class=rust_audit.mod_hub | archetype=rust_mod_hub_qa | domain=toolchain | subsystems=3        : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=7 | self_audit=true             : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ unit_tests=4 | four_sections=true | live_assertions=true | proof_sheet=true | dar_table=true : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ dar_cell=true | signal_triad=true | t4_tripwires=true | bounds_checked=true | zero_heap=false: || [A.6] CONTR_4   ||
// ||   : @audit_contract+ non_destructive=true | no_leak=true | audience=tri | schema_tier=standard                    : || [A.6] CONTR_5   ||
// ||   : @audit_contract+ subsections=5 | groups=5                                                                     : || [A.6] CONTR_6   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=rust_closing.mod_hub | role=mod_orchestrator | AUDIT --> CLOSING) | Z=0 PORT ]----+ || [C.0] INDEX     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Capstone Card : `lib_flight_card`, `is_omnicheck_ready`, `status` & 62-col dump.    | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors: Double-Rail, missing-hub mask, Tryte5 & DAR subcode projectors.     | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Capstone Seal : `LIB_MODULE_ID`, `LIB_SEALED = 1` & Block 4 A.5 proof reference.    | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate   : `can_commit_lib`, `commit_lib_baton` (`0x1000`) & @closing_contract.| || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rd: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.         | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich Capstone Flight Card, Readiness & 60-Col Dump Card | Z=0 EXEC ]-----------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Synthesizes 12B `LibFlightCard` (1x), readiness handshake & uniform 60-col inner-width dump card.   | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Gives binaries, REPLs, and Cockpit HUD panes one uniform readiness & telemetry surface offline.     | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `lib_flight_card` consumes `lib_proof_sheet`; `execute_omnicheck_dump_card` formats 62-col lines.   | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Capstone Flight Card, Readiness Handshake & 62-Col Dump Card ([MIN/REQ]) ]------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: `lib_flight_card`, `is_omnicheck_ready`, `omnicheck_status` & `execute_*_dump_card` ] - -  | || [GRP] C.1.1.a   ||
/**
 * Populates a 12-byte stack [`LibFlightCard`] from Block 4 `A.5` [`lib_proof_sheet`] (`1x`).
 *
 * # Arguments
 * Takes no arguments; evaluates `lib_proof_sheet(LIB_FULL_HUB_MASK)` (`0xFF`) strictly once (`1x`).
 *
 * # Returns
 * Exact 12-byte [`LibFlightCard`] packing `active_mask`, `expected_mask = 0xFF`, Double-Rail,
 * `hub_count = 8`, and `reserved = 0`.
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation.
 *
 * # Diagnostic & DAR Codes
 * - Full `0xFF` -> `Tryte5 246` | empty -> `[E-CLI-0903]` | halt -> `[E-CLI-0904]`.
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn lib_flight_card() -> LibFlightCard {                                                                          // | || [C.1] FN_FC     ||
    let ps = lib_proof_sheet(LIB_FULL_HUB_MASK);                                                                     // | || [C.1] FC_PS     ||
    let active = if ps.earned_baton == LIB_BATON_RUNG10 && ps.t4_verdict == 1 {                                      // | || [C.1] FC_ACTA   ||
        LIB_FULL_HUB_MASK                                                                                            // | || [C.1] FC_ACTB   ||
    } else {                                                                                                         // | || [C.1] FC_ACTC   ||
        lib_active_hub_mask()                                                                                        // | || [C.1] FC_ACTD   ||
    };                                                                                                               // | || [C.1] FC_ACTE   ||
    LibFlightCard {                                                                                                  // | || [C.1] FC_LIT    ||
        active_mask: active,                                                                                         // | || [C.1] FC_AM     ||
        expected_mask: LIB_FULL_HUB_MASK,                                                                            // | || [C.1] FC_EM     ||
        macro_cpi: ps.sec2_validate,                                                                                 // | || [C.1] FC_MC     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_MS     ||
        hub_count: LIB_HUB_COUNT,                                                                                    // | || [C.1] FC_CNT    ||
        reserved: 0,                                                                                                 // | || [C.1] FC_PAD    ||
    }                                                                                                                // | || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when the validator passes all 4 internal pre-flight sections cleanly.
 *
 * # Arguments
 * Takes no arguments; executes [`self_audit`] across all 8 hubs, crate sources & rules parity.
 *
 * # Returns
 * `true` when `self_audit().is_ok()`, else `false`.
 *
 * # Panics & Invariants
 * Never panics; non-destructive.
 *
 * # Diagnostic & DAR Codes
 * - `true` -> `Tryte5 246` | `false` -> `[E-CLI-0901..0904]`.
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_omnicheck_ready() -> bool {                                                                                // | || [C.1] FN_RDY    ||
    self_audit().is_ok()                                                                                             // | || [C.1] RDY_B     ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for lightweight telemetry dashboards.
 *
 * # Arguments
 * Takes no arguments; inspects [`is_omnicheck_ready`].
 *
 * # Returns
 * Static ASCII readiness label `"READY"` or `"UNAVAILABLE"`.
 *
 * # Panics & Invariants
 * Never panics.
 *
 * # Diagnostic & DAR Codes
 * - `"READY"` -> `Tryte5 246` | `"UNAVAILABLE"` -> `[E-CLI-0901..0904]`.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn omnicheck_status() -> &'static str {                                                                          // | || [C.1] FN_STS    ||
    if is_omnicheck_ready() { "READY" } else { "UNAVAILABLE" }                                                       // | || [C.1] STS_B     ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
/**
 * Formats a fixed 60-column inner-width (62-col total) ASCII telemetry card for `omnicheck`.
 *
 * Mirrors the uniform 60-column diagnostic card convention shared across Cornerstone
 * (`log_execute_dump_card`) and FaithNet (`ExecuteSerialDumpCard`) for terminal & Cockpit HUDs.
 *
 * # Arguments
 * - `report`: Completed [`CheckReport`] carrying checked counts, errors, and T4 verdict.
 *
 * # Returns
 * Pure 7-bit ASCII card where every line measures exactly `62` visible columns.
 *
 * # Panics & Invariants
 * Never panics; pure in-memory formatting with zero `\` line continuations.
 *
 * # Diagnostic & DAR Codes
 * - `T4Verdict::Proceed` -> `"READY (+1:PROCEED)"` | fault -> `"FAULT (-1:ROLLBACK)"`.
 */                                                                                                                  // | || [C.1] DOC_DMP   ||
#[must_use]                                                                                                          // | || [C.1] MU_DMP    ||
pub fn execute_omnicheck_dump_card(report: &CheckReport) -> String {                                                 // | || [C.1] FN_DMP    ||
    let status = if report.verdict() == T4Verdict::Proceed {                                                         // | || [C.1] DMP_S0    ||
        "READY (+1:PROCEED)"                                                                                         // | || [C.1] DMP_S1    ||
    } else {                                                                                                         // | || [C.1] DMP_S2    ||
        "FAULT (-1:ROLLBACK)"                                                                                        // | || [C.1] DMP_S3    ||
    };                                                                                                               // | || [C.1] DMP_SE    ||
    let counts = format!("{} checked / {} err", report.items_checked, report.error_count());                         // | || [C.1] DMP_CNT   ||
    format!(                                                                                                         // | || [C.1] DMP_F0    ||
        concat!(                                                                                                     // | || [C.1] DMP_C0    ||
            "+------------------------------------------------------------+\n",                                      // | || [C.1] DMP_C1    ||
            "| {:<58} |\n",                                                                                          // | || [C.1] DMP_C2    ||
            "+------------------------------------------------------------+\n",                                      // | || [C.1] DMP_C3    ||
            "| Module:   {:<48} |\n",                                                                                // | || [C.1] DMP_C4    ||
            "| Rulers:   {:<48} |\n",                                                                                // | || [C.1] DMP_C5    ||
            "| Gates:    {:<48} |\n",                                                                                // | || [C.1] DMP_C6    ||
            "| Audit:    {:<48} |\n",                                                                                // | || [C.1] DMP_C7    ||
            "| Verdict:  {:<48} |\n",                                                                                // | || [C.1] DMP_C8    ||
            "+------------------------------------------------------------+",                                        // | || [C.1] DMP_C9    ||
        ),                                                                                                           // | || [C.1] DMP_CE    ||
        "OMNICODE TRACK 7 OMNICHECK VALIDATOR CARD",                                                                 // | || [C.1] DMP_A1    ||
        "omnicode.track7.validator.omnicheck",                                                                       // | || [C.1] DMP_A2    ||
        "7-bit ASCII | 5-Block | [80, 100, 143+1] cols",                                                             // | || [C.1] DMP_A3    ||
        "25 auditors | 27 fmt | seal V2 | tablet | track",                                                           // | || [C.1] DMP_A4    ||
        counts,                                                                                                      // | || [C.1] DMP_A5    ||
        status,                                                                                                      // | || [C.1] DMP_A6    ||
    )                                                                                                              // ==| || [C.1] DMP_RET   ||
}                                                                                                                    // | || [C.1] FN_DMPE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Live Double-Rail DAR Projectors | Z=0 PROJECT ]--------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `LibFlightCard` onto 4 safe-stop exits, missing-hub mask, Tryte5 & DAR subcodes.           | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe stopping pinpoints any unready hub bit (`0x01..0x80`) instead of masking partial closure.      | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` projectors using `Tryte5Trunk` and `DIAG_LIB_*` cleanly inside `C.2.1`.             | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Live DAR Projectors ([MIN/REQ]) ]------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits, Missing-Hub Mask & Tryte5/Subcode Projectors ] - - - - - - - - - - - -   | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( All 8 hubs active (`0xFF`); Rung-10 capstone baton `0x1000` earned cleanly )        | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Partial hub subset resting calmly; missing hub bits exposed via missing_mask )      | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Zero active hubs or self-audit fault (`E-CLI-0903`) -> Closing <-- Audit )          | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Broken capstone invariants (`E-CLI-0904`) locks library capstone closed )           | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects a [`LibFlightCard`] onto its Double-Rail `Macro CPI- : Micro -SI` posture string.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`LibFlightCard`].
 *
 * # Returns
 * `"TRIP:HALT"`, `"THROW:ROLLBACK"`, `"CLEAR:AWAIT"`, or `"CLEAR:PROCEED"`.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap).
 *
 * # Diagnostic & DAR Codes
 * - `"TRIP:HALT"` -> `0904` | `"THROW:ROLLBACK"` -> `0903` | `"CLEAR:*"` -> `246/245`.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_lib_rail_label(card: &LibFlightCard) -> &'static str {                                          // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= (LibStatus::Halt as i8) {                                             // | || [C.2] PRL_H     ||
        "TRIP:HALT"                                                                                                  // | || [C.2] PRL_HR    ||
    } else if card.micro_si == (LibStatus::Rollback as i8) {                                                         // | || [C.2] PRL_R     ||
        "THROW:ROLLBACK"                                                                                             // | || [C.2] PRL_RR    ||
    } else if card.micro_si == (LibStatus::Await as i8) {                                                            // | || [C.2] PRL_A     ||
        "CLEAR:AWAIT"                                                                                                // | || [C.2] PRL_AR    ||
    } else {                                                                                                         // | || [C.2] PRL_P     ||
        "CLEAR:PROCEED"                                                                                            // ==| || [C.2] PRL_PR    ||
    }                                                                                                                // | || [C.2] PRL_END   ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Returns the exact bitmask of expected domain hubs (`0x01..0x80`) missing from `card`.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`LibFlightCard`].
 *
 * # Returns
 * Bitmask `card.expected_mask & !card.active_mask` (`0` when all `8` hubs are active).
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap).
 *
 * # Diagnostic & DAR Codes
 * - `0` -> `Tryte5 246` | non-zero -> pinpoints missing domain hub cleanly.
 */                                                                                                                  // | || [C.2] DOC_PMM   ||
#[must_use]                                                                                                          // | || [C.2] MU_PMM    ||
pub const fn project_lib_missing_mask(card: &LibFlightCard) -> u32 {                                                 // | || [C.2] FN_PMM    ||
    card.expected_mask & !card.active_mask                                                                         // ==| || [C.2] PMM_RET   ||
}                                                                                                                    // | || [C.2] FN_PMME   ||
/**
 * Projects a [`LibFlightCard`] onto its Track 0 aligned Tryte5 sentinel octet (`243..=246`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`LibFlightCard`].
 *
 * # Returns
 * Raw Tryte5 sentinel byte from [`Tryte5Trunk`] (`243`, `244`, `245`, or `246`).
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap).
 *
 * # Diagnostic & DAR Codes
 * - `246`/`245` Proceed/Await | `244` `[E-CLI-0903]` | `243` `[E-CLI-0904]`.
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_lib_tryte5(card: &LibFlightCard) -> u8 {                                                        // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= 0 || card.micro_si <= (LibStatus::Halt as i8) {                                             // | || [C.2] PT5_H     ||
        Tryte5Trunk::Halt as u8                                                                                      // | || [C.2] PT5_HR    ||
    } else if card.micro_si == (LibStatus::Rollback as i8) {                                                         // | || [C.2] PT5_R     ||
        Tryte5Trunk::Rollback as u8                                                                                  // | || [C.2] PT5_RR    ||
    } else if card.micro_si == (LibStatus::Await as i8) {                                                            // | || [C.2] PT5_A     ||
        Tryte5Trunk::Await as u8                                                                                     // | || [C.2] PT5_AR    ||
    } else {                                                                                                         // | || [C.2] PT5_P     ||
        Tryte5Trunk::Proceed as u8                                                                                 // ==| || [C.2] PT5_PR    ||
    }                                                                                                                // | || [C.2] PT5_END   ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
/**
 * Projects a [`LibFlightCard`] onto its numeric Rung-10 DAR subcode (`0`, `903`, or `904`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`LibFlightCard`].
 *
 * # Returns
 * `0` (`Proceed`/`Await`), `903` (`Rollback`), or `904` (`Halt`).
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap).
 *
 * # Diagnostic & DAR Codes
 * Binds `DIAG_LIB_PREFLIGHT_ROLLBACK` and `DIAG_LIB_INVARIANTS_HALT` cleanly.
 */                                                                                                                  // | || [C.2] DOC_SUB   ||
#[must_use]                                                                                                          // | || [C.2] MU_SUB    ||
pub const fn project_lib_subcode(card: &LibFlightCard) -> u16 {                                                      // | || [C.2] FN_SUB    ||
    if card.macro_cpi <= 0 || card.micro_si <= (LibStatus::Halt as i8) {                                             // | || [C.2] SUB_H     ||
        DIAG_LIB_INVARIANTS_HALT.subcode                                                                             // | || [C.2] SUB_HR    ||
    } else if card.micro_si == (LibStatus::Rollback as i8) {                                                         // | || [C.2] SUB_R     ||
        DIAG_LIB_PREFLIGHT_ROLLBACK.subcode                                                                          // | || [C.2] SUB_RR    ||
    } else {                                                                                                         // | || [C.2] SUB_P     ||
        0                                                                                                          // ==| || [C.2] SUB_PR    ||
    }                                                                                                                // | || [C.2] SUB_END   ||
}                                                                                                                    // | || [C.2] FN_SUBE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Capstone Identity Seal & Earned Joint Baton | Z=0 RECORD ]--------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `LIB_MODULE_ID` matching Block 1 `@id` and `LIB_SEALED = 1` earned joint baton constant.  | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives binaries and 4-tier tests an O(1) compile-time baton and canonical crate-root identity tag.   | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of `C.4` `[COMMIT]`.       | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Capstone Identity Constant & Joint Baton ([MIN/REQ]) ]--------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Crate-Root ID & Joint Baton ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
/**
 * Canonical library root identifier emitted by diagnostic tooling (matches Block 1 `@id`).
 *
 * # Value & Invariants
 * Guaranteed non-empty ASCII crate-root identifier verified by [`can_commit_lib`].
 *
 * # Diagnostic & DAR Codes
 * Empty identifier fails Commit Law under `[E-CLI-0904 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.3] DOC_ID    ||
pub const LIB_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.lib";                                           // | || [C.3] SEAL_ID   ||
/**
 * Earned compile-time joint baton certifying Rung-10 8-hub library capstone closure (`1`).
 *
 * # Value & Invariants
 * Pinned strictly to `1` for O(1) compile-time checks by binaries and 4-tier test suites.
 *
 * # Diagnostic & DAR Codes
 * Any value other than `1` fails Commit Law under `[E-CLI-0904 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.3] DOC_SLD   ||
pub const LIB_SEALED: u32 = 1;                                                                                     // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Capstone Commit Gate & @closing_contract | Z=0 COMMIT ]--------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law in live `const fn` (`can_commit_lib` & `commit_lib_baton`) + @closing_contract. | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Releases Rung-10 baton `0x1000` ONLY when all 8 downward hubs clear `LIB_FULL_HUB_MASK` (`0xFF`).   | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_lib` checks POD pins in `const fn`; `commit_lib_baton` returns `Result<u32, LibStatus>`.| || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic Rung-10 Baton Releaser ([STD]) ]------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On Predicate & Atomic Baton Gate ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release Rung-10 baton `0x1000`.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`LibFlightCard`].
 *
 * # Returns
 * `true` strictly when `LIB_SEALED == 1`, `expected_mask == LIB_FULL_HUB_MASK`,
 * `project_lib_missing_mask(card) == 0`, `macro_cpi > 0`, `micro_si == Proceed` & `reserved == 0`.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap).
 *
 * # Diagnostic & DAR Codes
 * - `true` -> `0x1000` eligible | `false` -> `[E-CLI-0903..0904]`.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_lib(card: &LibFlightCard) -> bool {                                                          // | || [C.4] FN_CAN    ||
    LIB_SEALED == 1                                                                                                  // | || [C.4] CAN_SLD   ||
        && !LIB_MODULE_ID.is_empty()                                                                                 // | || [C.4] CAN_ID    ||
        && card.expected_mask == LIB_FULL_HUB_MASK                                                                   // | || [C.4] CAN_EXP   ||
        && project_lib_missing_mask(card) == 0                                                                       // | || [C.4] CAN_MISS  ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_MC    ||
        && card.micro_si == (LibStatus::Proceed as i8)                                                               // | || [C.4] CAN_MS    ||
        && card.reserved == 0                                                                                      // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_lib`] before releasing crate Rung-10 baton `0x1000`.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`LibFlightCard`].
 *
 * # Returns
 * `Ok(LIB_BATON_RUNG10)` (`0x1000`) strictly when [`can_commit_lib`] holds.
 *
 * # Errors
 * Returns `Err(LibStatus::Halt)`, `Err(LibStatus::Await)`, or `Err(LibStatus::Rollback)`.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap).
 *
 * # Diagnostic & DAR Codes
 * - `Ok(0x1000)` -> `Tryte5 246` | `Err(Rollback)` -> `E-CLI-0903` | `Err(Halt)` -> `E-CLI-0904`.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_lib_baton(card: &LibFlightCard) -> Result<u32, LibStatus> {                                      // | || [C.4] FN_CMT    ||
    if !can_commit_lib(card) {                                                                                       // | || [C.4] CMT_CHK   ||
        if card.macro_cpi <= 0 || card.micro_si <= (LibStatus::Halt as i8) {                                         // | || [C.4] CMT_H     ||
            return Err(LibStatus::Halt);                                                                             // | || [C.4] CMT_HE    ||
        }                                                                                                            // | || [C.4] CMT_HEND  ||
        if card.micro_si == (LibStatus::Await as i8) {                                                               // | || [C.4] CMT_A     ||
            return Err(LibStatus::Await);                                                                            // | || [C.4] CMT_AE    ||
        }                                                                                                            // | || [C.4] CMT_AEND  ||
        return Err(LibStatus::Rollback);                                                                             // | || [C.4] CMT_RE    ||
    }                                                                                                                // | || [C.4] CMT_CE    ||
    Ok(LIB_BATON_RUNG10)                                                                                           // ==| || [C.4] CMT_OK    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL back to Block 1 ruler.      | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.mod_hub | archetype=split_orchestrator | role=mod_orchestrator             | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=fn_exec | flight_card=true | readiness_probe=true | module_id=true                 | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ zero_heap=false | no_leak=true | audience=tri | schema_tier=standard                         | || [C.4] CONTR_5   ||
// || | @closing_contract+ subsections=4 | groups=4                                                                     | || [C.4] CONTR_6   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Confirms all 8 validator subsystems stand ready behind one uniform status card.        : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes `lib_flight_card`, `is_omnicheck_ready`, `execute_omnicheck_dump_card`,: || [C.5] INTERMED  ||
// ||   :   `LIB_MODULE_ID` & `LIB_SEALED = 1` uniting 23 auditors, 24 fmt profiles, V2 seals & 32 CLI verbs.           : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-10 `rust_closing.mod_hub` port committing `0x1000` into   : || [C.5] ENGINE    ||
// ||   :   `main.rs`, `bin/omnitool.rs` & 4-tier tests via 12B Flight Card & derived ALGO-02 V2 3rd key.               : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : All 8 hubs (`0xFF`) & self-audit pass; 12B card commits `0x1000`.          : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Partial hub rollout rests calmly; missing hub bits exposed cleanly.        : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Self-audit or zero-hub fault routes cleanly to `E-CLI-0903` triage.        : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken capstone invariants (`E-CLI-0904`) lock Rung-10 capstone closed.    : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key 2 Chronicles 8:16 (open:WEB) [C46.186[+-++-]]                                            : || [C.5] 3RD_KEY   ||
// ||   :   "Now all the work of Solomon was prepared to the day of the foundation of the house of Yahweh, and          : || [C.5] 3RD_TXT   ||
// ||   :   until it was finished. [So] the house of Yahweh was completed."                                             : || [C.5] 3RD_TXT2  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
