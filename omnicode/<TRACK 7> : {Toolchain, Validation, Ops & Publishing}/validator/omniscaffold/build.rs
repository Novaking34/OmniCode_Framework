// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 7 Scaffold Build Probe (`build.rs`)| [Z:+1] META   || [Z:+1] METADATA ||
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
// || | @file          validator/omniscaffold/build.rs                                                                  | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omniscaffold.build                                                     | || [M.2] ID        ||
// || | @group         track7.validator.omniscaffold                                                                    | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung 0 - Cargo Build-Time Template Directory & Foundation Probe                          | || [M.2] LAYER     ||
// || | @archetype     rust_bin | operational | std_only | zero_deps | zero_unsafe | tier_1_working                     | || [M.2] KIND      ||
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
// || | @role          Probe `../templates/` 21-Family Anchor & Rung 0..9 Foundation (`0x03FF`) at Cargo Build Time     | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-0 Build Binary)                              | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | zero_heap | repr_c                                | || [M.5] PROFILE   ||
// || | @scale         O(F) path-existence probe across 21 template family dirs and Rung 1..9 crate modules             | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=1 (Dir Probe) | IDEAL=21 (Families) | MAX=4 (T4)                            | || [EXT] ENVELOPE  ||
// || | @tags          domain:build class:rust_metadata.bin schema_tier:standard                                        | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         probes: ../templates/ (21 dirs) + src/{error..cli} | emits: OMNI_SCAFFOLD_FOUNDATION_MASK        | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Read-only metadata probe: never reads secrets, `.env*`, or `cipher.rs` at build time.         | || [M.6] INVAR 2   ||
// || |                3. Emits Cargo directives strictly via Block 5 C.4 atomic commit gate on `>= 0:AWAIT` only.      | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Isaiah 41:7                                                                                    : || [Z:-1] KJV (0)  ||
// ||   :   "So the carpenter encouraged the goldsmith... and he fastened it with nails, that it should not be moved."  : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Isaiah 44:13                                                                                   : || [Z:-1] WEB (+1) ||
// ||   :   "The carpenter stretches out a line. He marks it out with a pencil. He shapes it with planes."              : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C75.233[++0++]] (Isaiah 41:7) | [C76.78[-+++-]] (Isaiah 44:13) dual-witness coordinates       : || [Z:-1] ANCHOR   ||
// ||   : @principle     A disciplined build probe verifies template anchors and module lines before compilation runs   : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:1ef692dbf6aa52f50bd9ad9c:83d42f1f1c4ad56b7f77d17d7fce7b1bfbce54a160cc748d      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Checks that all 21 living template folders exist alongside `omniscaffold` before     : || [M.8] HUMAN     ||
// ||   :     compiling so stamped files always pull real, up-to-date OmniCode blueprints cleanly.                      : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Stands as Rung 0 (`0x0001`) of `src/registry.toml`, emitting `rerun-if-changed`: || [M.8] INTERMED  ||
// ||   :     and `OMNI_SCAFFOLD_FOUNDATION_MASK` via active Block 5 C.2 projection and C.4 commit gates.               : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Zero-dep, zero-unsafe, zero-heap Rust 2024 `rust_*.bin` build script  : || [M.8] ENGINE    ||
// ||   :     enforcing Sandwich preflight (`ScaffoldBuildCard`), Tryte5 error-coded docstrings & ALGO-02 V2 closure.   : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.bin | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, bounded Rust ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.      : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Scaffold Build Probe & Exit Pins  | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Bin Doc | O.2 Std Import | O.3 Probe Pins | O.4 Card POD | O.5 Model | O.6 Gate || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Scaffold Build Binary Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-----+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.bin : Thin std-only Cargo build binary probing `../templates/` & Rung 0..9 files.       | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Binary Module Rustdoc  : Multi-line `/*! ... */` docs with Tryte5 `SCAF` build codes.      | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Thin Std-Only Firewall : Strictly `std::path::Path` & `std::process::ExitCode` imports.    | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Immutable Probe Pins   : Rev 5, exits, Rung 0..9 bitmasks, 21 family dirs & Cargo keys.    | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Status, Card & Proof   : `ScaffoldBuildStatus`, 12B `ScaffoldBuildCard` & 16B ProofSheet.  | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Posture : Everyday/Intermediate/Systems model + verified `@intake_posture`. | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Thin Build Script Documentation | Z=0 THRESHOLD ]------------------------------------------------------+ || [O.1] BIN_DOC   ||
// || | DOC: WHAT - Documents `build.rs`, `../templates/` probing, and Rung-0 Tryte5 diagnostic codes via `/*! ... */`. | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Full rustdoc makes `build.rs` self-describing for humans, IDEs, and CPI-SI DAR agents alike.        | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Uses Option A multi-line docstring window (`/*!` .. ` */` on rail) keeping `cargo doc` clean.       | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Option A Binary Documentation ([MIN/REQ]) ]------------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Inner Build-Script Crate Documentation ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/*!
 * Cargo build script probing `../templates/` (21 living schema families) and Rung 1..9 modules.
 *
 * # For Everyday Builders & Non-Programmers
 * Verifies that OmniCode's 21 template folders sit alongside `omniscaffold` before compiling so
 * every stamped file starts from a verified blueprint.
 *
 * # For Systems Programmers & CPI-SI DAR Agents
 * Stands as Rung `0` (`0x0001`) in `src/registry.toml`, guarding Rungs `1..9` (`0x03FF`) with
 * zero heap allocation, zero `unsafe`, and zero secret reads.
 *
 * # Diagnostic & DAR Codes
 * - `[I-SCAF-0001 | Tryte5 246/0xF6 Proceed    | +1:PROCEED | exit 0]`: Templates + `0x03FF` ok.
 * - `[I-SCAF-0002 | Tryte5 245/0xF5 Await      | 0:AWAIT    | exit 0]`: Partial stage standby.
 * - `[E-SCAF-0003 | Tryte5 248/0xF8 TrapBus    | -1:ROLLBACK| exit 1]`: Template dir missing.
 * - `[E-SCAF-0004 | Tryte5 243/0xF3 Halt       | NULL:HALT  | exit 2]`: Preflight tripwire.
 */                                                                                                                  // | || [O.1] BIN_DOC   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Thin Std-Only Import Firewall | Z=0 FIREWALL ]---------------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits strictly `std::path::Path` and `std::process::ExitCode` with zero third-party crates.        | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Zero external build dependencies and zero `unsafe` keep offline Cargo builds fast and deterministic.| || [O.2] DOC_WHY   ||
