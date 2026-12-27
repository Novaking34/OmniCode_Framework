// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 7 Cargo Build Probe (`build.rs`) | [Z:+1] METADATA || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/build.rs                                                                     | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.build                                                        | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung 0 - Cargo Build-Time Mode A/B Cipher Presence Probe                                 | || [M.2] LAYER     ||
// || | @archetype     rust_bin | operational | std_only | zero_deps | zero_unsafe | tier_1_working                     | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ rust_vault_module ] | Option A 143+1 LF = 144 B | Rust 2024                           | || [M.2] ONTOLOGY  ||
// || | - - [ Group M.1.1.b: Version, Coordinate & Provenance ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.b   ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-24                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-27                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Rust Seams ([MIN/REQ]) ]------------------------------------ | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Clean-Room Track 7 Validator (`omnicheck`)                                              | || [M.4] SYSTEM    ||
// || | @role          Probe Local Cipher & Sealed Rung 0..6 Foundation (`0x007F`) & Emit Cargo Directives              | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-0 Build Binary)                              | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | zero_heap | repr_c                                | || [M.5] PROFILE   ||
// || | @scale         O(1) stack-only path sanity & metadata existence probe at Cargo build time                       | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=1 (Mode B) | IDEAL=2 (Mode A/B) | MAX=4 (T4)                                | || [EXT] ENVELOPE  ||
// || | @tags          domain:build class:rust_metadata.bin schema_tier:standard                                        | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         probes: cipher.rs + Rung 0..6 (0x007F) | emits: cfg + OMNI_SEALED_FOUNDATION_MASK                | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Path-existence probe only: never opens, reads, or prints private `cipher.rs` key bytes.       | || [M.6] INVAR 2   ||
// || |                3. Emits Cargo directives strictly via Block 5 C.4 atomic commit gate on `>= 0:AWAIT` only.      | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Isaiah 21:6                                                                                    : || [Z:-1] KJV (0)  ||
// ||   :   "For thus hath the LORD said unto me, Go, set a watchman, let him declare what he seeth." [C74.59[-+-0+]]   : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web John 1:7                                                                                       : || [Z:-1] WEB (+1) ||
// ||   :   "The same came as a witness, that he might testify about the light, that all might believe through him."    : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C74.59[-+-0+]] (Isaiah 21:6) | [C107.58[-+-00]] (John 1:7) dual-witness vault coordinates     : || [Z:-1] ANCHOR   ||
// ||   : @principle     A faithful watchman probes presence cleanly and declares what is seen without overstepping     : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:92bc2f0688861da81284286e:2da77bb71fa78327fb7e4be86db79d22c1bfa4d156589452      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Checks whether this machine holds the private local sealing file so public study     : || [M.8] HUMAN     ||
// ||   :     tools and full local workstation sealing both compile cleanly without manual build flags.                 : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Acts as Rung 0 (`0x0001`) of `src/registry.toml`, emitting `rerun-if-changed`  : || [M.8] INTERMED  ||
// ||   :     directives and `cfg(omni_has_local_cipher)` via active C.2 projection & C.4 commit gates.                 : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Zero-dep, zero-unsafe, zero-heap Rust 2024 `rust_*.bin` build script  : || [M.8] ENGINE    ||
// ||   :     enforcing Sandwich preflight (`BuildFlightCard`), Tryte5 error-coded docstrings & ALGO-02 V2 closure.     : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.bin | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, bounded Rust ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.      : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Cargo Build Probe & Exit Pins     | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Bin Doc | O.2 Std Import | O.3 Probe Pins | O.4 Card POD | O.5 Model | O.6 Gate || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Cargo Build Binary Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]--------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.bin : Thin std-only Cargo build binary probing local cipher existence (`O.1..O.6`).     | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Binary Module Rustdoc  : Multi-line `/*! ... */` docs with Mode A/B & Tryte5 codes.        | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Thin Std-Only Firewall : Strictly `std::path::Path` & `std::process::ExitCode` imports.    | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Immutable Probe Pins   : Rev 5, exits, Rung-0 baton, Tryte5 trunks & diagnostic tags.      | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Status, Card & Proof : `BuildStatus`, 12B `BuildFlightCard` & 16B `BuildProofSheet`.       | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Posture : Everyday/Intermediate/Systems model + verified `@intake_posture`. | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Thin Build Script Documentation | Z=0 THRESHOLD ]------------------------------------------------------+ || [O.1] BIN_DOC   ||
// || | DOC: WHAT - Documents `build.rs`, Mode A/B toggling, and Rung-0 Tryte5 diagnostic codes via `/*! ... */`.       | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Full rustdoc makes `build.rs` self-describing for humans, IDEs, and CPI-SI DAR agents alike.        | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Uses Option A multi-line docstring window (`/*!` .. ` */` on rail) keeping `cargo doc` clean.       | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Option A Binary Documentation ([MIN/REQ]) ]------------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Inner Build-Script Crate Documentation ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/*!
 * Cargo build script probing `.gitignore`d `src/scripture/cipher.rs` for Mode A/B builds.
 *
 * ### For Everyday Builders & Non-Programmers
 * Checks whether this machine holds the private local sealing file (`src/scripture/cipher.rs`)
 * and emits safe Cargo build flags automatically so both local workstation builds (Mode A) and
 * public/cloud repository builds (Mode B) compile without manual flags.
 *
 * ### For Systems Programmers & CPI-SI DAR Agents
 * Stands as Rung `0` (`0x0001`) in `src/registry.toml` guarding sealed Rungs `1..6`
 * (`src/error/`, `src/common/`, `src/core.rs`, `src/rules/`, `src/scripture/`, and
 * `src/auditors/framework/`, cumulative `0x007F`). Performs strictly path validation and
 * filesystem metadata inspection -- private cipher bytes are never opened or read.
 *
 * ### Diagnostic & DAR Codes (1:1 Mirror of `src/error/codes.rs::DIAG_BUILD_*` & `sentinels.toml`)
 * - `[I-SEAL-0001 | Tryte5 246/0xF6 Proceed      | +1:PROCEED | exit 0]`: Mode A + Rung 0..6 ok.
 * - `[I-SEAL-0002 | Tryte5 245/0xF5 Await        | 0:AWAIT    | exit 0]`: Mode B public standby.
 * - `[E-SEAL-0003 | Tryte5 251/0xFB TrapParityCrc| -1:ROLLBACK| exit 1]`: Bad probe suffix.
 * - `[E-SEAL-0004 | Tryte5 248/0xF8 TrapBus      | -1:ROLLBACK| exit 1]`: Dir or foundation miss.
 * - `[E-CLI-0005  | Tryte5 255/0xFF NullSentinel | NULL:HALT  | exit 2]`: Path traversal/empty.
 * - `[E-CLI-0006  | Tryte5 243/0xF3 Halt         | NULL:HALT  | exit 2]`: Preflight tripwire.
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
// || +---[ O.3: Immutable Build Interface, Exit-Code, Tryte5 & Cargo Directive Pins | Z=0 PINS ]-----------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, POSIX exits (`0/1/2`), Rung-0 baton, Tryte5 trunks, DAR tags & Cargo directives.       | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Prevents silent cfg-name drift or Tryte5 code skew between Rung 0 (`build.rs`) & Rung 1 (`error/`). | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Verified compile-time in Block 4 `A.1` const calipers before Block 5 `main()` can compile.          | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Interface Revision, Exit Codes & Cargo Directive Contract ([MIN/REQ]) ]---------------------------- | || [O.3.1] EXIT_PN ||
// || | - - [ Group O.3.1.a: Rev 5, POSIX Exits, Rung-0 Baton & Probe Strings ] - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
/**
 * Cargo build-script interface ABI revision pin (`Rev 5`).
 *
 * Checked at compile time in Block 4 `A.1` and stamped onto every [`BuildFlightCard`] so
 * Block 5 `C.4` [`can_commit_build`] rejects stale or uninitialized flight records (`E-CLI-0006`).
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const BUILD_INTERFACE_REV: u32 = 5;                                                                            // ==| || [PIN] REV=5     ||
/**
 * POSIX exit code emitted for clean `+1:PROCEED` (Mode A) and `0:AWAIT` (Mode B) builds (`0`).
 *
 * # Diagnostic & DAR Codes
 * - `[I-SEAL-0001 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`
 * - `[I-SEAL-0002 | Tryte5 245/0xF5 Await   | 0:AWAIT]`
 */                                                                                                                  // | || [O.3] DOC_EX0   ||
pub const BUILD_EXIT_OK: u8 = 0;                                                                                     // | || [PIN] EXIT_0    ||
/**
 * POSIX exit code emitted for recoverable `-1:ROLLBACK` probe path faults (`1`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-SEAL-0003 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]` (wrong filename suffix)
 * - `[E-SEAL-0004 | Tryte5 248/0xF8 TrapBus       | -1:ROLLBACK]` (directory collision at target)
 */                                                                                                                  // | || [O.3] DOC_EX1   ||
pub const BUILD_EXIT_ROLLBACK: u8 = 1;                                                                               // | || [PIN] EXIT_1    ||
/**
 * POSIX exit code emitted for fail-closed `NULL:HALT` tripwires or traversal faults (`2`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-CLI-0005 | Tryte5 255/0xFF NullSentinel | NULL:HALT]` (empty/absolute/`..`/`\` path)
 * - `[E-CLI-0006 | Tryte5 243/0xF3 Halt         | NULL:HALT]` (self-audit or commit-gate failure)
 */                                                                                                                  // | || [O.3] DOC_EX2   ||
pub const BUILD_EXIT_HALT: u8 = 2;                                                                                   // | || [PIN] EXIT_2    ||
/**
 * Earned Rung-0 crate baton bit matching `src/registry.toml` (`0x0001`).
 *
 * Stamped onto [`BuildFlightCard::baton_mask`] strictly when [`build_triad_gate`] resolves to
 * `+1:PROCEED` or `0:AWAIT`; cleared to `0x0000` on `-1:ROLLBACK` or `NULL:HALT`.
 */                                                                                                                  // | || [O.3] DOC_BTN   ||
pub const BUILD_BATON_RUNG0: u32 = 0x0001;                                                                           // | || [PIN] BATON_R0  ||
/**
 * Earned Rung-1 crate baton bit matching `src/error/` (`0x0002`).
 *
 * Composed into [`SEALED_FOUNDATION_MASK`] (`0x007F`) once Rung 1 stands sealed at `+1:STANDARD`.
 */                                                                                                                  // | || [O.3] DOC_BR1   ||
pub const SEALED_BATON_RUNG1_ERROR: u32 = 0x0002;                                                                    // | || [PIN] BATON_R1  ||
/**
 * Earned Rung-2 crate baton bit matching `src/common/` (`0x0004`).
 *
 * Composed into [`SEALED_FOUNDATION_MASK`] (`0x007F`) once Rung 2 stands sealed at `+1:STANDARD`.
 */                                                                                                                  // | || [O.3] DOC_BR2   ||
pub const SEALED_BATON_RUNG2_COMMON: u32 = 0x0004;                                                                   // | || [PIN] BATON_R2  ||
/**
 * Earned Rung-3 crate baton bit matching `src/core.rs` (`0x0008`).
 *
 * Composed into [`SEALED_FOUNDATION_MASK`] (`0x007F`) once Rung 3 stands sealed at `+1:STANDARD`.
 */                                                                                                                  // | || [O.3] DOC_BR3   ||
pub const SEALED_BATON_RUNG3_CORE: u32 = 0x0008;                                                                     // | || [PIN] BATON_R3  ||
/**
 * Earned Rung-4 crate baton bit matching `src/rules/` (`0x0010`).
 *
 * Composed into [`SEALED_FOUNDATION_MASK`] (`0x007F`) once Rung 4 stands sealed at `+1:STANDARD`.
 */                                                                                                                  // | || [O.3] DOC_BR4   ||