// || | DOC: HOW  - All `use` declarations remain confined to O.2 (`O.2.1`) with zero leakage into later blocks.        | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard Path & Process Exit Import Boundary ([MIN/REQ]) ]----------------------------------------- | || [O.2.1] STD_FW  ||
// || | - - [ Group O.2.1.a: Zero-Dep Standard Path & ExitCode Bindings ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
use std::path::Path;                                                                                                 // | || [O.2] USE_PATH  ||
use std::process::ExitCode;                                                                                        // ==| || [O.2] USE_EXIT  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Build Interface, Exit-Code, Family & Rung Pins | Z=0 PINS ]----------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, POSIX exits (`0/1/2`), Rung 0..9 mask (`0x03FF`) & the 21 template family names.       | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Prevents silent template-dir or rung-mask drift between Rung 0 (`build.rs`) and `src/catalog/`.     | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Verified compile-time in Block 4 `A.1` const calipers before Block 5 `main()` can compile.          | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Interface Revision, Exit Codes, Rung Mask & 21 Families ([MIN/REQ]) ]------------------------------ | || [O.3.1] EXIT_PN ||
// || | - - [ Group O.3.1.a: Rev 5, POSIX Exits, Baton Mask & Template Anchors ] - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * Cargo build-script interface ABI revision pin (`Rev 5`).
 *
 * # Value & Invariants
 * Fixed at `5` (`u32`) and checked compile-time in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * Mismatch fails `[E-SCAF-0004 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const BUILD_INTERFACE_REV: u32 = 5;                                                                            // ==| || [PIN] REV=5     ||
/**
 * POSIX exit code for clean `+1:PROCEED` and `0:AWAIT` build probes (`0`).
 *
 * # Value & Invariants
 * Fixed at `0` (`u8`).
 *
 * # Diagnostic & DAR Codes
 * Maps `[I-SCAF-0001 | 246]` and `[I-SCAF-0002 | 245]` cleanly.
 */                                                                                                                  // | || [O.3] DOC_EX0   ||
pub const BUILD_EXIT_OK: u8 = 0;                                                                                     // | || [PIN] EXIT_0    ||
/**
 * POSIX exit code for recoverable `-1:ROLLBACK` probe misses (`1`).
 *
 * # Value & Invariants
 * Fixed at `1` (`u8`).
 *
 * # Diagnostic & DAR Codes
 * Maps `[E-SCAF-0003 | Tryte5 248/0xF8 TrapBus]`.
 */                                                                                                                  // | || [O.3] DOC_EX1   ||
pub const BUILD_EXIT_ROLLBACK: u8 = 1;                                                                               // | || [PIN] EXIT_1    ||
/**
 * POSIX exit code for fail-closed `NULL:HALT` tripwires (`2`).
 *
 * # Value & Invariants
 * Fixed at `2` (`u8`).
 *
 * # Diagnostic & DAR Codes
 * Maps `[E-SCAF-0004 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.3] DOC_EX2   ||
pub const BUILD_EXIT_HALT: u8 = 2;                                                                                   // | || [PIN] EXIT_2    ||
/**
 * Earned full-crate baton mask spanning Rungs `0..=9` (`0x03FF`).
 *
 * # Value & Invariants
 * Fixed at `0x03FF` (`u32`) matching `src/registry.toml`.
 *
 * # Diagnostic & DAR Codes
 * Released on `[I-SCAF-0001 | Tryte5 246/0xF6 Proceed]`.
 */                                                                                                                  // | || [O.3] DOC_MSK   ||
pub const SCAFFOLD_FOUNDATION_MASK: u32 = 0x03FF;                                                                    // | || [PIN] MASK      ||
/**
 * Relative path from `validator/omniscaffold/` to `validator/templates/`.
 *
 * # Value & Invariants
 * Fixed at `"../templates"`; never traverses above Track 7 `validator/`.
 *
 * # Diagnostic & DAR Codes
 * Missing path yields `[I-SCAF-0002 | 245]` standby or `[E-SCAF-0003 | 248]`.
 */                                                                                                                  // | || [O.3] DOC_TPL   ||
pub const TEMPLATES_REL_DIR: &str = "../templates";                                                                  // | || [PIN] TPL_DIR   ||
/**
 * Expected living template family directory count (`21`).
 *
 * # Value & Invariants
 * Matches the 21 folders under `validator/templates/`.
 *
 * # Diagnostic & DAR Codes
 * Verified by [`probe_templates_dir`] under `[I-SCAF-0001]`.
 */                                                                                                                  // | || [O.3] DOC_FAM   ||
pub const EXPECTED_TEMPLATE_FAMILIES: usize = 21;                                                                    // | || [PIN] FAM_21    ||
/**
 * Canonical 21 template family folder names under `validator/templates/`.
 *
 * # Value & Invariants
 * Sorted ASCII slice of length `EXPECTED_TEMPLATE_FAMILIES` (`21`).
 *
 * # Diagnostic & DAR Codes
 * Any missing family lowers count below `21` (`[I-SCAF-0002]` / `[E-SCAF-0003]`).
 */                                                                                                                  // | || [O.3] DOC_LIST  ||