pub const SEALED_BATON_RUNG4_RULES: u32 = 0x0010;                                                                    // | || [PIN] BATON_R4  ||
/**
 * Earned Rung-5 crate baton bit matching `src/scripture/` (`0x0020`).
 *
 * Composed into [`SEALED_FOUNDATION_MASK`] (`0x007F`) once Rung 5 stands sealed at `+1:STANDARD`.
 */                                                                                                                  // | || [O.3] DOC_BR5   ||
pub const SEALED_BATON_RUNG5_SCRIPTURE: u32 = 0x0020;                                                                // | || [PIN] BATON_R5  ||
/**
 * Earned Rung-6 crate baton bit matching `src/auditors/framework/` (`0x0040`).
 *
 * Composed into [`SEALED_FOUNDATION_MASK`] (`0x007F`) once Rung 6 stands sealed at `+1:STANDARD`.
 */                                                                                                                  // | || [O.3] DOC_BR6   ||
pub const SEALED_BATON_RUNG6_FRAMEWORK: u32 = 0x0040;                                                                // | || [PIN] BATON_R6  ||
/**
 * Cumulative sealed foundation baton spanning Rungs `0..6` (`build.rs`..`framework/`).
 *
 * Emitted to `rustc` via [`FOUNDATION_MASK_ENV_DIRECTIVE`] (`0x007F`) on committed builds.
 */                                                                                                                  // | || [O.3] DOC_FMK   ||
pub const SEALED_FOUNDATION_MASK: u32 = BUILD_BATON_RUNG0                                                            // | || [PIN] FMK_0     ||
    | SEALED_BATON_RUNG1_ERROR                                                                                       // | || [PIN] FMK_1     ||
    | SEALED_BATON_RUNG2_COMMON                                                                                      // | || [PIN] FMK_2     ||
    | SEALED_BATON_RUNG3_CORE                                                                                        // | || [PIN] FMK_3     ||
    | SEALED_BATON_RUNG4_RULES                                                                                       // | || [PIN] FMK_4     ||
    | SEALED_BATON_RUNG5_SCRIPTURE                                                                                   // | || [PIN] FMK_5     ||
    | SEALED_BATON_RUNG6_FRAMEWORK;                                                                                // ==| || [PIN] FMK=007F  ||
/**
 * Cargo `rustc-env` directive publishing the verified Rung `0..6` foundation baton (`0x007F`).
 */                                                                                                                  // | || [O.3] DOC_FENV  ||
pub const FOUNDATION_MASK_ENV_DIRECTIVE: &str =                                                                      // | || [PIN] FENV_0    ||
    "cargo::rustc-env=OMNI_SEALED_FOUNDATION_MASK=0x007F";                                                           // | || [PIN] FENV_1    ||
/**
 * Watched Rung `0..6` foundation paths passed to `cargo::rerun-if-changed=...` on commit.
 */                                                                                                                  // | || [O.3] DOC_FWP   ||
pub const FOUNDATION_WATCH_PATHS: [&str; 8] = [                                                                      // | || [PIN] FWP_0     ||
    "build.rs",                                                                                                      // | || [PIN] FWP_1     ||
    "src/registry.toml",                                                                                             // | || [PIN] FWP_2     ||
    "src/error",                                                                                                     // | || [PIN] FWP_3     ||
    "src/common",                                                                                                    // | || [PIN] FWP_4     ||
    "src/core.rs",                                                                                                   // | || [PIN] FWP_5     ||
    "src/rules",                                                                                                     // | || [PIN] FWP_6     ||
    "src/scripture",                                                                                                 // | || [PIN] FWP_7     ||
    "src/auditors/framework",                                                                                        // | || [PIN] FWP_8     ||
];                                                                                                                   // | || [PIN] FWP_E     ||
/**
 * Forty-nine sealed public Rung `0..6` foundation files watched by [`probe_foundation_rungs`].
 *
 * Deliberately excludes `.gitignore`d local-only `src/scripture/cipher.rs` so Mode B public
 * checkouts verify cleanly at `0:AWAIT` (`I-SEAL-0002`) without tripping `E-SEAL-0004`.
 */                                                                                                                  // | || [O.3] DOC_SFF   ||
pub const SEALED_FOUNDATION_FILES: [&str; 49] = [                                                                    // | || [PIN] SFF_0     ||
    "src/registry.toml",                                                                                             // | || [PIN] SFF_1     ||
    "src/error/codes.rs",                                                                                            // | || [PIN] SFF_2     ||
    "src/error/dar_ticket.rs",                                                                                       // | || [PIN] SFF_3     ||
    "src/error/log_msg.rs",                                                                                          // | || [PIN] SFF_4     ||
    "src/error/mod.rs",                                                                                              // | || [PIN] SFF_5     ||
    "src/common/ascii.rs",                                                                                           // | || [PIN] SFF_6     ||
    "src/common/paths.rs",                                                                                           // | || [PIN] SFF_7     ||
    "src/common/lex.rs",                                                                                             // | || [PIN] SFF_8     ||
    "src/common/vault.rs",                                                                                           // | || [PIN] SFF_9     ||
    "src/common/contracts.rs",                                                                                       // | || [PIN] SFF_10    ||
    "src/common/mod.rs",                                                                                             // | || [PIN] SFF_11    ||
    "src/core.rs",                                                                                                   // | || [PIN] SFF_12    ||
    "src/rules/schema.rs",                                                                                           // | || [PIN] SFF_13    ||
    "src/rules/builtin.rs",                                                                                          // | || [PIN] SFF_14    ||
    "src/rules/toml_loader.rs",                                                                                      // | || [PIN] SFF_15    ||
    "src/rules/tablet_loader.rs",                                                                                    // | || [PIN] SFF_16    ||
    "src/rules/track_policy.rs",                                                                                     // | || [PIN] SFF_17    ||
    "src/rules/parity.rs",                                                                                           // | || [PIN] SFF_18    ||
    "src/rules/mod.rs",                                                                                              // | || [PIN] SFF_19    ||
    "src/scripture/crypto.rs",                                                                                       // | || [PIN] SFF_20    ||
    "src/scripture/canon.rs",                                                                                        // | || [PIN] SFF_21    ||
    "src/scripture/cube.rs",                                                                                         // | || [PIN] SFF_22    ||
    "src/scripture/store.rs",                                                                                        // | || [PIN] SFF_23    ||
    "src/scripture/ledger_toml.rs",                                                                                  // | || [PIN] SFF_24    ||
    "src/scripture/ledger.rs",                                                                                       // | || [PIN] SFF_25    ||
    "src/scripture/study.rs",                                                                                        // | || [PIN] SFF_26    ||
    "src/scripture/cipher_seam.rs",                                                                                  // | || [PIN] SFF_27    ||
    "src/scripture/mod.rs",                                                                                          // | || [PIN] SFF_28    ||
    "src/auditors/framework/metadata/types.rs",                                                                      // | || [PIN] SFF_29    ||
    "src/auditors/framework/metadata/scan.rs",                                                                       // | || [PIN] SFF_30    ||
    "src/auditors/framework/metadata/verify.rs",                                                                     // | || [PIN] SFF_31    ||
    "src/auditors/framework/metadata/mod.rs",                                                                        // | || [PIN] SFF_32    ||
    "src/auditors/framework/opening/types.rs",                                                                       // | || [PIN] SFF_33    ||
    "src/auditors/framework/opening/scan.rs",                                                                        // | || [PIN] SFF_34    ||
    "src/auditors/framework/opening/verify.rs",                                                                      // | || [PIN] SFF_35    ||
    "src/auditors/framework/opening/mod.rs",                                                                         // | || [PIN] SFF_36    ||
    "src/auditors/framework/body/types.rs",                                                                          // | || [PIN] SFF_37    ||
    "src/auditors/framework/body/scan.rs",                                                                           // | || [PIN] SFF_38    ||
    "src/auditors/framework/body/verify.rs",                                                                         // | || [PIN] SFF_39    ||
    "src/auditors/framework/body/mod.rs",                                                                            // | || [PIN] SFF_40    ||
    "src/auditors/framework/audit/types.rs",                                                                         // | || [PIN] SFF_41    ||
    "src/auditors/framework/audit/scan.rs",                                                                          // | || [PIN] SFF_42    ||
    "src/auditors/framework/audit/verify.rs",                                                                        // | || [PIN] SFF_43    ||
    "src/auditors/framework/audit/mod.rs",                                                                           // | || [PIN] SFF_44    ||
    "src/auditors/framework/closing/types.rs",                                                                       // | || [PIN] SFF_45    ||
    "src/auditors/framework/closing/scan.rs",                                                                        // | || [PIN] SFF_46    ||
    "src/auditors/framework/closing/verify.rs",                                                                      // | || [PIN] SFF_47    ||
    "src/auditors/framework/closing/mod.rs",                                                                         // | || [PIN] SFF_48    ||
    "src/auditors/framework/mod.rs",                                                                                 // | || [PIN] SFF_49    ||
];                                                                                                                   // | || [PIN] SFF_E     ||
/**
 * Watched scripture folder passed to `cargo::rerun-if-changed=...`.
 *
 * Watching the parent folder guarantees Cargo re-runs `build.rs` whenever local-only
 * `src/scripture/cipher.rs` is added or removed between workstation and cloud checkouts.
 */                                                                                                                  // | || [O.3] DOC_DIR   ||
pub const SCRIPTURE_WATCH_DIR: &str = "src/scripture";                                                               // | || [PIN] WATCH_DIR ||
/**
 * Relative crate path of the `.gitignore`d local-only ALGO-02 cipher implementation.
 *
 * Probed strictly via filesystem metadata (`Path::is_dir` / `Path::is_file`) without ever
 * opening the file or reading private cryptographic material.
 */                                                                                                                  // | || [O.3] DOC_REL   ||
pub const LOCAL_CIPHER_REL_PATH: &str = "src/scripture/cipher.rs";                                                   // | || [PIN] REL_PATH  ||
/**
 * Synthetic self-audit token exercising the deterministic Mode B (`0:AWAIT`) standby branch.
 *
 * Allows Block 4 unit tests and self-audit probes to prove Mode B behavior on Mode A hosts
 * without mutating the working tree or touching `src/scripture/cipher.rs`.
 */                                                                                                                  // | || [O.3] DOC_STB   ||
pub const MODE_B_STANDBY_TOKEN: &str = "--mode-b-standby";                                                           // | || [PIN] MODE_B    ||
/**
 * Cargo `check-cfg` directive satisfying Rust 2024 `unexpected_cfgs` lints under `-D warnings`.
 *
 * Emitted on committed builds (`+1:PROCEED`/`0:AWAIT`) so `#[cfg(omni_has_local_cipher)]`
 * compiles warning-free regardless of whether Mode A or Mode B is active.
 */                                                                                                                  // | || [O.3] DOC_CHK   ||
pub const CHECK_CFG_DIRECTIVE: &str = "cargo::rustc-check-cfg=cfg(omni_has_local_cipher)";                           // | || [PIN] CHECK_CFG ||
/**
 * Cargo `rustc-cfg` directive emitted strictly on Mode A (`+1:PROCEED`) when `cipher.rs` exists.
 *
 * Enables local ALGO-02 V2 cryptographic minting and verification inside `src/scripture/`.
 */                                                                                                                  // | || [O.3] DOC_ENA   ||
pub const ENABLE_CFG_DIRECTIVE: &str = "cargo::rustc-cfg=omni_has_local_cipher";                                     // | || [PIN] ENA_CFG   ||
// || | - - [ Group O.3.1.b: Track-0 Tryte5 Sentinel Bytes & Rung-0 Diagnostic Code Tags ] - - - - - - - - - - - - - -  | || [GRP] O.3.1.b   ||
/**
 * Track 0 Tryte5 sentinel byte `243` (`0xF3` `OMNI_SENTINEL_HALT`) for `NULL:HALT` lockouts.
 *
 * Mirrors `Tryte5Trunk::Halt` in `src/error/codes.rs` and Track 0 `sentinels.toml`.
 */                                                                                                                  // | || [O.3] DOC_T243  ||