pub const TEMPLATE_FAMILY_DIRS: [&str; EXPECTED_TEMPLATE_FAMILIES] = [                                               // | || [O.3] FAM_0     ||
    "adoc", "asm", "c", "cmake", "frame", "go", "json", "jsonc", "ld", "makefile", "md",                             // | || [O.3] FAM_1     ||
    "modelfile", "omni", "rust", "shell", "slate", "systemd", "tablet", "tape", "toml", "yaml",                      // | || [O.3] FAM_2     ||
];                                                                                                                   // | || [O.3] FAM_E     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Status Enum, 12B Flight Card & 16B Proof Sheet PODs | Z=0 ONTOLOGY ]-----------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `ScaffoldBuildStatus`, 12B `ScaffoldBuildCard` & 16B `ScaffoldBuildProofSheet` PODs.        | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps build-script verdicts stack-only, C-ABI sized, and verifiable at compile time in Block 4.     | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(i8)]` T4 enum plus `#[repr(C)]` PODs with exact 12B and 16B static size assertions.         | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Quad-State Status, 12B Card & 16B Proof Sheet ([STD]) ]-------------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: Build Probe POD Ontology ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
/**
 * Quad-state T4 outcome emitted by the `omniscaffold` Cargo build probe (`+1/0/-1/-2`).
 *
 * # Variants
 * - `Proceed (+1)`: All 21 template families and Rung 0..9 paths verified.
 * - `Await (0)`: Standby build when template root is externalized or partial.
 * - `Rollback (-1)`: Invalid probe target or bad path syntax rejected.
 * - `Halt (-2)`: Static caliper or self-audit tripwire triggered.
 *
 * # Diagnostic & DAR Codes
 * Maps directly to `[I-SCAF-0001..0002]` and `[E-SCAF-0003..0004]`.
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] REPR_I8   ||
#[derive(Copy, Clone, Debug, Eq, PartialEq)]                                                                         // | || [O.4] DRV_ST    ||
pub enum ScaffoldBuildStatus {                                                                                       // | || [O.4] ENUM_ST   ||
    /** Full 21-family template root and foundation verified (`+1`). */                                              // | || [O.4] V_PRO     ||
    Proceed = 1,                                                                                                     // | || [O.4] PRO_V     ||
    /** Standby build posture (`0`). */                                                                              // | || [O.4] V_AW      ||
    Await = 0,                                                                                                       // | || [O.4] AW_V      ||
    /** Recoverable build probe rejection (`-1`). */                                                                 // | || [O.4] V_RB      ||
    Rollback = -1,                                                                                                   // | || [O.4] RB_V      ||
    /** Fail-closed caliper or self-audit halt (`-2`). */                                                            // | || [O.4] V_HL      ||
    Halt = -2,                                                                                                       // | || [O.4] HL_V      ||
}                                                                                                                    // | || [O.4] END_ST    ||
/**
 * Fixed 12-byte stack Flight Card summarizing the Rung-0 build probe verdict.
 *
 * # Fields
 * - `rev`: Interface revision (`5`).
 * - `baton_mask`: Earned baton mask (`0x03FF` or `0x0001` or `0`).
 * - `families_found`: Count of verified family directories (`0..=21`).
 * - `exit_code`: POSIX exit code (`0`, `1`, or `2`).
 * - `status`: Quad-state T4 status byte (`+1`, `0`, `-1`, `-2`).
 * - `reserved`: Zero padding byte (`0`).
 *
 * # Diagnostic & DAR Codes
 * Consumed by Block 5 `C.2` projectors and `C.4` [`can_commit_build`].
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] REPR_FC   ||
#[derive(Copy, Clone, Debug, Eq, PartialEq)]                                                                         // | || [O.4] DRV_FC    ||
pub struct ScaffoldBuildCard {                                                                                       // | || [O.4] STR_FC    ||
    /** Interface revision pin (`5`). */                                                                             // | || [O.4] FC_D1     ||
    pub rev: u32,                                                                                                    // | || [O.4] FC_REV    ||
    /** Earned foundation baton mask (`0x03FF` when complete). */                                                    // | || [O.4] FC_D2     ||
    pub baton_mask: u32,                                                                                             // | || [O.4] FC_BTN    ||
    /** Number of template families found (`0..=21`). */                                                             // | || [O.4] FC_D3     ||
    pub families_found: u8,                                                                                          // | || [O.4] FC_FAM    ||
    /** POSIX exit code (`0`, `1`, `2`). */                                                                          // | || [O.4] FC_D4     ||
    pub exit_code: u8,                                                                                               // | || [O.4] FC_EX     ||
    /** Quad-state T4 verdict byte. */                                                                               // | || [O.4] FC_D5     ||
    pub status: i8,                                                                                                  // | || [O.4] FC_ST     ||
    /** Alignment padding byte (always `0`). */                                                                      // | || [O.4] FC_D6     ||
    pub reserved: u8,                                                                                                // | || [O.4] FC_PAD    ||
}                                                                                                                    // | || [O.4] END_FC    ||
/**
 * Fixed 16-byte stack Proof Sheet certifying Block 4 `A.1..A.4` build checks in `1x` pass.
 *
 * # Fields
 * Packs `earned_baton`, `criteria_mask`, `escalation_code`, 4 section verdicts, `validity`,
 * `soundness`, `t4_verdict`, and zeroed `reserved` byte into 16 aligned bytes.
 *
 * # Diagnostic & DAR Codes
 * `earned_baton != 0` gates Block 5 directive emission strictly on verified preflight.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] REPR_PS   ||
#[derive(Copy, Clone, Debug, Eq, PartialEq)]                                                                         // | || [O.4] DRV_PS    ||
pub struct ScaffoldBuildProofSheet {                                                                                 // | || [O.4] STR_PS    ||
    /** Earned Rung-0 baton (`0x0001`) or `0` on failure. */                                                         // | || [O.4] PS_D1     ||
    pub earned_baton: u32,                                                                                           // | || [O.4] PS_BTN    ||
    /** Four-bit section pass mask (`0x000F` when clean). */                                                         // | || [O.4] PS_D2     ||
    pub criteria_mask: u16,                                                                                          // | || [O.4] PS_MSK    ||
    /** Escalation code (`0` clean, `3` rollback, `4` halt). */                                                      // | || [O.4] PS_D3     ||
    pub escalation_code: u16,                                                                                        // | || [O.4] PS_ESC    ||
    /** Section 1 caliper verdict. */                                                                                // | || [O.4] PS_D4     ||
    pub sec1_verify: i8,                                                                                             // | || [O.4] PS_S1     ||
    /** Section 2 self-audit verdict. */                                                                             // | || [O.4] PS_D5     ||
    pub sec2_validate: i8,                                                                                           // | || [O.4] PS_S2     ||
    /** Section 3 triad verdict. */                                                                                  // | || [O.4] PS_D6     ||
    pub sec3_triad: i8,                                                                                              // | || [O.4] PS_S3     ||
    /** Section 4 emergence verdict. */                                                                              // | || [O.4] PS_D7     ||
    pub sec4_emerge: i8,                                                                                             // | || [O.4] PS_S4     ||
    /** Structural validity (`+1`, `-1`, `-2`). */                                                                   // | || [O.4] PS_D8     ||
    pub validity: i8,                                                                                                // | || [O.4] PS_VAL    ||
    /** Runtime soundness (`+1`, `0`, `-1`). */                                                                      // | || [O.4] PS_D9     ||
    pub soundness: i8,                                                                                               // | || [O.4] PS_SND    ||
    /** Monotone meet T4 verdict (`+1`, `0`, `-1`, `-2`). */                                                         // | || [O.4] PS_D10    ||
    pub t4_verdict: i8,                                                                                              // | || [O.4] PS_T4     ||
    /** Alignment padding byte (`0`). */                                                                             // | || [O.4] PS_D11    ||
    pub reserved: u8,                                                                                                // | || [O.4] PS_PAD    ||
}                                                                                                                    // | || [O.4] END_PS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Sets up the 21 template folder names and exit codes before any build probe runs.       : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Isolates `Path`/`ExitCode` imports, `0x03FF` foundation mask, and PODs in B2.    : || [O.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep `rust_opening.bin` locking 12B Card + 16B ProofSheet layouts.  : || [O.5] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.bin | zero_deps=true | zero_unsafe=true | zero_heap=true | no_leak=true    : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Exit Mapping & Template Dir Probe        | [Z:+1] BODY     || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Exit Map | [B.2] Family Probe | [B.3] Rung Mask | [B.4] WHY & Contract        || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.bin | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]-----+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] map_exit_u8/code : Deterministic const translator from T4 status to POSIX `u8`.    | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] probe_templates  : Read-only directory probe counting the 21 living family dirs.   | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     probe_foundation : Read-only module probe computing the Rung 0..9 `0x03FF` mask.   | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate : Strict zero-`main()` / zero-`#[cfg(test)]` Body contract lock.  | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Deterministic T4-to-POSIX Exit Mapper | Z=0 EXIT_MAP ]----------------------------------------+ || [B.1] EXIT_MAP  ||
// || | DOC: WHAT - Converts `ScaffoldBuildStatus` into deterministic POSIX `u8` and `std::process::ExitCode` values.   | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Rung-0 build probes aligned with Track 7 exit conventions (`0=OK/AWAIT`, `1=RB`, `2=HALT`).   | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - `map_exit_u8` is pure `const fn`; `to_exit_code` wraps it in `ExitCode::from` with zero allocation. | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Quad-State Exit Code Translators ([MIN/REQ]) ]----------------------------------------------------- | || [B.1.1] MAP_FNS ||
// || | - - [ Group B.1.1.a: Const u8 Mapper & ExitCode Adapter ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
/**
 * Translates [`ScaffoldBuildStatus`] into a deterministic POSIX exit code (`0`, `1`, or `2`).
 *
 * # Arguments
 * - `status`: Quad-state [`ScaffoldBuildStatus`] outcome from preflight or probe.
 *
 * # Returns
 * `BUILD_EXIT_OK` (`0`), `BUILD_EXIT_ROLLBACK` (`1`), or `BUILD_EXIT_HALT` (`2`).
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); exhaustive match over [`ScaffoldBuildStatus`].
 *
 * # Diagnostic & DAR Codes
 * - `Proceed`/`Await` -> `0` (`[I-SCAF-0001..0002]`).
 * - `Rollback` -> `1` (`[E-SCAF-0003]`) | `Halt` -> `2` (`[E-SCAF-0004]`).
 */                                                                                                                  // | || [B.1] DOC_U8    ||
#[must_use]                                                                                                          // | || [B.1] MU_U8     ||
pub const fn map_exit_u8(status: ScaffoldBuildStatus) -> u8 {                                                        // | || [B.1] FN_U8     ||
    match status {                                                                                                   // | || [B.1] U8_M      ||
        ScaffoldBuildStatus::Proceed | ScaffoldBuildStatus::Await => BUILD_EXIT_OK,                                // ==| || [B.1] U8_OK     ||
        ScaffoldBuildStatus::Rollback => BUILD_EXIT_ROLLBACK,                                                        // | || [B.1] U8_RB     ||
        ScaffoldBuildStatus::Halt => BUILD_EXIT_HALT,                                                                // | || [B.1] U8_HL     ||
    }                                                                                                                // | || [B.1] U8_ME     ||
}                                                                                                                    // | || [B.1] FN_U8E    ||
/**
 * Wraps [`map_exit_u8`] into a standard [`ExitCode`] without panicking or allocating.
 *
 * # Arguments
 * - `status`: Quad-state [`ScaffoldBuildStatus`] outcome to convert into a process exit status.
 *
 * # Returns
 * Standard [`ExitCode`] constructed from `map_exit_u8(status)` (`0`, `1`, or `2`).
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation; thin adapter over [`map_exit_u8`].
 *
 * # Diagnostic & DAR Codes
 * Preserves `[I-SCAF-0001..0002]` (`0`), `[E-SCAF-0003]` (`1`), and `[E-SCAF-0004]` (`2`).
 */                                                                                                                  // | || [B.1] DOC_EC    ||
pub fn to_exit_code(status: ScaffoldBuildStatus) -> ExitCode {                                                       // | || [B.1] FN_EC     ||
    ExitCode::from(map_exit_u8(status))                                                                              // | || [B.1] EC_RET    ||
}                                                                                                                    // | || [B.1] FN_ECE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Read-Only 21-Family Template Directory Probe | Z=0 TPL_PROBE ]------------------------------+ || [B.2] TPL_PROBE ||
// || | DOC: WHAT - Probes `../templates/` read-only to count how many of the 21 living template family folders exist.  | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Confirms living disk schemas are anchored beside `omniscaffold` before emitting Cargo env vars.     | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Uses `Path::join` + `is_dir` over `TEMPLATE_FAMILY_DIRS`; never reads secrets or writes disk.       | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Living Template Family Counter ([MIN/REQ]) ]------------------------------------------------------- | || [B.2.1] FAM_FN  ||
// || | - - [ Group B.2.1.a: 21-Family Read-Only Directory Counter ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
/**
 * Counts how many of the 21 canonical template family directories exist under `templates_root`.
 *
 * # Arguments
 * - `templates_root`: Path to `validator/templates/` probed strictly read-only.
 *
 * # Returns
 * Tuple `(found_count, status)` where `found_count` is `0..=21` and `status` is `Proceed` when
 * all 21 families exist or `Await` when the directory is externalized or incomplete.
 *
 * # Panics & Invariants
 * Never panics; strictly read-only metadata probe (`Path::is_dir`), zero writes or secret reads.
 *
 * # Diagnostic & DAR Codes
 * - `21` families found -> `Proceed` (`[I-SCAF-0001 | Tryte5 246/0xF6 Proceed]`).
 * - `< 21` families found -> `Await` (`[I-SCAF-0002 | Tryte5 245/0xF5 Await]`).
 */                                                                                                                  // | || [B.2] DOC_PRB   ||
#[must_use]                                                                                                          // | || [B.2] MU_PRB    ||
pub fn probe_templates_dir(templates_root: &Path) -> (u8, ScaffoldBuildStatus) {                                     // | || [B.2] FN_PRB    ||
    if !templates_root.is_dir() {                                                                                    // | || [B.2] NO_DIR    ||
        return (0, ScaffoldBuildStatus::Await);                                                                      // | || [B.2] RET_ZERO  ||
    }                                                                                                                // | || [B.2] NO_DIRE   ||
    let mut found: u8 = 0;                                                                                           // | || [B.2] CNT_INIT  ||
    for fam in TEMPLATE_FAMILY_DIRS {                                                                                // | || [B.2] FAM_LOOP  ||
        if templates_root.join(fam).is_dir() {                                                                       // | || [B.2] FAM_CHK   ||
            found = found.saturating_add(1);                                                                         // | || [B.2] FAM_INC   ||
        }                                                                                                            // | || [B.2] FAM_CHKE  ||
    }                                                                                                                // | || [B.2] FAM_END   ||
    let status = if usize::from(found) == EXPECTED_TEMPLATE_FAMILIES {                                               // | || [B.2] ST_CHK    ||
        ScaffoldBuildStatus::Proceed                                                                               // ==| || [B.2] ST_PRO    ||
    } else {                                                                                                         // | || [B.2] ST_ELS    ||
        ScaffoldBuildStatus::Await                                                                                   // | || [B.2] ST_AW     ||
    };                                                                                                               // | || [B.2] ST_END    ||
    (found, status)                                                                                                  // | || [B.2] RET_PRB   ||
}                                                                                                                    // | || [B.2] FN_PRBE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Read-Only Rung 0..9 Crate Foundation Mask Probe | Z=0 RUNG_PROBE ]----------------------------+ || [B.3] RUNG_PRB  ||
// || | DOC: WHAT - Probes Rung 0..9 anchor files on disk to compute the earned `0x0001..=0x03FF` crate foundation mask.| || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Exposes build-time visibility into crate completeness without touching private secrets or mutating. | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Static 10-entry `(relpath, bit)` table walked read-only via `Path::is_file`.                        | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Rung 0..9 Foundation Bitmask Evaluator ([STD]) ]--------------------------------------------------- | || [B.3.1] MSK_FN  ||
// || | - - [ Group B.3.1.a: 10-Rung Read-Only Module Anchor Probe ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/**
 * Probes Rung `0..=9` source anchors beneath `crate_root` and returns the earned `u32` mask.
 *
 * # Arguments
 * - `crate_root`: Root directory of `validator/omniscaffold/` probed strictly read-only.
 *
 * # Returns
 * Bitmask (`0x0000..=0x03FF`) setting one bit per present Rung `0..=9` anchor file.
 *
 * # Panics & Invariants
 * Never panics; strictly read-only `Path::is_file` probe over 10 static crate paths.
 *
 * # Diagnostic & DAR Codes
 * - `0x03FF` (`SCAFFOLD_FOUNDATION_MASK`) -> `[I-SCAF-0001 | Tryte5 246/0xF6 Proceed]`.
 * - Partial mask -> `[I-SCAF-0002 | Tryte5 245/0xF5 Await]`.
 */                                                                                                                  // | || [B.3] DOC_FND   ||