pub const BUILD_TRYTE5_HALT: u8 = 243;                                                                               // | || [PIN] T5_HALT   ||
/**
 * Track 0 Tryte5 sentinel byte `245` (`0xF5` `OMNI_SENTINEL_AWAIT`) for Mode B `0:AWAIT` builds.
 *
 * Mirrors `Tryte5Trunk::Await` in `src/error/codes.rs` and Track 0 `sentinels.toml`.
 */                                                                                                                  // | || [O.3] DOC_T245  ||
pub const BUILD_TRYTE5_AWAIT: u8 = 245;                                                                              // | || [PIN] T5_AWAIT  ||
/**
 * Track 0 Tryte5 sentinel byte `246` (`0xF6` `OMNI_SENTINEL_PROCEED`) for Mode A `+1:PROCEED`.
 *
 * Mirrors `Tryte5Trunk::Proceed` in `src/error/codes.rs` and Track 0 `sentinels.toml`.
 */                                                                                                                  // | || [O.3] DOC_T246  ||
pub const BUILD_TRYTE5_PROCEED: u8 = 246;                                                                            // | || [PIN] T5_PROC   ||
/**
 * Track 0 Tryte5 sentinel byte `248` (`0xF8` `OMNI_SENTINEL_TRAP_BUS`) for filesystem collisions.
 *
 * Mirrors `Tryte5Trunk::TrapBus` in `src/error/codes.rs` (`E-SEAL-0004`, `-1:ROLLBACK`).
 */                                                                                                                  // | || [O.3] DOC_T248  ||
pub const BUILD_TRYTE5_TRAP_BUS: u8 = 248;                                                                           // | || [PIN] T5_BUS    ||
/**
 * Track 0 Tryte5 sentinel byte `251` (`0xFB` `OMNI_SENTINEL_TRAP_PARITY_CRC`) for suffix drift.
 *
 * Mirrors `Tryte5Trunk::TrapParityCrc` in `src/error/codes.rs` (`E-SEAL-0003`, `-1:ROLLBACK`).
 */                                                                                                                  // | || [O.3] DOC_T251  ||
pub const BUILD_TRYTE5_TRAP_PARITY: u8 = 251;                                                                        // | || [PIN] T5_PARITY ||
/**
 * Track 0 Tryte5 sentinel byte `255` (`0xFF` `OMNI_TRIT_NULL_SENTINEL`) for traversal lockouts.
 *
 * Mirrors `Tryte5Trunk::NullSentinel` in `src/error/codes.rs` (`E-CLI-0005`, `NULL:HALT`).
 */                                                                                                                  // | || [O.3] DOC_T255  ||
pub const BUILD_TRYTE5_NULL: u8 = 255;                                                                               // | || [PIN] T5_NULL   ||
/**
 * Structured diagnostic tag for Mode A local cipher detection (`[I-SEAL-0001 | Tryte5 246]`).
 *
 * Mirrors `src/error/codes.rs::DIAG_BUILD_MODA_PROCEED`; emitted when `card.micro_si == +1`.
 */                                                                                                                  // | || [O.3] DOC_D1    ||
pub const BUILD_DIAG_MODA_PROCEED: &str = "I-SEAL-0001";                                                             // | || [PIN] D_MODA    ||
/**
 * Structured diagnostic tag for Mode B public standby (`[I-SEAL-0002 | Tryte5 245]`).
 *
 * Mirrors `src/error/codes.rs::DIAG_BUILD_MODB_AWAIT`; emitted when `card.micro_si == 0`.
 */                                                                                                                  // | || [O.3] DOC_D2    ||
pub const BUILD_DIAG_MODB_AWAIT: &str = "I-SEAL-0002";                                                               // | || [PIN] D_MODB    ||
/**
 * Structured diagnostic tag for bad probe target suffix (`[E-SEAL-0003 | Tryte5 251]`).
 *
 * Mirrors `src/error/codes.rs::DIAG_BUILD_BAD_SUFFIX`; raised on bad filename (`-1`, `exit 1`).
 */                                                                                                                  // | || [O.3] DOC_D3    ||
pub const BUILD_DIAG_BAD_SUFFIX: &str = "E-SEAL-0003";                                                               // | || [PIN] D_SUF     ||
/**
 * Structured diagnostic tag for directory collision at cipher path (`[E-SEAL-0004 | Tryte5 248]`).
 *
 * Mirrors `src/error/codes.rs::DIAG_BUILD_DIR_COLLIDE`; raised on directory target (`exit 1`).
 */                                                                                                                  // | || [O.3] DOC_D4    ||
pub const BUILD_DIAG_DIR_COLLIDE: &str = "E-SEAL-0004";                                                              // | || [PIN] D_DIR     ||
/**
 * Structured diagnostic tag for empty or traversal probe path (`[E-CLI-0005 | Tryte5 255]`).
 *
 * Mirrors `src/error/codes.rs::DIAG_BUILD_PATH_TRAVERSAL`; raised on empty/`/`/`..`/`\` (`exit 2`).
 */                                                                                                                  // | || [O.3] DOC_D5    ||
pub const BUILD_DIAG_PATH_TRAVERSAL: &str = "E-CLI-0005";                                                            // | || [PIN] D_TRAV    ||
/**
 * Structured diagnostic tag for Block 4 preflight or commit tripwire (`[E-CLI-0006 | Tryte5 243]`).
 *
 * Mirrors `src/error/codes.rs::DIAG_BUILD_PREFLIGHT_HALT`; raised on audit/commit trip (`exit 2`).
 */                                                                                                                  // | || [O.3] DOC_D6    ||