#[must_use]                                                                                                          // | || [B.3] MU_FND    ||
pub fn probe_crate_foundation(crate_root: &Path) -> u32 {                                                            // | || [B.3] FN_FND    ||
    const ANCHORS: [(&str, u32); 10] = [                                                                             // | || [B.3] ANC_0     ||
        ("build.rs", 0x0001),                                                                                        // | || [B.3] ANC_R0    ||
        ("src/error/mod.rs", 0x0002),                                                                                // | || [B.3] ANC_R1    ||
        ("src/common/mod.rs", 0x0004),                                                                               // | || [B.3] ANC_R2    ||
        ("src/core.rs", 0x0008),                                                                                     // | || [B.3] ANC_R3    ||
        ("src/catalog/mod.rs", 0x0010),                                                                              // | || [B.3] ANC_R4    ||
        ("src/blocks/mod.rs", 0x0020),                                                                               // | || [B.3] ANC_R5    ||
        ("src/stamp/mod.rs", 0x0040),                                                                                // | || [B.3] ANC_R6    ||
        ("src/cli/mod.rs", 0x0080),                                                                                  // | || [B.3] ANC_R7    ||
        ("src/lib.rs", 0x0100),                                                                                      // | || [B.3] ANC_R8    ||
        ("src/main.rs", 0x0200),                                                                                     // | || [B.3] ANC_R9    ||
    ];                                                                                                               // | || [B.3] ANC_E     ||
    let mut mask: u32 = 0;                                                                                           // | || [B.3] MSK_0     ||
    for (rel, bit) in ANCHORS {                                                                                      // | || [B.3] MSK_LP    ||
        if crate_root.join(rel).is_file() {                                                                          // | || [B.3] MSK_CHK   ||
            mask |= bit;                                                                                             // | || [B.3] MSK_OR    ||
        }                                                                                                            // | || [B.3] MSK_CE    ||
    }                                                                                                                // | || [B.3] MSK_LPE   ||
    mask                                                                                                           // ==| || [B.3] MSK_RET   ||
}                                                                                                                    // | || [B.3] FN_FNDE   ||
/**
 * Probes whether the lower-rung sibling `../omnicheck/Cargo.toml` library manifest is present.
 *
 * # Arguments
 * - `crate_root`: Root directory of `validator/omniscaffold/` probed strictly read-only.
 *
 * # Returns
 * `true` when `crate_root.join("../omnicheck/Cargo.toml").is_file()` holds cleanly.
 *
 * # Panics & Invariants
 * Never panics; read-only existence check verifying the Track 7 `omnicheck -> omniscaffold` seam.
 *
 * # Diagnostic & DAR Codes
 * Missing sibling manifest degrades probe posture into `[I-SCAF-0002 | Tryte5 245/0xF5 Await]`.
 */                                                                                                                  // | || [B.3] DOC_OC    ||
#[must_use]                                                                                                          // | || [B.3] MU_OC     ||
pub fn probe_sibling_omnicheck(crate_root: &Path) -> bool {                                                          // | || [B.3] FN_OC     ||
    crate_root.join("../omnicheck/Cargo.toml").is_file()                                                           // ==| || [B.3] OC_RET    ||
}                                                                                                                    // | || [B.3] FN_OCE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Counts template folders and crate modules read-only before Cargo finishes building.    : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Separates exit translation, 21-family probing, and 10-rung bitmask evaluation    : || [B.4] INTERMED  ||
// ||   :   inside Block 3 so Block 4 can self-audit every probe cleanly before Block 5 prints Cargo directives.        : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep, zero-unsafe, read-only `rust_body.bin` upholding strict       : || [B.4] ENGINE    ||
// ||   :   `no_leak=true` separation (`fn main()` dwells strictly in Block 5 `C.4`, tests in Block 4 `A.4`).           : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.bin | archetype=operational | subsystems=3 | zero_deps=true | zero_heap=false  : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri | schema_tier=standard                         : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ subsections=3 | groups=3                                                                      : || [B.4] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Rung-0 Build Probe QA   | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Calipers | [A.2] Self-Audit | [A.3] Triad | [A.4] Tests | [A.5] Proof | [A.6]    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX (class=rust_audit.bin | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 ATRIUM ]-------------------+ || [MIN/REQ] A.0   ||
// || | - [A.1] [VERIFY]   Calipers    : Compile-time Rev 5, exits, 21 families & 12B/16B POD layout assertions.        | || [A.0] STEP_1    ||
// || | - [A.2] [VALIDATE] Self-Audit  : `build_self_audit` verifying exit mappings, sorted families & probe safety.    | || [A.0] STEP_2    ||
// || | - [A.3] [TRIAD]    Triad Gate  : `build_triad_gate` grading rev, found count & `0x03FF` foundation readiness.   | || [A.0] STEP_3    ||
// || | - [A.4] [EMERGE]   Unit Suite  : Four-Section inline tests proving exit codes, 21-family table & Proof Sheet.   | || [A.0] STEP_4    ||
// || | - [A.5] [PROOF]    Proof Sheet : 1x executable `build_proof_sheet` synthesizing 16B `ScaffoldBuildProofSheet`.  | || [A.0] STEP_5    ||
// || | - [A.6] [WHY]      Contract    : Tri-Audience WHY + `@audit_contract` sealing Block 4.                          | || [A.0] STEP_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers) | Z=0 VERIFY ]--------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks Rev 5, POSIX exits (`0/1/2`), `21` families, `0x03FF` mask & exact 12B/16B C-ABI POD sizes.   | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops compilation immediately if build probe constants or stack POD layouts drift.                  | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Zero-cost `const _: () = assert!(...)` assertions verified before runtime.                          | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Pins & C-ABI Layout Assertions ([MIN/REQ]) ]------------------------------------------------ | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Const Calipers & `build_static_proof` ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(BUILD_INTERFACE_REV == 5);                                                                     // | || [A.1] CAL_REV   ||
const _: () = assert!(BUILD_EXIT_OK == 0 && BUILD_EXIT_ROLLBACK == 1 && BUILD_EXIT_HALT == 2);                       // | || [A.1] CAL_EX    ||
const _: () = assert!(EXPECTED_TEMPLATE_FAMILIES == 21 && TEMPLATE_FAMILY_DIRS.len() == 21);                         // | || [A.1] CAL_FAM   ||
const _: () = assert!(SCAFFOLD_FOUNDATION_MASK == 0x03FF);                                                           // | || [A.1] CAL_MSK   ||
const _: () = assert!(std::mem::size_of::<ScaffoldBuildCard>() == 12);                                               // | || [A.1] CAL_FC    ||
const _: () = assert!(std::mem::size_of::<ScaffoldBuildProofSheet>() == 16);                                         // | || [A.1] CAL_PS    ||
/**
 * Certifies Rung-0 compile-time build invariants (`Rev 5`, 21 families, `0x03FF`).
 *
 * # Returns
 * `true` when all static calipers hold.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SCAF-0004 | Tryte5 243/0xF3 Halt]`: Returned on static caliper failure.
 */                                                                                                                  // | || [A.1] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.1] MU_SP     ||