pub const BUILD_DIAG_PREFLIGHT_HALT: &str = "E-CLI-0006";                                                            // | || [PIN] D_HALT    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Quad-State Build Status & 12B Flight Card POD | Z=0 ONTOLOGY ]-----------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `BuildStatus` (`+1/0/-1/-2`) and zero-padding 12-byte `BuildFlightCard` preflight POD.      | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Maps Mode A (`+1`), Mode B (`0`), path faults (`-1`), and tripwires (`-2`) onto exact stack PODs.   | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(C)]` layout pinned to `12` bytes in Block 4 `A.1` static assertions.                        | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Build T4 Enum & 12B Flight Card Record ([STD]) ]--------------------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: BuildStatus & BuildFlightCard Layout ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
/**
 * Quad-state T4 outcome governing Mode A/B build-probe preflight (`+1/0/-1/-2`).
 *
 * Maps directly onto Track 0 `T4` weights (`Proceed = +1`, `Await = 0`, `Rollback = -1`,
 * `Halt = -2`) and POSIX exit codes via [`map_exit_u8`] and [`to_exit_code`].
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum BuildStatus {                                                                                               // | || [O.4] ST_DEF    ||
    /**
     * Nominal `+1:PROCEED` verdict: Mode A local `cipher.rs` file present (`exit 0`).
     *
     * # Diagnostic & DAR Code
     * - `[I-SEAL-0001 | Tryte5 246/0xF6 Proceed | +1:PROCEED]`
     */                                                                                                              // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /**
     * Balanced `0:AWAIT` verdict: Mode B public/cloud build without `cipher.rs` (`exit 0`).
     *
     * # Diagnostic & DAR Code
     * - `[I-SEAL-0002 | Tryte5 245/0xF5 Await | 0:AWAIT]`
     */                                                                                                              // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /**
     * Reject `-1:ROLLBACK` verdict: bad probe filename or directory collision (`exit 1`).
     *
     * # Diagnostic & DAR Codes
     * - `[E-SEAL-0003 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`
     * - `[E-SEAL-0004 | Tryte5 248/0xF8 TrapBus | -1:ROLLBACK]`
     */                                                                                                              // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /**
     * Fail-closed `NULL:HALT` verdict (`-2`): traversal path or preflight tripwire (`exit 2`).
     *
     * # Diagnostic & DAR Codes
     * - `[E-CLI-0005 | Tryte5 255/0xFF NullSentinel | NULL:HALT]`
     * - `[E-CLI-0006 | Tryte5 243/0xF3 Halt | NULL:HALT]`
     */                                                                                                              // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Build Flight Card POD.
 *
 * Synthesized in Block 5 `C.1` [`build_flight_card`], projected onto Double-Rail DAR codes in
 * `C.2` ([`project_build_rail_label`], [`project_build_tryte5`], [`project_build_diag_tag`]),
 * and verified by the `C.4` atomic commit gate ([`can_commit_build`], [`commit_build_directives`]).
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct BuildFlightCard {                                                                                         // | || [O.4] FC_DEF    ||
    /**
     * Interface revision stamped by preflight (`BUILD_INTERFACE_REV == 5`).
     */                                                                                                              // | || [O.4] FC_F1     ||
    pub rev: u32,                                                                                                    // | || [POD] REV       ||
    /**
     * Cumulative earned readiness baton bitmask (`0x007F` on `>= 0:AWAIT`, `0x0000` on fault).
     */                                                                                                              // | || [O.4] FC_F2     ||
    pub baton_mask: u32,                                                                                             // | || [POD] BATON     ||
    /**
     * Macro `CPI-` rail ground clarity (`+1` self-audit clear, `-2` tripwire halted).
     */                                                                                                              // | || [O.4] FC_F3     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /**
     * Micro `-SI` rail Mode A/B verdict (`+1` Mode A, `0` Mode B, `-1` fault, `-2` halt).
     */                                                                                                              // | || [O.4] FC_F4     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /**
     * Deterministic POSIX process exit code mapped from `micro_si` (`0`, `1`, or `2`).
     */                                                                                                              // | || [O.4] FC_F5     ||
    pub exit_code: u8,                                                                                               // | || [POD] EXIT      ||
    /**
     * Explicit zero alignment pad byte locking exact 12-byte C-ABI size (`0`).
     */                                                                                                              // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Build Proof Sheet POD synthesized in Block 4 `A.5`.
 *
 * Evaluates Block 4 criteria (`A.1..A.4`) once (`1x`) and locks `earned_baton` non-zero strictly
 * when `validity > 0` and `t4_verdict >= 0` (`I-SEAL-0001` or `I-SEAL-0002`); zeroes `earned_baton`
 * on any `-1:ROLLBACK` (`E-SEAL-0003`/`E-SEAL-0004`) or `NULL:HALT` (`E-CLI-0005`/`E-CLI-0006`).
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct BuildProofSheet {                                                                                         // | || [O.4] PS_DEF    ||
    /** Earned Rung-0 baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`). */                              // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /** Four-bit pass mask across `A.1..A.4` (`0x000F` when all 4 sections hold). */                                 // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /** Zero when clean, else numeric Rung-0 DAR subcode (`3`, `4`, `5`, or `6`). */                                 // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /** Section 1 (`A.1` static proof calipers) T4 verdict (`+1` or `-2`). */                                        // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /** Section 2 (`A.2` self-audit fault containment) T4 verdict (`+1` or `-2`). */                                 // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /** Section 3 (`A.3` live path probe verdict) T4 verdict (`+1`, `0`, `-1`, or `-2`). */                          // | || [O.4] PS_F6     ||
    pub sec3_triad: i8,                                                                                              // | || [POD] PS_S3     ||
    /** Section 4 (`A.4` emergent readiness invariant) T4 verdict (`+1`, `0`, `-1`, or `-2`). */                     // | || [O.4] PS_F7     ||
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
// ||   : For Everyday Builders: Keeps build detection tiny and safe so local PC and cloud builds both stay clean.      : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Pins `std::path::Path`, `ExitCode`, Tryte5 trunks, diagnostic tags, and 12B      : || [O.5] INTERMED  ||
// ||   :   `BuildFlightCard` cleanly in Block 2 before Block 3 defines path-validation and existence probes.           : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep, zero-unsafe, zero-heap Rung-0 `rust_opening.bin` intake       : || [O.5] ENGINE    ||
// ||   :   locking Rev 5, `0x0001` baton, POSIX `0/1/2` exits & `#[repr(C)]` POD while reserving `main()` for Block 5. : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.bin | zero_deps=true | zero_heap=true | repr_c=true | zero_unsafe=true     : || [O.6] POSTURE   ||
// ||   : @intake_posture+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=5                : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Mode A/B Path Guard & Presence Probe      | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] map_exit_u8 | [B.2] validate_probe | [B.3] probe_cipher | [B.4] WHY/Contract  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.bin | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]-----+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] map_exit_u8    : Deterministic const mapper from `BuildStatus` to POSIX `u8`.      | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] validate_probe : Pure zero-I/O relative path & traversal guard (`Proceed/..`).     | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     probe_cipher   : Metadata-only Mode A/B presence probe (never reads key bytes).    | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY    : Strict zero-`main()` / zero-`#[cfg(test)]` Body contract lock.    | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Deterministic T4-to-POSIX Exit Mapper | Z=0 EXIT_MAP ]----------------------------------------+ || [B.1] EXIT_MAP  ||
// || | DOC: WHAT - Converts Quad-State `BuildStatus` into stable POSIX `u8` and `std::process::ExitCode` values.       | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Cargo build scripts must exit `0` for Mode A/B and non-zero (`1`/`2`) only on verified faults.      | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - `map_exit_u8` is pure `const fn`; `to_exit_code` wraps it in `ExitCode::from` with zero allocation. | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Quad-State Exit Code Translators ([MIN/REQ]) ]----------------------------------------------------- | || [B.1.1] MAP_FNS ||
// || | - - [ Group B.1.1.a: Const u8 Mapper & ExitCode Adapter ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
/**
 * Translates [`BuildStatus`] into a deterministic POSIX exit code (`0`, `1`, or `2`).
 *
 * Pure `const fn` with zero allocation or OS interaction so exit-code polarity is proven at
 * compile time in Block 4 `A.1` and reused identically across `build_flight_card` and `main()`.
 *
 * # Diagnostic & DAR Codes
 * - `Proceed` (`I-SEAL-0001`, Tryte5 `246`) | `Await` (`I-SEAL-0002`, Tryte5 `245`) -> `0`
 * - `Rollback` (`E-SEAL-0003`/`E-SEAL-0004`, Tryte5 `251`/`248`) -> `1`
 * - `Halt` (`E-CLI-0005`/`E-CLI-0006`, Tryte5 `255`/`243`) -> `2`
 */                                                                                                                  // | || [B.1] DOC_U8    ||
#[must_use]                                                                                                          // | || [B.1] MU_U8     ||
pub const fn map_exit_u8(status: BuildStatus) -> u8 {                                                                // | || [B.1] FN_U8     ||
    match status {                                                                                                   // | || [B.1] U8_M      ||
        BuildStatus::Proceed | BuildStatus::Await => BUILD_EXIT_OK,                                                // ==| || [B.1] U8_OK     ||
        BuildStatus::Rollback => BUILD_EXIT_ROLLBACK,                                                                // | || [B.1] U8_RB     ||
        BuildStatus::Halt => BUILD_EXIT_HALT,                                                                        // | || [B.1] U8_HL     ||
    }                                                                                                                // | || [B.1] U8_ME     ||
}                                                                                                                    // | || [B.1] FN_U8E    ||
/**
 * Wraps [`map_exit_u8`] into a standard [`ExitCode`] without panicking or allocating.
 *
 * # Diagnostic & DAR Codes
 * Preserves the exact POSIX mapping (`0` = `I-SEAL-0001`/`I-SEAL-0002`, `1` = `E-SEAL-0003`/
 * `E-SEAL-0004`, `2` = `E-CLI-0005`/`E-CLI-0006`) for Cargo build-script termination.
 */                                                                                                                  // | || [B.1] DOC_EC    ||
pub fn to_exit_code(status: BuildStatus) -> ExitCode {                                                               // | || [B.1] FN_EC     ||
    ExitCode::from(map_exit_u8(status))                                                                              // | || [B.1] EC_RET    ||
}                                                                                                                    // | || [B.1] FN_ECE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Pure Relative Probe Path Classifier | Z=0 PATH_GUARD ]--------------------------------------+ || [B.2] PATH_GRD  ||
// || | DOC: WHAT - Classifies probe target strings without disk I/O into nominal, Mode B standby, rollback, or halt.   | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Rejects empty strings, absolute paths, `..` traversal, or bad file suffixes before any stat call.   | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `&str` inspection returning `BuildStatus` with zero heap allocation or filesystem mutation.    | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Stack-Only Probe Path Validator ([MIN/REQ]) ]------------------------------------------------------ | || [B.2.1] CLS_FN  ||
// || | - - [ Group B.2.1.a: Traversal, Standby & Cipher-Suffix Path Guard ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
/**
 * Validates a relative cipher probe path with zero disk I/O before filesystem metadata inspection.
 *
 * Rejects empty strings, absolute `/` roots, parent traversal `..`, and backslash `\` separators
 * fail-closed before enforcing the mandatory `cipher.rs` filename suffix.
 *
 * # Diagnostic & DAR Codes
 * - `MODE_B_STANDBY_TOKEN` -> `BuildStatus::Await` (`[I-SEAL-0002 | Tryte5 245/0xF5 Await]`)
 * - Empty, `/`, `..`, or `\` -> `BuildStatus::Halt` (`[E-CLI-0005 | Tryte5 255/0xFF NullSentinel]`)
 * - Missing `cipher.rs` suffix -> `BuildStatus::Rollback` (`[E-SEAL-0003 | Tryte5 251/0xFB]`)
 * - Valid relative `cipher.rs` path -> `BuildStatus::Proceed` (`[I-SEAL-0001 | Tryte5 246/0xF6]`)
 */                                                                                                                  // | || [B.2] DOC_CLS   ||
#[must_use]                                                                                                          // | || [B.2] MU_CLS    ||
pub fn validate_probe_rel_path(rel_path: &str) -> BuildStatus {                                                      // | || [B.2] FN_CLS    ||
    if rel_path == MODE_B_STANDBY_TOKEN {                                                                            // | || [B.2] CLS_STB   ||
        return BuildStatus::Await;                                                                                   // | || [B.2] CLS_AW    ||
    }                                                                                                                // | || [B.2] CLS_STBE  ||
    if rel_path.is_empty()                                                                                           // | || [B.2] CLS_EMP   ||
        || rel_path.starts_with('/')                                                                                 // | || [B.2] CLS_ABS   ||
        || rel_path.contains("..")                                                                                   // | || [B.2] CLS_DOT   ||
        || rel_path.contains('\\')                                                                                   // | || [B.2] CLS_BSL   ||
    {                                                                                                                // | || [B.2] CLS_HB    ||
        return BuildStatus::Halt;                                                                                    // | || [B.2] CLS_HALT  ||
    }                                                                                                                // | || [B.2] CLS_HE    ||
    if !rel_path.ends_with("cipher.rs") {                                                                            // | || [B.2] CLS_SUF   ||
        return BuildStatus::Rollback;                                                                                // | || [B.2] CLS_RB    ||
    }                                                                                                                // | || [B.2] CLS_SE    ||
    BuildStatus::Proceed                                                                                           // ==| || [B.2] CLS_OK    ||
}                                                                                                                    // | || [B.2] FN_CLSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Metadata-Only Mode A/B Presence Probe | Z=0 PRESENCE ]----------------------------------------+ || [B.3] PRESENCE  ||
// || | DOC: WHAT - Probes whether `rel_path` exists as a regular file (Mode A) or is absent on disk (Mode B).          | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Guards secret sovereignty by inspecting filesystem metadata only; private bytes are never opened.   | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `validate_probe_rel_path` first, then checks `Path::is_dir` / `Path::is_file` cleanly.        | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Zero-Read Local Cipher Presence Probe ([STD]) ]---------------------------------------------------- | || [B.3.1] PRB_FN  ||
// || | - - [ Group B.3.1.a: Mode A File-Present vs Mode B Absent Classifier ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/**
 * Verifies with zero heap allocation that every relative path in `files` exists as a regular file.
 *
 * Used by [`probe_foundation_rungs`] to guard all `49` sealed public Rung `0..6` artifacts.
 */                                                                                                                  // | || [B.3] DOC_VFS   ||
#[must_use]                                                                                                          // | || [B.3] MU_VFS    ||
pub fn verify_foundation_slice(files: &[&str]) -> bool {                                                             // | || [B.3] FN_VFS    ||
    let mut i = 0usize;                                                                                              // | || [B.3] VFS_I     ||
    while i < files.len() {                                                                                          // | || [B.3] VFS_LP    ||
        let p = files[i];                                                                                            // | || [B.3] VFS_P     ||
        if p.is_empty() || !Path::new(p).is_file() {                                                                 // | || [B.3] VFS_CHK   ||
            return false;                                                                                            // | || [B.3] VFS_NO    ||
        }                                                                                                            // | || [B.3] VFS_CE    ||
        i += 1;                                                                                                      // | || [B.3] VFS_INC   ||
    }                                                                                                                // | || [B.3] VFS_LPE   ||
    true                                                                                                           // ==| || [B.3] VFS_OK    ||
}                                                                                                                    // | || [B.3] FN_VFSE   ||
/**
 * Probes sealed Rung `0..6` foundation files (`SEALED_FOUNDATION_FILES`) via stack-only stat calls.
 *
 * # Diagnostic & DAR Codes
 * - All `49` public files ok -> `BuildStatus::Proceed` (`[I-SEAL-0001 | Tryte5 246/0xF6 Proceed]`)
 * - Any sealed foundation file missing -> `BuildStatus::Rollback` (`[E-SEAL-0004 | Tryte5 248]`)
 */                                                                                                                  // | || [B.3] DOC_PFR   ||
#[must_use]                                                                                                          // | || [B.3] MU_PFR    ||
pub fn probe_foundation_rungs() -> BuildStatus {                                                                     // | || [B.3] FN_PFR    ||
    if verify_foundation_slice(&SEALED_FOUNDATION_FILES) {                                                           // | || [B.3] PFR_IF    ||
        BuildStatus::Proceed                                                                                       // ==| || [B.3] PFR_OK    ||
    } else {                                                                                                         // | || [B.3] PFR_EL    ||
        BuildStatus::Rollback                                                                                        // | || [B.3] PFR_RB    ||
    }                                                                                                                // | || [B.3] PFR_END   ||
}                                                                                                                    // | || [B.3] FN_PFRE   ||
/**
 * Probes Mode A (`Proceed`) vs Mode B (`Await`) via metadata only without reading cipher bytes.
 *
 * Calls [`validate_probe_rel_path`] upfront so malformed or traversal paths never reach the OS
 * filesystem API, then verifies [`probe_foundation_rungs`] (`49` Rung `0..6` files) before
 * checking `Path::is_dir` and `Path::is_file` -- private ALGO-02 key bytes are never opened.
 *
 * # Diagnostic & DAR Codes
 * - Regular file present + Rung 0..6 ok -> `BuildStatus::Proceed` (`[I-SEAL-0001 | Tryte5 246]`)
 * - Path absent + Rung 0..6 ok -> `BuildStatus::Await` (`[I-SEAL-0002 | Tryte5 245/0xF5 Await]`)
 * - Directory collision or foundation miss -> `BuildStatus::Rollback` (`[E-SEAL-0004 | 248]`)
 * - Propagates `E-SEAL-0003` (`Rollback`) and `E-CLI-0005` (`Halt`) from syntax validation.
 */                                                                                                                  // | || [B.3] DOC_PRB   ||
#[must_use]                                                                                                          // | || [B.3] MU_PRB    ||
pub fn probe_cipher_status(rel_path: &str) -> BuildStatus {                                                          // | || [B.3] FN_PRB    ||
    let syntax = validate_probe_rel_path(rel_path);                                                                  // | || [B.3] PRB_SYN   ||
    if syntax != BuildStatus::Proceed {                                                                              // | || [B.3] PRB_FWD   ||
        return syntax;                                                                                               // | || [B.3] PRB_RET   ||
    }                                                                                                                // | || [B.3] PRB_FE    ||
    if probe_foundation_rungs() != BuildStatus::Proceed {                                                            // | || [B.3] PRB_FND   ||
        return BuildStatus::Rollback;                                                                                // | || [B.3] PRB_FRB   ||
    }                                                                                                                // | || [B.3] PRB_FNDE  ||
    let target = Path::new(rel_path);                                                                                // | || [B.3] PRB_PTH   ||
    if target.is_dir() {                                                                                             // | || [B.3] PRB_DIR   ||
        BuildStatus::Rollback                                                                                        // | || [B.3] PRB_RB    ||
    } else if target.is_file() {                                                                                     // | || [B.3] PRB_FIL   ||
        BuildStatus::Proceed                                                                                       // ==| || [B.3] PRB_MODA  ||
    } else {                                                                                                         // | || [B.3] PRB_ABS   ||
        BuildStatus::Await                                                                                           // | || [B.3] PRB_MODB  ||
    }                                                                                                                // | || [B.3] PRB_END   ||
}                                                                                                                    // | || [B.3] FN_PRBE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Keeps exit-code mapping and file-existence checking clean and separate from `main()`.  : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Separates pure `&str` path validation from `Path::is_file` probing so every      : || [B.4] INTERMED  ||
// ||   :   branch (`Proceed/Await/Rollback/Halt`) is unit-testable without mutating files or touching key material.    : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep, zero-unsafe, zero-heap `rust_body.bin` upholding strict       : || [B.4] ENGINE    ||
// ||   :   `no_leak=true` separation (`fn main()` dwells strictly in Block 5 `C.1 [EXEC]`, tests in Block 4 `A.4`).    : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.bin | archetype=operational | subsystems=3 | zero_deps=true | zero_heap=true   : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri | schema_tier=standard                         : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ subsections=3 | groups=3                                                                      : || [B.4] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Build Probe 4x4 Bench   | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Build Probe 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]-----------------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.bin : Cargo build-probe preflight bench, Signal Triad, DAR map & Proof Sheet.              | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 6 compile-time const assertions pinning Rev 5, exits, Tryte5 & 12B/16B PODs. | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `build_self_audit` exercising Mode A/B, suffix-fault, and traversal vectors. | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `build_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP` pointers.        | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Unit Suite  : 4-section `#[cfg(test)]` suite covering C.2 projection & C.4 commit gates.   | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `build_proof_sheet` (16B POD, 1x eval, earned baton relay).       | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`AUDIT --> CLOSING`).                  | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED (Mode A/0) | 0:AWAIT (Mode B/0) | -1:ROLLBACK (fault/1) | NULL:HALT (preflight/2).     | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (5 Compile-Time Build Calipers) | Z=0 CALIBERS ]----------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks 5 compile-time `const _: () = assert!` calipers across Rev 5, exits, Tryte5 & 12B POD size.   | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents silent POSIX exit-code, Tryte5 trunk, or FlightCard ABI drift before Cargo runs `build.rs`.| || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Zero runtime cost; evaluated by `rustc` prior to Block 5 `fn main()` compilation.                   | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Revision, Exit-Code, Tryte5 & Layout Assertions ([MIN/REQ]) ]------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Five Zero-Cost Compile-Time Build Calipers ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(                                                                                               // | || [A.1] REV_OPEN  ||
    BUILD_INTERFACE_REV == 5                                                                                         // | || [A.1] REV_V5    ||
        && BUILD_BATON_RUNG0 == 0x0001                                                                               // | || [A.1] REV_R0    ||
        && SEALED_FOUNDATION_MASK == 0x007F                                                                          // | || [A.1] REV_FMK   ||
        && FOUNDATION_WATCH_PATHS.len() == 8                                                                         // | || [A.1] REV_FWP   ||
        && SEALED_FOUNDATION_FILES.len() == 49                                                                       // | || [A.1] REV_SFF   ||
);                                                                                                                 // ==| || [A.1] REV_PIN   ||
const _: () = assert!(BUILD_EXIT_OK == 0 && BUILD_EXIT_ROLLBACK == 1 && BUILD_EXIT_HALT == 2);                     // ==| || [A.1] EXIT_PIN  ||
const _: () = assert!(                                                                                               // | || [A.1] T5_OPEN   ||
    BUILD_TRYTE5_HALT == 243 && BUILD_TRYTE5_AWAIT == 245 && BUILD_TRYTE5_PROCEED == 246                             // | || [A.1] T5_LOW    ||
        && BUILD_TRYTE5_TRAP_BUS == 248 && BUILD_TRYTE5_TRAP_PARITY == 251                                           // | || [A.1] T5_MID    ||
        && BUILD_TRYTE5_NULL == 255                                                                                  // | || [A.1] T5_HIGH   ||
);                                                                                                                 // ==| || [A.1] T5_PIN    ||
const _: () = assert!(core::mem::size_of::<BuildFlightCard>() == 12);                                              // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<BuildProofSheet>() == 16);                                              // ==| || [A.1] PS_SIZE   ||
/**
 * Compile-time static proof latch certifying Rev 5, exits, Tryte5 & 12B/16B POD layout (`true`).
 *
 * Consumed in `A.5` [`build_proof_sheet`] at zero runtime cost so Block 4 `A.1` never re-checks
 * compile-time invariants dynamically.
 */                                                                                                                  // | || [A.1] DOC_SPOK  ||
pub const BUILD_STATIC_PROOF_OK: bool = BUILD_INTERFACE_REV == 5                                                     // | || [A.1] SPOK_1    ||
    && BUILD_BATON_RUNG0 == 0x0001                                                                                   // | || [A.1] SPOK_2    ||
    && SEALED_FOUNDATION_MASK == 0x007F                                                                              // | || [A.1] SPOK_2B   ||
    && FOUNDATION_WATCH_PATHS.len() == 8                                                                             // | || [A.1] SPOK_2C   ||
    && SEALED_FOUNDATION_FILES.len() == 49                                                                           // | || [A.1] SPOK_2D   ||
    && BUILD_EXIT_OK == 0                                                                                            // | || [A.1] SPOK_3    ||
    && BUILD_EXIT_ROLLBACK == 1                                                                                      // | || [A.1] SPOK_4    ||
    && BUILD_EXIT_HALT == 2                                                                                          // | || [A.1] SPOK_5    ||
    && core::mem::size_of::<BuildFlightCard>() == 12                                                                 // | || [A.1] SPOK_6    ||
    && core::mem::size_of::<BuildProofSheet>() == 16;                                                              // ==| || [A.1] SPOK_END  ||
const _: () = assert!(                                                                                               // | || [A.1] T4_OPEN   ||
    (BuildStatus::Proceed as i8) == 1 && (BuildStatus::Await as i8) == 0                                             // | || [A.1] T4_POS    ||
        && (BuildStatus::Rollback as i8) == -1 && (BuildStatus::Halt as i8) == -2                                    // | || [A.1] T4_NEG    ||
);                                                                                                                 // ==| || [A.1] T4_PIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive Build Self-Audit) | Z=0 RUNTIME PROBE ]-------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Runs `build_self_audit` proving directive pins, Tryte5 tags, exit maps & path guards without I/O.   | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees Cargo never emits malformed `rustc-cfg` lines if constants or path guards regress.       | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive pure check invoked by Block 4 `build_triad_gate` and Block 5 `commit_build_*`.      | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Stack-Only Build Preflight Self-Audit ([MIN/REQ]) ]------------------------------------------------ | || [A.2.1] PROBES  ||
// || | - - [ Group A.2.1.a: Directive-Pin, Exit-Map & Fault-Inversion Self-Audit ] - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * Executes a non-destructive preflight self-audit across nominal and adversarial vectors.
 *
 * Verifies watch paths, Cargo directive prefixes, diagnostic tag pins (`I-SEAL-0001..E-CLI-0006`),
 * `T4 -> POSIX` exit-code translation, and path-guard fault inversion without touching disk.
 *
 * # Errors
 * Returns `Err("[E-CLI-0006] build.rs preflight self-audit failed: ...")` (`Tryte5 243/0xF3 Halt`)
 * if any immutable directive pin, tag constant, exit map, or traversal guard has drifted.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn build_self_audit() -> Result<(), &'static str> {                                                              // | || [A.2] SELF      ||
    if SCRIPTURE_WATCH_DIR != "src/scripture"                                                                        // | || [A.2] SA_DIR    ||
        || !LOCAL_CIPHER_REL_PATH.ends_with("cipher.rs")                                                             // | || [A.2] SA_REL    ||
        || !CHECK_CFG_DIRECTIVE.starts_with("cargo::rustc-check-cfg=")                                               // | || [A.2] SA_CHK    ||
        || !ENABLE_CFG_DIRECTIVE.starts_with("cargo::rustc-cfg=")                                                    // | || [A.2] SA_ENA    ||
        || !FOUNDATION_MASK_ENV_DIRECTIVE                                                                            // | || [A.2] SA_FENV1  ||
            .starts_with("cargo::rustc-env=OMNI_SEALED_FOUNDATION_MASK=")                                            // | || [A.2] SA_FENV2  ||
        || SEALED_FOUNDATION_MASK != 0x007F                                                                          // | || [A.2] SA_FMK    ||
        || verify_foundation_slice(&["src/nonexistent_foundation_probe.rs"])                                         // | || [A.2] SA_VFS    ||
        || BUILD_DIAG_MODA_PROCEED != "I-SEAL-0001"                                                                  // | || [A.2] SA_D1     ||
        || BUILD_DIAG_MODB_AWAIT != "I-SEAL-0002"                                                                    // | || [A.2] SA_D2     ||
        || BUILD_DIAG_BAD_SUFFIX != "E-SEAL-0003"                                                                    // | || [A.2] SA_D3     ||
        || BUILD_DIAG_DIR_COLLIDE != "E-SEAL-0004"                                                                   // | || [A.2] SA_D4     ||
        || BUILD_DIAG_PATH_TRAVERSAL != "E-CLI-0005"                                                                 // | || [A.2] SA_D5     ||
        || BUILD_DIAG_PREFLIGHT_HALT != "E-CLI-0006"                                                                 // | || [A.2] SA_D6     ||
        || map_exit_u8(BuildStatus::Proceed) != BUILD_EXIT_OK                                                        // | || [A.2] SA_OK1    ||
        || map_exit_u8(BuildStatus::Await) != BUILD_EXIT_OK                                                          // | || [A.2] SA_OK2    ||
        || map_exit_u8(BuildStatus::Rollback) != BUILD_EXIT_ROLLBACK                                                 // | || [A.2] SA_FAIL1  ||
        || map_exit_u8(BuildStatus::Halt) != BUILD_EXIT_HALT                                                         // | || [A.2] SA_FAIL2  ||
        || validate_probe_rel_path(LOCAL_CIPHER_REL_PATH) != BuildStatus::Proceed                                    // | || [A.2] SA_PATH   ||
        || validate_probe_rel_path(MODE_B_STANDBY_TOKEN) != BuildStatus::Await                                       // | || [A.2] SA_MODB   ||
        || validate_probe_rel_path("src/scripture/not_cipher.txt") != BuildStatus::Rollback                          // | || [A.2] SA_SUF    ||
        || validate_probe_rel_path("") != BuildStatus::Halt                                                          // | || [A.2] SA_EMPTY  ||
        || validate_probe_rel_path("../cipher.rs") != BuildStatus::Halt                                              // | || [A.2] SA_TRAV   ||
    {                                                                                                                // | || [A.2] SA_CB     ||
        return Err("[E-CLI-0006] build.rs preflight self-audit failed: pin or guard drifted");                       // | || [A.2] SA_ERR    ||
    }                                                                                                                // | || [A.2] SA_CE     ||
    Ok(())                                                                                                         // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Assertions, Signal Triad & DAR Map | AUDIT --> CLOSING ]----------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `build_triad_gate` (`Catch`/`Throw`/`Tripwire`) and publishes 4-Signal Quad + `DAR_MAP`.       | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees `main()` locks fail-closed (`Halt` -> `exit 2`) if preflight self-audit breaks.          | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Composes `build_self_audit` + `probe_cipher_status` cleanly before Block 5 emits Cargo lines.       | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Live Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------- | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: Preflight Interlock & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/**
 * Runs the live Signal Triad interlock gate returning `Proceed`, `Await`, `Rollback`, or `Halt`.
 *
 * Executes [`build_self_audit`] first so any broken axiom fails closed to `BuildStatus::Halt`
 * before delegating to [`probe_cipher_status`].
 *
 * # Diagnostic & DAR Codes
 * - Self-audit failure -> `BuildStatus::Halt` (`[E-CLI-0006 | Tryte5 243/0xF3 Halt]`)
 * - Otherwise forwards `I-SEAL-0001` (`Proceed`), `I-SEAL-0002` (`Await`),
 *   `E-SEAL-0003`/`E-SEAL-0004` (`Rollback`), or `E-CLI-0005` (`Halt`).
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] TG_MU     ||
pub fn build_triad_gate(rel_path: &str) -> BuildStatus {                                                             // | || [A.3] TRIAD_FN  ||
    if build_self_audit().is_err() {                                                                                 // | || [A.3] GATE_WIRE ||
        return BuildStatus::Halt;                                                                                    // | || [A.3] HALT_RET  ||
    }                                                                                                                // | || [A.3] GATE_END  ||
    probe_cipher_status(rel_path)                                                                                  // ==| || [A.3] DISPATCH  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Audit Signal Semantics                              | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_probe_pins@R20 | A.2=self_audit@R10 | A.3=triad_gate@R15 | A.4=build_unit_suite@R5           | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Four-Section Ontological Unit Suite | Z=0 UNIT_TESTS ]----------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Runs 4 inline `#[cfg(test)]` tests (Always Pass, Never Fail, Invariants & Limits, Emergence).       | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Verifies Mode A/B path classification, C.2 projection, C.4 commit gates & Flight Card readiness.    | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]`; zero test code leaks into Blocks 2, 3, or 5.                | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Inline Build-Probe Unit Tests ([STD]) ]----------------------------------------------- | || [A.4.1] UNIT_MOD||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TEST  ||
mod tests {                                                                                                          // | || [A.4] MOD_OPEN  ||
    use super::*;                                                                                                    // | || [A.4] USE_SUPER ||
    #[test]                                                                                                          // | || [A.4] T1_ATTR   ||
    fn test_build_sec1_always_pass() {                                                                               // | || [A.4] SEC1_PASS ||
        assert_eq!(validate_probe_rel_path(LOCAL_CIPHER_REL_PATH), BuildStatus::Proceed);                            // | || [A.4] T1_PATH   ||
        let card = build_flight_card(MODE_B_STANDBY_TOKEN);                                                          // | || [A.4] T1_CARD   ||
        assert_eq!(build_triad_gate(MODE_B_STANDBY_TOKEN), BuildStatus::Await);                                      // | || [A.4] T1_MODB   ||
        assert_eq!(project_build_rail_label(&card), "CLEAR:AWAIT");                                                  // | || [A.4] T1_RAIL   ||
        assert_eq!(project_build_tryte5(&card), BUILD_TRYTE5_AWAIT);                                                 // | || [A.4] T1_T5     ||
        assert_eq!(project_build_diag_tag(&card), BUILD_DIAG_MODB_AWAIT);                                            // | || [A.4] T1_TAG    ||
        assert_eq!(probe_foundation_rungs(), BuildStatus::Proceed);                                                  // | || [A.4] T1_FND    ||
        assert!(verify_foundation_slice(&SEALED_FOUNDATION_FILES));                                                  // | || [A.4] T1_SFF    ||
        assert!(can_commit_build(&card));                                                                            // | || [A.4] T1_CMT    ||
    }                                                                                                                // | || [A.4] T1_END    ||
    #[test]                                                                                                          // | || [A.4] T2_ATTR   ||
    fn test_build_sec2_never_fail() {                                                                                // | || [A.4] SEC2_FAIL ||
        let bad_suf = build_flight_card("src/scripture/wrong.txt");                                                  // | || [A.4] T2_SUF    ||
        let bad_trv = build_flight_card("../src/scripture/cipher.rs");                                               // | || [A.4] T2_TRV    ||
        assert_eq!(build_triad_gate(""), BuildStatus::Halt);                                                         // | || [A.4] T2_EMP    ||
        assert_eq!(project_build_rail_label(&bad_suf), "THROW:ROLLBACK");                                            // | || [A.4] T2_RBR    ||
        assert_eq!(project_build_diag_tag(&bad_suf), BUILD_DIAG_BAD_SUFFIX);                                         // | || [A.4] T2_RBD    ||
        assert!(!can_commit_build(&bad_suf));                                                                        // | || [A.4] T2_RBC    ||
        assert!(commit_build_directives(&bad_suf).is_err());                                                         // | || [A.4] T2_RBE    ||
        assert_eq!(project_build_rail_label(&bad_trv), "TRIP:HALT");                                                 // | || [A.4] T2_HLR    ||
        assert_eq!(project_build_tryte5(&bad_trv), BUILD_TRYTE5_NULL);                                               // | || [A.4] T2_HL5    ||
        assert!(!can_commit_build(&bad_trv));                                                                        // | || [A.4] T2_HLC    ||
        assert!(commit_build_directives(&bad_trv).is_err());                                                         // | || [A.4] T2_HLE    ||
        assert!(!verify_foundation_slice(&["src/nonexistent_foundation_probe.rs"]));                                 // | || [A.4] T2_FMISS  ||
        assert!(!verify_foundation_slice(&[""]));                                                                    // | || [A.4] T2_FEMP   ||
    }                                                                                                                // | || [A.4] T2_END    ||
    #[test]                                                                                                          // | || [A.4] T3_ATTR   ||
    fn test_build_sec3_invariants_and_assertions() {                                                                 // | || [A.4] SEC3_INV  ||
        let mode_a_card = BuildFlightCard {                                                                          // | || [A.4] T3_MA     ||
            rev: BUILD_INTERFACE_REV,                                                                                // | || [A.4] T3_REV    ||
            baton_mask: SEALED_FOUNDATION_MASK,                                                                      // | || [A.4] T3_BTN    ||
            macro_cpi: 1,                                                                                            // | || [A.4] T3_MC     ||
            micro_si: BuildStatus::Proceed as i8,                                                                    // | || [A.4] T3_MS     ||
            exit_code: BUILD_EXIT_OK,                                                                                // | || [A.4] T3_EX     ||
            reserved: 0,                                                                                             // | || [A.4] T3_PAD    ||
        };                                                                                                           // | || [A.4] T3_ENDC   ||
        assert_eq!(project_build_rail_label(&mode_a_card), "CLEAR:PROCEED");                                         // | || [A.4] T3_RAIL   ||
        assert_eq!(project_build_tryte5(&mode_a_card), BUILD_TRYTE5_PROCEED);                                        // | || [A.4] T3_T5     ||
        assert_eq!(project_build_diag_tag(&mode_a_card), BUILD_DIAG_MODA_PROCEED);                                   // | || [A.4] T3_TAG    ||
        assert!(can_commit_build(&mode_a_card));                                                                     // | || [A.4] T3_CMT    ||
        assert_eq!(build_triad_gate("src/scripture/missing_cipher.rs"), BuildStatus::Await);                         // | || [A.4] T3_ABS    ||
        assert_eq!(map_exit_u8(BuildStatus::Rollback), BUILD_EXIT_ROLLBACK);                                         // | || [A.4] T3_EX1    ||
        assert_eq!(map_exit_u8(BuildStatus::Halt), BUILD_EXIT_HALT);                                                 // | || [A.4] T3_EX2    ||
    }                                                                                                                // | || [A.4] T3_END    ||
    #[test]                                                                                                          // | || [A.4] T4_ATTR   ||
    fn test_build_sec4_emergence_readiness() {                                                                       // | || [A.4] SEC4_EMER ||
        let card = build_flight_card(MODE_B_STANDBY_TOKEN);                                                          // | || [A.4] T4_CARD   ||
        let ps_ok = build_proof_sheet(LOCAL_CIPHER_REL_PATH);                                                        // | || [A.4] T4_PSOK   ||
        let ps_bad = build_proof_sheet("");                                                                          // | || [A.4] T4_PSBAD  ||
        let ps_suf = build_proof_sheet("src/scripture/bad.txt");                                                     // | || [A.4] T4_PSSUF  ||
        assert!(build_self_audit().is_ok());                                                                         // | || [A.4] T4_SELF   ||
        assert!(is_build_ready());                                                                                   // | || [A.4] T4_READY  ||
        assert_eq!(build_status(), "READY");                                                                         // | || [A.4] T4_STATUS ||
        assert_eq!(card.baton_mask, SEALED_FOUNDATION_MASK);                                                         // | || [A.4] T4_BATON  ||
        assert_eq!(card.exit_code, BUILD_EXIT_OK);                                                                   // | || [A.4] T4_EXIT   ||
        assert_eq!(ps_ok.validity, 1);                                                                               // | || [A.4] T4_PSV    ||
        assert_eq!(ps_ok.criteria_mask, 0x000F);                                                                     // | || [A.4] T4_PSM    ||
        assert_eq!(ps_ok.escalation_code, 0);                                                                        // | || [A.4] T4_PSE    ||
        assert_ne!(ps_ok.earned_baton, 0);                                                                           // | || [A.4] T4_PSB    ||
        assert_eq!(ps_bad.validity, -1);                                                                             // | || [A.4] T4_PBV    ||
        assert_eq!(ps_bad.earned_baton, 0);                                                                          // | || [A.4] T4_PBB    ||
        assert_eq!(ps_bad.escalation_code, 5);                                                                       // | || [A.4] T4_PBE    ||
        assert_eq!(ps_suf.validity, -1);                                                                             // | || [A.4] T4_SV     ||
        assert_eq!(ps_suf.earned_baton, 0);                                                                          // | || [A.4] T4_SB     ||
        assert_eq!(ps_suf.escalation_code, 3);                                                                       // | || [A.4] T4_SE     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesizer (1x Eval & Baton Relay) | Z=0 PROOF SYNTHESIS ]-------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `BuildProofSheet` evaluating A.1..A.4 once (`1x`) and releasing `earned_baton`.     | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates duplicate `build_self_audit()` re-runs in Block 5 and withholds baton on any fault.      | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `C.1` (`build_flight_card`) & `C.4` (`can_commit_build`) (`proof_bound`).    | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: Section Verdicts, Executable `build_proof_sheet` & Baton Interlock ] - - - - - - - - - -   | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates Block 4 criteria once (`1x`) and synthesizes a 16-byte [`BuildProofSheet`].
 *
 * Combines compile-time [`BUILD_STATIC_PROOF_OK`] (Sec 1), [`build_self_audit`] (Sec 2),
 * [`probe_cipher_status`] (Sec 3), and emergent readiness (Sec 4) in a single pass. Releases a
 * non-zero `earned_baton` strictly when `validity > 0` and `t4_verdict >= 0`; withholds `0` on
 * any `-1:ROLLBACK` (`E-SEAL-0003`/`E-SEAL-0004`) or `NULL:HALT` (`E-CLI-0005`/`E-CLI-0006`).
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn build_proof_sheet(rel_path: &str) -> BuildProofSheet {                                                        // | || [A.5] FN_PS     ||
    let sec1: i8 = if BUILD_STATIC_PROOF_OK { 1 } else { -2 };                                                       // | || [A.5] PS_S1     ||
    let sec2: i8 = if build_self_audit().is_ok() { 1 } else { -2 };                                                  // | || [A.5] PS_S2     ||
    let sec3: i8 = if sec2 > 0 {                                                                                     // | || [A.5] PS_S3A    ||
        probe_cipher_status(rel_path) as i8                                                                          // | || [A.5] PS_S3B    ||
    } else {                                                                                                         // | || [A.5] PS_S3C    ||
        BuildStatus::Halt as i8                                                                                      // | || [A.5] PS_S3D    ||
    };                                                                                                               // | || [A.5] PS_S3E    ||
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
        6                                                                                                            // | || [A.5] PS_E3     ||
    } else if sec3 <= (BuildStatus::Halt as i8) {                                                                    // | || [A.5] PS_E4     ||
        5                                                                                                            // | || [A.5] PS_E5     ||
    } else if Path::new(rel_path).is_dir() || probe_foundation_rungs() != BuildStatus::Proceed {                     // | || [A.5] PS_E6     ||
        4                                                                                                            // | || [A.5] PS_E7     ||
    } else {                                                                                                         // | || [A.5] PS_E8     ||
        3                                                                                                            // | || [A.5] PS_E9     ||
    };                                                                                                               // | || [A.5] PS_EE     ||
    let earned_baton: u32 = if validity > 0 && t4 >= 0 {                                                             // | || [A.5] PS_B0     ||
        (SEALED_FOUNDATION_MASK << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                               // ==| || [A.5] PS_B1     ||
    } else {                                                                                                         // | || [A.5] PS_B2     ||
        0                                                                                                            // | || [A.5] PS_B3     ||
    };                                                                                                               // | || [A.5] PS_BE     ||
    BuildProofSheet {                                                                                                // | || [A.5] PS_LIT    ||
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
// ||   : For Everyday Builders: Tests Mode A/B path rules and exit codes before Cargo builds the validator crate.      : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs 5 const build calipers, non-destructive self-audit, Signal Triad, DAR_MAP, : || [A.6] INTERMED  ||
// ||   :   and a 4-section #[cfg(test)] suite inside Block 4 with zero test leakage into Blocks 2, 3, or 5.            : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-heap Rung-0 DAR airlock locking 5 static asserts, 4 unit tests,    : || [A.6] ENGINE    ||
// ||   :   4-Signal Quad, and Valid/Sound Proof Sheet ahead of Block 5 `fn main() -> ExitCode`.                        : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=rust_audit.bin | archetype=rust_bin_qa | domain=build | subsystems=3                    : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=6 | self_audit=true             : || [A.6] CONTRACT+ ||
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
// || +---[ C.0: CLOSING INDEX (class=rust_closing.bin | role=cli_entrypoint | AUDIT --> CLOSING) | Z=0 PORT ]----------+ || [C.0] INDEX     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & `main()` : `build_flight_card`, `is_build_ready` & `fn main() -> ExitCode`.  | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] Exits & DAR Map : Live Double-Rail / Tryte5 / DiagTag projectors + 4 T4 positions.  | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Binary Seal     : `BUILD_MODULE_ID`, `BUILD_SEALED` baton & Block 4 A.5 proof ref.  | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate     : `can_commit_build`, `commit_build_directives` & @closing_contract.| || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rd  : Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.       | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich Flight Card, Readiness & `fn main() -> ExitCode` | Z=0 EXEC ]-------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `build_triad_gate` first, populates 12B `BuildFlightCard`, and drives `main()`.        | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Sandwich Effect guarantees Cargo never receives broken `rustc-cfg` lines if preflight fails.        | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `main()` builds the Flight Card, delegates emission to `C.4` commit gate, and returns `ExitCode`.   | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Flight Card, Readiness Handshake & Cargo Directive Entrypoint ([MIN/REQ]) ]------------------  | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Preflight Card & Thin `fn main()` ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Populates a 12-byte stack [`BuildFlightCard`] from Block 4 `A.5` [`build_proof_sheet`] (`1x`).
 *
 * Evaluates Block 4 criteria once (`1x`) without re-running `build_self_audit()`. Sets
 * `baton_mask = SEALED_FOUNDATION_MASK` (`0x007F`) strictly when `ps.earned_baton != 0`
 * (`I-SEAL-0001` or `I-SEAL-0002`), and zeroes `baton_mask` on `-1:ROLLBACK` (`E-SEAL-0003` /
 * `E-SEAL-0004`) or `NULL:HALT` (`E-CLI-0005`/`E-CLI-0006`).
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn build_flight_card(rel_path: &str) -> BuildFlightCard {                                                        // | || [C.1] FN_FC     ||
    let ps = build_proof_sheet(rel_path);                                                                            // | || [C.1] FC_PS     ||
    let exit_code = match ps.t4_verdict {                                                                            // | || [C.1] FC_EX0    ||
        1 | 0 => BUILD_EXIT_OK,                                                                                      // | || [C.1] FC_EX1    ||
        -1 => BUILD_EXIT_ROLLBACK,                                                                                   // | || [C.1] FC_EX2    ||
        _ => BUILD_EXIT_HALT,                                                                                        // | || [C.1] FC_EX3    ||
    };                                                                                                               // | || [C.1] FC_EXE    ||
    BuildFlightCard {                                                                                                // | || [C.1] FC_LIT    ||
        rev: BUILD_INTERFACE_REV,                                                                                    // | || [C.1] FC_REV    ||
        baton_mask: if ps.earned_baton != 0 { SEALED_FOUNDATION_MASK } else { 0x0000 },                            // ==| || [C.1] FC_BATON  ||
        macro_cpi: ps.sec2_validate,                                                                                 // | || [C.1] FC_MC     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_MS     ||
        exit_code,                                                                                                   // | || [C.1] FC_EXIT   ||
        reserved: 0,                                                                                                 // | || [C.1] FC_PAD    ||
    }                                                                                                                // | || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `build.rs` earns a non-zero baton via [`build_proof_sheet`] (`1x`).
 *
 * # Diagnostic & DAR Code
 * Returns `false` if `[E-CLI-0006 | Tryte5 243/0xF3 Halt]` triggers inside preflight.
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_build_ready() -> bool {                                                                                    // | || [C.1] FN_RDY    ||
    build_proof_sheet(MODE_B_STANDBY_TOKEN).earned_baton != 0                                                        // | || [C.1] RDY_B     ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for lightweight Rung-0 startup health diagnostics.
 *
 * # Diagnostic & DAR Code
 * Reports `"UNAVAILABLE"` whenever [`is_build_ready`] catches `[E-CLI-0006 | Tryte5 243/0xF3]`.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn build_status() -> &'static str {                                                                              // | || [C.1] FN_STS    ||
    if is_build_ready() { "READY" } else { "UNAVAILABLE" }                                                           // | || [C.1] STS_B     ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
/**
 * Cargo build-script entrypoint executing `PLAY -> PROJECT -> RECORD -> COMMIT`.
 *
 * Synthesizes [`build_flight_card`] over `LOCAL_CIPHER_REL_PATH`, delegates directive emission
 * strictly to `C.4` [`commit_build_directives`], and translates any refusal through `C.2`
 * [`project_build_rail_label`], [`project_build_tryte5`], and [`project_build_diag_tag`] onto
 * stderr before returning the deterministic POSIX [`ExitCode`].
 *
 * # Diagnostic & DAR Codes
 * - `exit 0`: `I-SEAL-0001` (Mode A `+1:PROCEED`) or `I-SEAL-0002` (Mode B `0:AWAIT`)
 * - `exit 1`: `E-SEAL-0003` / `E-SEAL-0004` (`-1:ROLLBACK`)
 * - `exit 2`: `E-CLI-0005` / `E-CLI-0006` (`NULL:HALT`)
 */                                                                                                                  // | || [C.1] DOC_MAIN  ||
fn main() -> ExitCode {                                                                                              // | || [C.1] FN_MAIN   ||
    let card = build_flight_card(LOCAL_CIPHER_REL_PATH);                                                             // | || [C.1] MAIN_CARD ||
    match commit_build_directives(&card) {                                                                           // | || [C.1] MAIN_CMT  ||
        Ok(_) => ExitCode::from(card.exit_code),                                                                   // ==| || [C.1] MAIN_OK   ||
        Err(reason) => {                                                                                             // | || [C.1] MAIN_ERR  ||
            eprintln!(                                                                                               // | || [C.1] MAIN_EP1  ||
                "[{} {} tryte5={}] {reason}",                                                                        // | || [C.1] MAIN_EP2  ||
                project_build_rail_label(&card),                                                                     // | || [C.1] MAIN_EP3  ||
                project_build_diag_tag(&card),                                                                       // | || [C.1] MAIN_EP4  ||
                project_build_tryte5(&card),                                                                         // | || [C.1] MAIN_EP5  ||
            );                                                                                                       // | || [C.1] MAIN_EP6  ||
            if card.exit_code == BUILD_EXIT_OK {                                                                     // | || [C.1] MAIN_FLB  ||
                to_exit_code(BuildStatus::Halt)                                                                      // | || [C.1] MAIN_HLT  ||
            } else {                                                                                                 // | || [C.1] MAIN_ELS  ||
                ExitCode::from(card.exit_code)                                                                       // | || [C.1] MAIN_EX   ||
            }                                                                                                        // | || [C.1] MAIN_FE   ||
        }                                                                                                            // | || [C.1] MAIN_EE   ||
    }                                                                                                                // | || [C.1] MAIN_ME   ||
}                                                                                                                    // | || [C.1] FN_MAINE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Live Double-Rail DAR Projectors | Z=0 PROJECT ]--------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects Block 4 Flight Cards onto 4 safe-stop exits, Double-Rail labels, Tryte5 & DAR tags.        | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe stopping guarantees Cargo builds never misclassify cipher presence or emit uncoded faults.     | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Const projectors walk `Closing <-- Audit <-- Probe` onto `CLEAR/THROW/TRIP`, `243..255` & tags.     | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Live DAR Projectors ([MIN/REQ]) ]------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits, Reverse-Walk Rails & Projection Functions ] - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Mode A: `I-SEAL-0001` / Tryte5 `246` -> emits cfg & exits `0`, baton `0x007F` )     | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Mode B: `I-SEAL-0002` / Tryte5 `245` -> skips cfg & exits `0` cleanly )             | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Bad suffix `E-SEAL-0003` / dir `E-SEAL-0004` -> `exit 1` with DAR trace )           | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Traversal `E-CLI-0005` / preflight `E-CLI-0006` -> locks build closed, `exit 2` )   | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects a [`BuildFlightCard`] onto its Double-Rail `Macro CPI- : Micro -SI` posture string.
 *
 * # Diagnostic & DAR Mapping
 * - `macro_cpi <= 0` or `micro_si <= -2` -> `"TRIP:HALT"` (`E-CLI-0005` / `E-CLI-0006`)
 * - `micro_si == -1` -> `"THROW:ROLLBACK"` (`E-SEAL-0003` / `E-SEAL-0004`)
 * - `micro_si == 0` -> `"CLEAR:AWAIT"` (`I-SEAL-0002`, Mode B standby)
 * - `micro_si > 0` -> `"CLEAR:PROCEED"` (`I-SEAL-0001`, Mode A local cipher active)
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_build_rail_label(card: &BuildFlightCard) -> &'static str {                                      // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= (BuildStatus::Halt as i8) {                                           // | || [C.2] PRL_H     ||
        "TRIP:HALT"                                                                                                  // | || [C.2] PRL_HR    ||
    } else if card.micro_si == (BuildStatus::Rollback as i8) {                                                       // | || [C.2] PRL_R     ||
        "THROW:ROLLBACK"                                                                                             // | || [C.2] PRL_RR    ||
    } else if card.micro_si == (BuildStatus::Await as i8) {                                                          // | || [C.2] PRL_A     ||
        "CLEAR:AWAIT"                                                                                                // | || [C.2] PRL_AR    ||
    } else {                                                                                                         // | || [C.2] PRL_P     ||
        "CLEAR:PROCEED"                                                                                            // ==| || [C.2] PRL_PR    ||
    }                                                                                                                // | || [C.2] PRL_END   ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Projects a [`BuildFlightCard`] onto its Track 0 aligned Tryte5 sentinel octet (`243..=255`).
 *
 * # Diagnostic & DAR Codes
 * - Preflight tripwire (`macro_cpi <= 0`) -> `243` (`0xF3` `BUILD_TRYTE5_HALT`, `E-CLI-0006`)
 * - Path traversal (`micro_si <= -2`) -> `255` (`0xFF` `BUILD_TRYTE5_NULL`, `E-CLI-0005`)
 * - Suffix/dir rollback (`micro_si == -1`) -> `251` (`0xFB` `TRAP_PARITY`, `E-SEAL-0003`)
 * - Mode B standby (`micro_si == 0`) -> `245` (`0xF5` `BUILD_TRYTE5_AWAIT`, `I-SEAL-0002`)
 * - Mode A active (`micro_si > 0`) -> `246` (`0xF6` `BUILD_TRYTE5_PROCEED`, `I-SEAL-0001`)
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_build_tryte5(card: &BuildFlightCard) -> u8 {                                                    // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= 0 {                                                                                         // | || [C.2] PT5_MC    ||
        BUILD_TRYTE5_HALT                                                                                            // | || [C.2] PT5_MCR   ||
    } else if card.micro_si <= (BuildStatus::Halt as i8) {                                                           // | || [C.2] PT5_HL    ||
        BUILD_TRYTE5_NULL                                                                                            // | || [C.2] PT5_HLR   ||
    } else if card.micro_si == (BuildStatus::Rollback as i8) {                                                       // | || [C.2] PT5_RB    ||
        BUILD_TRYTE5_TRAP_PARITY                                                                                     // | || [C.2] PT5_RBR   ||
    } else if card.micro_si == (BuildStatus::Await as i8) {                                                          // | || [C.2] PT5_AW    ||
        BUILD_TRYTE5_AWAIT                                                                                           // | || [C.2] PT5_AWR   ||
    } else {                                                                                                         // | || [C.2] PT5_PR    ||
        BUILD_TRYTE5_PROCEED                                                                                       // ==| || [C.2] PT5_PRR   ||
    }                                                                                                                // | || [C.2] PT5_END   ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
/**
 * Projects a [`BuildFlightCard`] onto its canonical structured diagnostic tag (`I/E-<DOM>-<NNNN>`).
 *
 * # Diagnostic & DAR Codes
 * - Preflight tripwire (`macro_cpi <= 0`) -> `"E-CLI-0006"` (`BUILD_DIAG_PREFLIGHT_HALT`)
 * - Traversal lockout (`micro_si <= -2`) -> `"E-CLI-0005"` (`BUILD_DIAG_PATH_TRAVERSAL`)
 * - Probe suffix/path rollback (`micro_si == -1`) -> `"E-SEAL-0003"` (`BUILD_DIAG_BAD_SUFFIX`)
 * - Mode B public standby (`micro_si == 0`) -> `"I-SEAL-0002"` (`BUILD_DIAG_MODB_AWAIT`)
 * - Mode A local cipher active (`micro_si > 0`) -> `"I-SEAL-0001"` (`BUILD_DIAG_MODA_PROCEED`)
 */                                                                                                                  // | || [C.2] DOC_PDT   ||
#[must_use]                                                                                                          // | || [C.2] MU_PDT    ||
pub const fn project_build_diag_tag(card: &BuildFlightCard) -> &'static str {                                        // | || [C.2] FN_PDT    ||
    if card.macro_cpi <= 0 {                                                                                         // | || [C.2] PDT_MC    ||
        BUILD_DIAG_PREFLIGHT_HALT                                                                                    // | || [C.2] PDT_MCR   ||
    } else if card.micro_si <= (BuildStatus::Halt as i8) {                                                           // | || [C.2] PDT_HL    ||
        BUILD_DIAG_PATH_TRAVERSAL                                                                                    // | || [C.2] PDT_HLR   ||
    } else if card.micro_si == (BuildStatus::Rollback as i8) {                                                       // | || [C.2] PDT_RB    ||
        BUILD_DIAG_BAD_SUFFIX                                                                                        // | || [C.2] PDT_RBR   ||
    } else if card.micro_si == (BuildStatus::Await as i8) {                                                          // | || [C.2] PDT_AW    ||
        BUILD_DIAG_MODB_AWAIT                                                                                        // | || [C.2] PDT_AWR   ||
    } else {                                                                                                         // | || [C.2] PDT_PR    ||
        BUILD_DIAG_MODA_PROCEED                                                                                    // ==| || [C.2] PDT_PRR   ||
    }                                                                                                                // | || [C.2] PDT_END   ||
}                                                                                                                    // | || [C.2] FN_PDTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Binary Identity Seal & Earned Baton | Z=0 RECORD ]----------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `BUILD_MODULE_ID` matching Block 1 `@id` and `BUILD_SEALED` earned Rung-0 compile baton.  | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Ties `build.rs` cleanly to `src/registry.toml` Rung 0 (`0x0001`) with zero duplicate magic strings. | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of `C.4` `[COMMIT]`.       | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Binary Identity Constant & Earned Baton ([MIN/REQ]) ]---------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Build Probe ID & Sealed Baton ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
/**
 * Canonical dot-separated build-script identity constant matching Block 1 `@id`.
 *
 * Verified non-empty inside `C.4` [`can_commit_build`] before any Cargo directives may emit.
 */                                                                                                                  // | || [C.3] DOC_ID    ||
pub const BUILD_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.build";                                       // | || [C.3] SEAL_ID   ||
/**
 * Earned compile-time baton certifying Block 1..5 Rung-0 build closure (`1`).
 *
 * Enforced in `C.4` [`can_commit_build`] alongside `card.baton_mask == SEALED_FOUNDATION_MASK`.
 */                                                                                                                  // | || [C.3] DOC_SLD   ||
pub const BUILD_SEALED: u32 = 1;                                                                                   // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Gate & @closing_contract | Z=0 COMMIT ]-----------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces the Commit Law in live code (`can_commit_build` & `commit_build_directives`) + contract.   | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Commit is an active gate, not prose: Cargo lines emit ONLY on verified `+1:PROCEED` or `0:AWAIT`.   | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_build` checks POD pins in `const fn`; `commit_build_directives` emits stdout atomically.| || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Enforcement & Cargo Directive Emitter ([STD]) ]----------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On / Rest Commit Predicate & Atomic Cargo Emitter ] - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` is eligible to commit directives.
 *
 * Returns `true` strictly when `BUILD_SEALED == 1`, `BUILD_MODULE_ID` is non-empty, `card.rev`
 * matches `BUILD_INTERFACE_REV`, `card.baton_mask == SEALED_FOUNDATION_MASK`, `card.reserved == 0`,
 * `card.macro_cpi > 0`, and `card.micro_si >= 0` (`+1:PROCEED` or `0:AWAIT`).
 *
 * # Diagnostic & DAR Codes
 * - Returns `true` strictly for `I-SEAL-0001` (`+1:PROCEED`) and `I-SEAL-0002` (`0:AWAIT`).
 * - Returns `false` for `E-SEAL-0003`/`E-SEAL-0004` (`-1:ROLLBACK`) & `E-CLI-0005`/`E-CLI-0006`.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_build(card: &BuildFlightCard) -> bool {                                                      // | || [C.4] FN_CAN    ||
    BUILD_SEALED == 1                                                                                                // | || [C.4] CAN_SLD   ||
        && BUILD_STATIC_PROOF_OK                                                                                     // | || [C.4] CAN_SP    ||
        && !BUILD_MODULE_ID.is_empty()                                                                               // | || [C.4] CAN_ID    ||
        && card.rev == BUILD_INTERFACE_REV                                                                           // | || [C.4] CAN_REV   ||
        && card.baton_mask == SEALED_FOUNDATION_MASK                                                                 // | || [C.4] CAN_BTN   ||
        && card.reserved == 0                                                                                        // | || [C.4] CAN_PAD   ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_MC    ||
        && card.micro_si >= (BuildStatus::Await as i8)                                                             // ==| || [C.4] CAN_MS    ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_build`] (earned `A.5` proof baton) and emits Cargo directives.
 *
 * Emits `cargo::rerun-if-changed` across `FOUNDATION_WATCH_PATHS`, `src/scripture`, and
 * `src/scripture/cipher.rs`, plus `FOUNDATION_MASK_ENV_DIRECTIVE` (`0x007F`) and
 * `CHECK_CFG_DIRECTIVE` on both `+1:PROCEED` and `0:AWAIT`, and emits `ENABLE_CFG_DIRECTIVE`
 * strictly when `card.micro_si == +1` (Mode A). Refuses `-1:ROLLBACK` and `NULL:HALT` cleanly.
 *
 * # Errors
 * Returns `Err(reason)` tagged with the projected diagnostic code (`E-SEAL-0003`, `E-CLI-0005`,
 * or `E-CLI-0006`) if [`can_commit_build`] rejects the flight card.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub fn commit_build_directives(card: &BuildFlightCard) -> Result<BuildStatus, &'static str> {                        // | || [C.4] FN_CMT    ||
    if !can_commit_build(card) {                                                                                     // | || [C.4] CMT_CHK   ||
        return Err(project_build_diag_tag(card));                                                                    // | || [C.4] CMT_ERR   ||
    }                                                                                                                // | || [C.4] CMT_CE    ||
    let mut i = 0usize;                                                                                              // | || [C.4] EMIT_I    ||
    while i < FOUNDATION_WATCH_PATHS.len() {                                                                         // | || [C.4] EMIT_FLP  ||
        let watch = FOUNDATION_WATCH_PATHS[i];                                                                       // | || [C.4] EMIT_FW   ||
        println!("cargo::rerun-if-changed={watch}");                                                                 // | || [C.4] EMIT_FPR  ||
        i += 1;                                                                                                      // | || [C.4] EMIT_FINC ||
    }                                                                                                                // | || [C.4] EMIT_FLPE ||
    println!("cargo::rerun-if-changed={SCRIPTURE_WATCH_DIR}");                                                       // | || [C.4] EMIT_DIR  ||
    println!("cargo::rerun-if-changed={LOCAL_CIPHER_REL_PATH}");                                                     // | || [C.4] EMIT_REL  ||
    println!("{FOUNDATION_MASK_ENV_DIRECTIVE}");                                                                     // | || [C.4] EMIT_FENV ||
    println!("{CHECK_CFG_DIRECTIVE}");                                                                               // | || [C.4] EMIT_CHK  ||
    if card.micro_si == (BuildStatus::Proceed as i8) {                                                               // | || [C.4] EMIT_IF   ||
        println!("{ENABLE_CFG_DIRECTIVE}");                                                                          // | || [C.4] EMIT_ENA  ||
        Ok(BuildStatus::Proceed)                                                                                   // ==| || [C.4] CMT_PRO   ||
    } else {                                                                                                         // | || [C.4] EMIT_ELS  ||
        Ok(BuildStatus::Await)                                                                                     // ==| || [C.4] CMT_AW    ||
    }                                                                                                                // | || [C.4] EMIT_END  ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL with POSIX exit 1 or 2.     | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.bin | archetype=rust_bin_entry | role=cli_entrypoint                       | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=bin_main | flight_card=true | readiness_probe=true | module_id=true                | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ zero_heap=true | no_leak=true | audience=tri | schema_tier=standard                          | || [C.4] CONTR_5   ||
// || | @closing_contract+ subsections=4 | groups=4                                                                     | || [C.4] CONTR_6   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Confirms build safety first, detects local sealing cleanly, and exits predictably.     : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Houses `fn main() -> ExitCode` in `C.1`, live DAR projectors in `C.2`, sealed    : || [C.5] INTERMED  ||
// ||   :   identity in `C.3`, and atomic Cargo directive commit gate in `C.4` feeding Rung 0 of `src/registry.toml`.   : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep, zero-unsafe, zero-heap Cargo build port enforcing Sandwich    : || [C.5] ENGINE    ||
// ||   :   preflight, Tryte5-aligned DAR codes, 12B `BuildFlightCard` & ALGO-02 V2 3rd key with zero test leakage.     : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Mode A local cipher file verified (`I-SEAL-0001`); cfg emitted, `exit 0`.  : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Mode B public standby verified (`I-SEAL-0002`); cfg omitted, `exit 0`.     : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Invalid suffix (`E-SEAL-0003`) or dir (`E-SEAL-0004`) exits `1` into DAR.  : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Traversal (`E-CLI-0005`) or preflight (`E-CLI-0006`) locks closed `exit 2`.: || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Proverbs 25:16 (open:WEB) [C70.123[000+-]]                                               : || [C.5] 3RD_KEY   ||
// ||   :   "Have you found honey? Eat as much as is sufficient for you, lest you eat too much, and vomit it."          : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