pub const fn build_static_proof() -> bool {                                                                          // | || [A.1] FN_SP     ||
    BUILD_INTERFACE_REV == 5                                                                                         // | || [A.1] SP_1      ||
        && EXPECTED_TEMPLATE_FAMILIES == 21                                                                          // | || [A.1] SP_2      ||
        && SCAFFOLD_FOUNDATION_MASK == 0x03FF                                                                        // | || [A.1] SP_3      ||
}                                                                                                                    // | || [A.1] FN_SPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Runtime Self-Audit) | Z=0 VALIDATE ]--------------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies exit mapper bijection, sorted unique 21-family roster & nonexistent-dir fallback cleanly.  | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees build probe never panics even in stripped sandboxes lacking `../templates/`.             | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - `build_self_audit` exercises pure mappers and negative nonexistent path safely.                     | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Runtime Preflight Self-Audit ([MIN/REQ]) ]--------------------------------------------------------- | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: `build_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * Runs deterministic runtime preflight checks over exit mappers, 21-family roster & path fallback.
 *
 * # Returns
 * `true` when all Rung-0 preflight checks pass cleanly.
 *
 * # Panics & Invariants
 * Never panics or mutates disk.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SCAF-0004 | Tryte5 243/0xF3 Halt]`: Failure blocks Cargo directive commit.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
#[must_use]                                                                                                          // | || [A.2] MU_SA     ||
pub fn build_self_audit() -> bool {                                                                                  // | || [A.2] FN_SA     ||
    if !build_static_proof() { return false; }                                                                       // | || [A.2] SA_SP     ||
    if map_exit_u8(ScaffoldBuildStatus::Proceed) != 0                                                                // | || [A.2] SA_E0     ||
        || map_exit_u8(ScaffoldBuildStatus::Await) != 0                                                              // | || [A.2] SA_E1     ||
        || map_exit_u8(ScaffoldBuildStatus::Rollback) != 1                                                           // | || [A.2] SA_E2     ||
        || map_exit_u8(ScaffoldBuildStatus::Halt) != 2                                                               // | || [A.2] SA_E3     ||
    { return false; }                                                                                                // | || [A.2] SA_ER     ||
    for w in TEMPLATE_FAMILY_DIRS.windows(2) {                                                                       // | || [A.2] SA_SRT    ||
        if w[0] >= w[1] { return false; }                                                                            // | || [A.2] SA_SRTF   ||
    }                                                                                                                // | || [A.2] SA_SRTE   ||
    let (cnt, st) = probe_templates_dir(Path::new("/nonexistent/omniscaffold_probe_dir"));                           // | || [A.2] SA_NEG    ||
    cnt == 0 && st == ScaffoldBuildStatus::Await                                                                   // ==| || [A.2] SA_RET    ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Triad Gate & DAR Map | Z=0 TRIAD ]--------------------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Grades rev, families_found & sibling omnicheck presence into `ScaffoldBuildStatus`.                 | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Separates full `+1:PROCEED` builds from standby `0:AWAIT` and hard `NULL:HALT` calipers cleanly.    | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn build_triad_gate` evaluated once inside `A.5` `build_proof_sheet`.                   | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Pure Triad Gate ([MIN/REQ]) ]---------------------------------------------------------------------- | || [A.3.1] GATE    ||
// || | - - [ Group A.3.1.a: `build_triad_gate` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
/**
 * Evaluates Rung-0 triad readiness from rev, family count, sibling manifest & self-audit state.
 *
 * # Arguments
 * - `rev`: Observed build interface revision (`5`).
 * - `families`: Count of verified living family dirs (`0..=21`).
 * - `has_omnicheck`: `true` when sibling `../omnicheck/Cargo.toml` exists.
 * - `audit_ok`: `true` when [`build_self_audit`] passed.
 *
 * # Returns
 * `Proceed` when all 21 families + `../omnicheck` hold, `Await` on standby, or `Halt` on fault.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[I-SCAF-0001]` (`Proceed`) / `[I-SCAF-0002]` (`Await`) / `[E-SCAF-0004]` (`Halt`).
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub const fn build_triad_gate(                                                                                       // | || [A.3] FN_TG0    ||
    rev: u32, families: u8, has_omnicheck: bool, audit_ok: bool,                                                     // | || [A.3] FN_TG1    ||
) -> ScaffoldBuildStatus {                                                                                           // | || [A.3] FN_TG     ||
    if !audit_ok || rev != BUILD_INTERFACE_REV { ScaffoldBuildStatus::Halt }                                         // | || [A.3] TG_HL     ||
    else if (families as usize) == EXPECTED_TEMPLATE_FAMILIES && has_omnicheck {                                     // | || [A.3] TG_PR0    ||
        ScaffoldBuildStatus::Proceed                                                                                 // | || [A.3] TG_PR     ||
    } else { ScaffoldBuildStatus::Await }                                                                          // ==| || [A.3] TG_AW     ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Rung-0 Build Script Signal Semantics                | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_21_families@R20 | A.2=build_self_audit@R10 | A.3=build_triad_gate@R15 | A.4=build_tests@R5   | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Always Pass/Never Fail/Assertions/Emergence Hooks | Z=0 UNIT ]--------------------+ || [A.4] UNIT      ||
// || | DOC: WHAT - Compiles build-script probe tests under `#[cfg(test)]` without polluting runtime Cargo execution.   | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Validates exit translation, sorted 21-family table & Proof Sheet synthesis locally.                 | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Thin `#[cfg(test)] mod tests` verifying `A.1..A.5` contracts cleanly.                               | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Inline Verification Hooks ([STD]) ]---------------------------------------------------------------- | || [A.4.1] TESTS   ||
// || | - - [ Group A.4.1.a: `build_rs_tests` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_T     ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] ALLOW_IT  ||
mod build_rs_tests {                                                                                                 // | || [A.4] MOD_T     ||
    use super::*;                                                                                                    // | || [A.4] USE_SUP   ||
    #[test]                                                                                                          // | || [A.4] T1_AT     ||
    fn sec1_to_sec4_build_proof_sheet_passes() {                                                                     // | || [A.4] T1_FN     ||
        let sheet = build_proof_sheet(21, true);                                                                     // | || [A.4] T1_S      ||
        assert_eq!(sheet.earned_baton, 0x0001);                                                                      // | || [A.4] T1_A1     ||
        assert_eq!(sheet.t4_verdict, 1);                                                                             // | || [A.4] T1_A2     ||
    }                                                                                                                // | || [A.4] T1_END    ||
}                                                                                                                    // | || [A.4] MOD_TE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 16B Rung-0 Proof Sheet Synthesizer | Z=0 PROOF ]------------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16-byte `ScaffoldBuildProofSheet` in 1x pass certifying `A.1..A.4` pre-Block 5.         | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Gates Cargo directive emission in Block 5 `C.4` strictly on `earned_baton == 0x0001`.               | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates static proof, self-audit & triad gate once into a C-ABI `16B` POD.                        | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: `build_proof_sheet` 1x Synthesizer ([MIN/REQ]) ]--------------------------------------------------- | || [A.5.1] SYNTH   ||
// || | - - [ Group A.5.1.a: `build_proof_sheet` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
/**
 * Synthesizes [`ScaffoldBuildProofSheet`] in a single `1x` pass over Rung-0 build probes.
 *
 * # Arguments
 * - `families`: Count of verified living family directories (`0..=21`).
 * - `has_omnicheck`: `true` when sibling `../omnicheck/Cargo.toml` is present.
 *
 * # Returns
 * Fixed 16-byte [`ScaffoldBuildProofSheet`] with `earned_baton == 0x0001` when `t4_verdict >= 0`.
 *
 * # Panics & Invariants
 * Never panics; monotone meet `t4_verdict = min(sec1..sec4)`.
 *
 * # Diagnostic & DAR Codes
 * - `escalation_code == 0` on clean pass, else `4` (`[E-SCAF-0004]`).
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn build_proof_sheet(families: u8, has_omnicheck: bool) -> ScaffoldBuildProofSheet {                             // | || [A.5] FN_PS     ||
    let s1 = if build_static_proof() { 1 } else { -2 };                                                              // | || [A.5] PS_S1     ||
    let sa = build_self_audit();                                                                                     // | || [A.5] PS_SA     ||
    let s2 = if sa { 1 } else { -2 };                                                                                // | || [A.5] PS_S2     ||
    let st = build_triad_gate(BUILD_INTERFACE_REV, families, has_omnicheck, sa);                                     // | || [A.5] PS_ST     ||
    let s3 = st as i8;                                                                                               // | || [A.5] PS_S3     ||
    let s4 = s3;                                                                                                     // | || [A.5] PS_S4     ||
    let t4 = s1.min(s2).min(s3).min(s4);                                                                             // | || [A.5] PS_T4     ||
    let valid = if s1 > 0 && s2 > 0 { 1 } else { -2 };                                                               // | || [A.5] PS_VAL    ||
    let ok = valid > 0 && t4 >= 0;                                                                                   // | || [A.5] PS_OK     ||
    ScaffoldBuildProofSheet {                                                                                        // | || [A.5] PS_R0     ||
        earned_baton: if ok { 0x0001 } else { 0 },                                                                   // | || [A.5] PS_BTN    ||
        criteria_mask: if ok { 0x000F } else { 0 },                                                                  // | || [A.5] PS_MSK    ||
        escalation_code: if ok { 0 } else { 4 },                                                                     // | || [A.5] PS_ESC    ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_SECS   ||
        validity: valid, soundness: s3, t4_verdict: t4, reserved: 0,                                                 // | || [A.5] PS_TAIL   ||
    }                                                                                                              // ==| || [A.5] PS_END    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Proves `build.rs` handles both full workspaces and minimal checkouts without crashes.  : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Synthesizes 16B `ScaffoldBuildProofSheet` gating Block 5 Cargo directives.       : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep `rust_audit.bin` enforcing static POD sizes & `0x0001` baton.  : || [A.6] ENGINE    ||
// ||   : @audit_contract class=rust_audit.bin | four_sections=true | proof_sheet=true | zero_deps=true | no_leak=true  : || [A.6] CONTR_1   ||
// ||   : @audit_contract+ audience=tri | schema_tier=standard | subsections=5 | groups=5                               : || [A.6] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | Rung-0 Build Commit      | [Z:+1] CLOSE    || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=rust_closing.bin | AUDIT --> CLOSING) | Z=0 INDEX ]-------------------------------+ || [MIN/REQ] C.0   ||
// || | - [C.1] [PLAY]    Flight Card : `play_build_card` synthesizing 12B `ScaffoldBuildCard` after Block 4 Proof.     | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] Rail Labels : `project_build_rail_label` & `project_build_cargo_env` projections.             | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  Proof Bind  : `record_build_ready` binding Block 4 `A.5` Proof Sheet (`0x0001`).              | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  Commit+Main : `can_commit_build`, Cargo directive emission & `fn main() -> ExitCode`.         | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] 3rd Key     : Tri-Audience WHY, `@closing_contract`, 4 witnesses & `@scripture_third_key`.    | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] Active 12B Flight Card Synthesis | Z=0 PLAY ]---------------------------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 12-byte stack `ScaffoldBuildCard` from live probes and Block 4 `build_proof_sheet`.     | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures Block 5 `main()` never emits Cargo env directives unless Block 4 preflight cleared.         | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Calls `build_proof_sheet` once and packs `ScaffoldBuildCard` cleanly on the stack.                  | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: `play_build_card` Synthesizer ([MIN/REQ]) ]-------------------------------------------------------- | || [C.1.1] CARD    ||
// || | - - [ Group C.1.1.a: `play_build_card` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
/**
 * Synthesizes a 12-byte stack [`ScaffoldBuildCard`] from live template and crate probes.
 *
 * # Arguments
 * - `crate_root`: Root directory of `validator/omniscaffold/`.
 * - `templates_root`: Path to sibling `../templates/`.
 *
 * # Returns
 * Populated [`ScaffoldBuildCard`] gated by [`build_proof_sheet`].
 *
 * # Panics & Invariants
 * Never panics; strictly read-only metadata probe.
 *
 * # Diagnostic & DAR Codes
 * - `[I-SCAF-0001..0002]` (`exit 0`) / `[E-SCAF-0004]` (`exit 2`).
 */                                                                                                                  // | || [C.1] DOC_PL    ||
#[must_use]                                                                                                          // | || [C.1] MU_PL     ||
pub fn play_build_card(crate_root: &Path, templates_root: &Path) -> ScaffoldBuildCard {                              // | || [C.1] FN_PL     ||
    let (families, _) = probe_templates_dir(templates_root);                                                         // | || [C.1] PL_FAM    ||
    let has_oc = probe_sibling_omnicheck(crate_root);                                                                // | || [C.1] PL_OC     ||
    let sheet = build_proof_sheet(families, has_oc);                                                                 // | || [C.1] PL_SH     ||
    let foundation = if sheet.earned_baton != 0 { probe_crate_foundation(crate_root) } else { 0 };                   // | || [C.1] PL_FND    ||
    let st = if sheet.t4_verdict > 0 {                                                                               // | || [C.1] PL_ST0    ||
        ScaffoldBuildStatus::Proceed                                                                                 // | || [C.1] PL_ST1    ||
    } else if sheet.t4_verdict == 0 {                                                                                // | || [C.1] PL_ST2    ||
        ScaffoldBuildStatus::Await                                                                                   // | || [C.1] PL_ST3    ||
    } else if sheet.t4_verdict == -1 {                                                                               // | || [C.1] PL_ST4    ||
        ScaffoldBuildStatus::Rollback                                                                                // | || [C.1] PL_ST5    ||
    } else {                                                                                                         // | || [C.1] PL_ST6    ||
        ScaffoldBuildStatus::Halt                                                                                    // | || [C.1] PL_ST7    ||
    };                                                                                                               // | || [C.1] PL_STE    ||
    ScaffoldBuildCard {                                                                                              // | || [C.1] PL_R0     ||
        rev: BUILD_INTERFACE_REV,                                                                                    // | || [C.1] PL_REV    ||
        baton_mask: foundation,                                                                                      // | || [C.1] PL_BTN    ||
        families_found: families,                                                                                    // | || [C.1] PL_FM     ||
        exit_code: map_exit_u8(st),                                                                                  // | || [C.1] PL_EX     ||
        status: st as i8,                                                                                            // | || [C.1] PL_ST     ||
        reserved: 0,                                                                                                 // | || [C.1] PL_PAD    ||
    }                                                                                                              // ==| || [C.1] PL_END    ||
}                                                                                                                    // | || [C.1] FN_PLE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Quad-State Rail & Environment Projections | Z=0 PROJECT ]------------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `ScaffoldBuildCard` onto human-readable Double-Rail labels and Cargo directive lines.      | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps projection pure and deterministic so `C.4` only prints verified Cargo directives.             | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - `project_build_rail_label` pure `const fn` over `card.status`.                                      | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Double-Rail Label Projector ([MIN/REQ]) ]---------------------------------------------------------- | || [C.2.1] PROJ    ||
// || | - - [ Group C.2.1.a: `project_build_rail_label` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.2.1.a   ||
/**
 * Projects [`ScaffoldBuildCard`] onto its canonical Double-Rail status string.
 *
 * # Arguments
 * - `card`: Stack [`ScaffoldBuildCard`] produced by [`play_build_card`].
 *
 * # Returns
 * Static ASCII Double-Rail label (`"CLEAR:PROCEED"` .. `"TRIPWIRE:HALT"`).
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Aligns 1:1 with Track 7 quad-state closing posture.
 */                                                                                                                  // | || [C.2] DOC_PRJ   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRJ    ||
pub const fn project_build_rail_label(card: &ScaffoldBuildCard) -> &'static str {                                    // | || [C.2] FN_PRJ    ||
    match card.status {                                                                                              // | || [C.2] PRJ_M     ||
        1 => "CLEAR:PROCEED",                                                                                        // | || [C.2] PRJ_1     ||
        0 => "CLEAR:AWAIT",                                                                                          // | || [C.2] PRJ_0     ||
        -1 => "THROW:ROLLBACK",                                                                                      // | || [C.2] PRJ_N1    ||
        _ => "TRIPWIRE:HALT",                                                                                        // | || [C.2] PRJ_HL    ||
    }                                                                                                                // | || [C.2] PRJ_ME    ||
}                                                                                                                    // | || [C.2] FN_PRJE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof-Bound Readiness Check | Z=0 RECORD ]----------------------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 `ScaffoldBuildProofSheet` (`earned_baton == 0x0001`) into `record_build_ready`.       | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Enforces single-source Proof Sheet grounding before `C.4` emits any `cargo:` stdout lines.          | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` checking `rev == 5`, `status >= 0`, `reserved == 0`.                                | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: `record_build_ready` Binding ([MIN/REQ]) ]--------------------------------------------------------- | || [C.3.1] REC     ||
// || | - - [ Group C.3.1.a: `record_build_ready` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Returns `true` when [`ScaffoldBuildCard`] clears Block 4 calipers (`rev == 5` and `status >= 0`).
 *
 * # Arguments
 * - `card`: Stack [`ScaffoldBuildCard`] to verify before commit.
 *
 * # Returns
 * `true` on `+1:PROCEED` or `0:AWAIT` with valid revision and zeroed padding, else `false`.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refuses `-1:ROLLBACK` and `NULL:HALT` cards fail-closed.
 */                                                                                                                  // | || [C.3] DOC_REC   ||
#[must_use]                                                                                                          // | || [C.3] MU_REC    ||
pub const fn record_build_ready(card: &ScaffoldBuildCard) -> bool {                                                  // | || [C.3] FN_REC    ||
    card.rev == BUILD_INTERFACE_REV && card.status >= 0 && card.reserved == 0                                      // ==| || [C.3] REC_RET   ||
}                                                                                                                    // | || [C.3] FN_RECE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Commit Gate & Cargo Build Entrypoint (`fn main`) | Z=0 COMMIT ]-------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law (`can_commit_build`) and runs Cargo build-script `fn main() -> ExitCode`.       | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Confines executable `fn main()` strictly to Block 5 `C.4` emitting `rerun-if-changed` & env vars.   | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Evaluates `play_build_card` once, gates via `can_commit_build`, prints Cargo directives & returns.  | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: `can_commit_build` & `fn main()` ([MIN/REQ]) ]----------------------------------------------------- | || [C.4.1] MAIN    ||
// || | - - [ Group C.4.1.a: Atomic Build Commit Gate & Entrypoint ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Atomic Commit Law gate permitting Cargo directive emission strictly on `>= 0:AWAIT`.
 *
 * # Arguments
 * - `card`: Stack [`ScaffoldBuildCard`] produced by [`play_build_card`].
 *
 * # Returns
 * `true` when [`record_build_ready`] holds and `card.exit_code == 0`.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[I-SCAF-0001..0002]` clear | `[E-SCAF-0003..0004]` blocked.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
#[must_use]                                                                                                          // | || [C.4] MU_CMT    ||
pub const fn can_commit_build(card: &ScaffoldBuildCard) -> bool {                                                    // | || [C.4] FN_CMT    ||
    record_build_ready(card) && card.exit_code == BUILD_EXIT_OK                                                    // ==| || [C.4] CMT_RET   ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
/**
 * Cargo build-script entrypoint probing `../templates/`, `../omnicheck/` & Rung 0..9 crate files.
 *
 * # Returns
 * [`ExitCode`] `0` on `+1:PROCEED` / `0:AWAIT`, `1` on `-1:ROLLBACK`, or `2` on `NULL:HALT`.
 *
 * # Panics & Invariants
 * Never panics; strictly read-only metadata probe emitting Cargo rerun/env directives on clear.
 *
 * # Diagnostic & DAR Codes
 * Emits `OMNI_SCAFFOLD_FOUNDATION_MASK`, `OMNI_SCAFFOLD_FAMILIES`, and `OMNI_SCAFFOLD_RAIL`.
 */                                                                                                                  // | || [C.4] DOC_MN    ||
fn main() -> ExitCode {                                                                                              // | || [C.4] FN_MN     ||
    let root = Path::new(".");                                                                                       // | || [C.4] MN_RT     ||
    let tpl = Path::new(TEMPLATES_REL_DIR);                                                                          // | || [C.4] MN_TPL    ||
    let card = play_build_card(root, tpl);                                                                           // | || [C.4] MN_CRD    ||
    if can_commit_build(&card) {                                                                                     // | || [C.4] MN_IF     ||
        println!("cargo:rerun-if-changed=build.rs");                                                                 // | || [C.4] MN_R1     ||
        println!("cargo:rerun-if-changed=src/registry.toml");                                                        // | || [C.4] MN_R2     ||
        println!("cargo:rerun-if-changed=../omnicheck/Cargo.toml");                                                  // | || [C.4] MN_R3     ||
        println!("cargo:rustc-env=OMNI_SCAFFOLD_FOUNDATION_MASK=0x{:04X}", card.baton_mask);                         // | || [C.4] MN_E1     ||
        println!("cargo:rustc-env=OMNI_SCAFFOLD_FAMILIES={}", card.families_found);                                  // | || [C.4] MN_E2     ||
        println!("cargo:rustc-env=OMNI_SCAFFOLD_RAIL={}", project_build_rail_label(&card));                          // | || [C.4] MN_E3     ||
    }                                                                                                                // | || [C.4] MN_IFE    ||
    ExitCode::from(card.exit_code)                                                                                 // ==| || [C.4] MN_RET    ||
}                                                                                                                    // | || [C.4] FN_MNE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, @closing_contract & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Runs quietly at compile time so `omniscaffold` knows its template folders are ready.   : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes `OMNI_SCAFFOLD_FOUNDATION_MASK`, `FAMILIES` & `RAIL` env constants.    : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-external-dep `rust_closing.bin` committing Rung 0 (`0x0001`).      : || [C.5] ENGINE    ||
// ||   : @closing_contract class=rust_closing.bin | archetype=operational | t4_positions=4 | commit_mode=pass_on       : || [C.5] CONTR_1   ||
// ||   : @closing_contract+ proof_bound=true | third_key=true | no_leak=true | audience=tri | schema_tier=standard     : || [C.5] CONTR_2   ||
// ||   : - witness_proceed  (+1:PROCEED)  : 21 template families & sibling `../omnicheck` verified (`0x03FF`).         : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Partial or externalized checkout rests safely at exit `0`.                 : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Recoverable probe miss exits `1` without emitting Cargo env directives.    : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken static caliper or self-audit halts build fail-closed (exit `2`).    : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Genesis 2:21 (open:WEB) [C0.51[-0++-]]                                                   : || [C.5] 3RD_KEY   ||
// ||   :   "Yahweh God caused a deep sleep to fall on the man, and he slept; and he took one of his ribs, and          : || [C.5] 3RD_TXT   ||
// ||   :   closed up the flesh in its place."                                                                          : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
