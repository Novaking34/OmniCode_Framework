// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Wing 7B CMake Auditor Types Leaf        | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/auditors/languages/traditional/cmake/types.rs                            | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.auditors.languages.traditional.cmake.types                   | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck.auditors.languages.traditional.cmake                                  | || [M.2] GROUP     ||
// || | @layer         Track 7 Wing 7B (`0x0010`) - CMake Auditor Types, 2-Class Rules & DAR Constants (`0x01`)         | || [M.2] LAYER     ||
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
// || | @system        OmniCode Clean-Room Track 7 Validator (`omnicheck` Wing 7B CMake Capsule)                        | || [M.4] SYSTEM    ||
// || | @role          Define CMake Auditor Identity, Class A/B Archetypes, Registry Entry PODs & `DIAG_LANG_CMAKE_*`   | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Wing-7B CMake Types Leaf)                         | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(1) stack POD contracts & `16B` Proof Sheet across 8-Floor CMake House & `registry.toml`        | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0x01 (types) | IDEAL=8-Floor CMake House | MAX=All Polyglot CMake Suites    | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: cmake/mod.rs | below: Rungs 1..6 (`0x007F`) | out: cmake/scan.rs, cmake/verify.rs        | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Strict downward DAG over Rungs 1..6 (`0x007F`); zero sibling language imports.                | || [M.6] INVAR 2   ||
// || |                3. Pins `CMAKE_AUDITOR_ID`, `CmakeFileClass`, `CmakeRegistryModule`, and `DIAG_LANG_CMAKE_*`.    | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Jeremiah 10:24                                                                                 : || [Z:-1] KJV (0)  ||
// ||   :   "O LORD, correct me, but with judgment; not in thine anger, lest thou bring me to nothing."                 : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Ezekiel 40:19                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "Then he measured the breadth from the forefront of the lower gate to the forefront of the inner court      : || [Z:-1] WEB_TXT  ||
// ||   :    outside, one hundred cubits, [both] on the east and on the north."                                         : || [Z:-1] WEB_TXT+ ||
// ||   :   Coordinates: [C79.28[-0--0]] (Jeremiah 10:24) | [C88.112[00-00]] (Ezekiel 40:19) dual-witness coordinates   : || [Z:-1] ANCHOR   ||
// ||   : @principle     Clear CMake floor types measure lower-gate modules cleanly before inner orchestrators build    : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:4d13b4c4ff4d8a287725158d:a86fd16ab3fbb2cd22f0d5bac1828e49dca546c48469d960      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Names the two kinds of CMake build files (top-level orchestrators vs reusable        : || [M.8] HUMAN     ||
// ||   :     modules) and the floor-rank ledger that keeps builds climbing bottom-up without tangles.                  : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Centralizes `CMAKE_AUDITOR_ID`, `CmakeClass`, `CmakeScanOutcome`, and          : || [M.8] INTERMED  ||
// ||   :     `CmakeRegistryEntry` shared cleanly between `cmake::scan` and `cmake::verify`.                            : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Wing-7B CMake types leaf (`0x01`) binding `DIAG_LANG_CMAKE_*`         : || [M.8] ENGINE    ||
// ||   :     (`0501..0504`), 12B FlightCard & 16B ProofSheet PODs strictly downward over Rungs `1..6` (`0x007F`).      : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, CMake floor taxonomy, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.       : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | CMake Types & Registry Ontology   | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Doc | O.2 Firewall | O.3 Pins | O.4 PODs | O.5 Model | O.6 Gate                 || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & CMake Types Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]---------------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Wing-7B CMake types leaf (`0x01`) pinning registry records, outcomes & PODs.      | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc      : Closed inner module rustdoc mapping CMake & registry DAG ontology.   | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Downward Firewall   : Admits Rung 1 `error` and Rung 6 `FRAMEWORK_SEALED`.                 | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Immutable Leaf Pins : Rev 5, leaf baton `0x01`, `CMAKE_AUDITOR_ID`, `CMAKE_TYPES_MOD*`.    | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     CMake & POD Types   : `CmakeLeafStatus`, `RegFloor`, `RegModule`, outcomes, 12B/16B PODs.  | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Multi-Line Rustdoc Header | Z=0 THRESHOLD ]-----------------------------------------------------+ || [O.1] CRATE_DOC ||
// || | DOC: WHAT - Documents Wing-7B CMake types leaf (`0x01`), 8-Floor registry records & DAR code bindings.          | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps CMake paren, T4, and `registry.toml` floor/module records cleanly typed before scanning.      | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed Option A inner module rustdoc before `// | ||` rail (`<= 96` cols, zero rail pollution).     | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Module Documentation ([MIN/REQ]) ]----------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: `cmake::types` Crate Module Docstring ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Wing-7B CMake types leaf (`0x01`) defining parenthesis/module scan carriers, 8-Floor
 * `cmake/registry.toml` records, string unquoting helpers, and zero-padding Flight/Proof PODs.
 *
 * # Architectural Role
 * Sits strictly beneath `cmake::scan` (`0x02`), `cmake::verify` (`0x04`), and `cmake/mod.rs`
 * (`0x0010`), grounding polyglot CMake House auditing on Rung 1 coded DAR tickets.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0501 | Tryte5 244/0xF4 Rollback]`: `DIAG_LANG_CMAKE_FLOOR_OR_GUARD`
 * - `[E-LANG-0502 | Tryte5 244/0xF4 Rollback]`: `DIAG_LANG_CMAKE_REGISTRY_PARITY`
 * - `[E-LANG-0503 | Tryte5 244/0xF4 Rollback]`: `DIAG_LANG_CMAKE_FORBIDDEN_CALL`
 * - `[E-LANG-0504 | Tryte5 243/0xF3 Halt]`: `DIAG_LANG_CMAKE_SELF_AUDIT_HALT`
 */                                                                                                                  // | || [O.1] MOD_DOC   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Downward Firewall Imports (Rungs 1..6 Only) | Z=0 FIREWALL ]-------------------------------------------+ || [O.2] IMPORTS   ||
// || | DOC: WHAT - Imports `FRAMEWORK_SEALED` and `DIAG_LANG_CMAKE_*` diagnostic codes from Rung 1 `error`.            | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Prevents upward or sibling cycles into `scan`, `verify`, `toml`, or Rung 8 `track`.                 | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Named imports strictly from `crate::auditors::framework` and `crate::error`.                        | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Approved Downward Crate Imports ([MIN/REQ]) ]------------------------------------------------------ | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Rung 1..6 Types & `DIAG_LANG_CMAKE_*` Imports ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
use crate::auditors::framework::FRAMEWORK_SEALED;                                                                    // | || [O.2] USE_FW    ||
pub use crate::error::{                                                                                              // | || [O.2] USE_DIAG0 ||
    DIAG_LANG_CMAKE_FLOOR_OR_GUARD, DIAG_LANG_CMAKE_FORBIDDEN_CALL, DIAG_LANG_CMAKE_REGISTRY_PARITY,                 // | || [O.2] USE_DIAG1 ||
    DIAG_LANG_CMAKE_SELF_AUDIT_HALT, OmniDiagCode, Tryte5Trunk,                                                      // | || [O.2] USE_DIAG2 ||
};                                                                                                                 // ==| || [O.2] USE_DIAGE ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Leaf Revision, Baton Bit & Identity Pins | Z=0 PINS ]----------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, leaf baton `0x01`, `CMAKE_AUDITOR_ID`, and `CMAKE_TYPES_MODULE_ID`.                    | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Preserves exact canonical `CMAKE_AUDITOR_ID` registered in `ACTIVE_AUDITORS` (`18`).                | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Compile-time constants pinned statically in Block 4 `A.1` calipers.                                 | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Immutable Revision, Leaf Baton & Module Identifiers ([MIN/REQ]) ]---------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Rev 5, Baton `0x01` & Module Identity Constants ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * Interface revision pin locked to Rev 5 for Wing-7B `cmake::types`.
 *
 * # Value & Invariants
 * Fixed at `5`; mismatched revisions trigger `CmakeLeafStatus::Halt` in Block 3.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0504 | Tryte5 243/0xF3 Halt]`: Revision drift halts leaf commit gate.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const CMAKE_TYPES_INTERFACE_REV: u32 = 5;                                                                      // ==| || [PIN] REV=5     ||
/**
 * Intra-capsule baton bit earned by `cmake::types` (`0x01`) within `0x07` CMake closure.
 *
 * # Value & Invariants
 * Bit `0x01` OR-combined with `cmake::scan` (`0x02`) and `cmake::verify` (`0x04`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0504 | Tryte5 243/0xF3 Halt]`: Withheld whenever Proof Sheet validity drops.
 */                                                                                                                  // | || [O.3] DOC_BIT   ||
pub const CMAKE_TYPES_BATON_BIT: u32 = 0x01;                                                                       // ==| || [PIN] BIT=0x01  ||
/**
 * Canonical module identifier for the Wing-7B CMake types leaf.
 *
 * # Value & Invariants
 * Matches Block 1 `@id`; verified non-empty in Block 4 static calipers.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0504 | Tryte5 243/0xF3 Halt]`: Empty identifier fails hub roster audit.
 */                                                                                                                  // | || [O.3] DOC_MID   ||
pub const CMAKE_TYPES_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.auditors.cmake.types";                // ==| || [PIN] MOD_ID    ||
/**
 * Canonical auditor identifier registered in `ACTIVE_AUDITORS` for CMake auditing.
 *
 * # Value & Invariants
 * Fixed backward-compatible identity string re-exported verbatim by `cmake/mod.rs`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0504 | Tryte5 243/0xF3 Halt]`: Identity mismatch breaks Track 7 registry parity.
 */                                                                                                                  // | || [O.3] DOC_AID   ||
pub const CMAKE_AUDITOR_ID: &str = "omnicode.track7.validator.omnicheck.auditors.cmake";                           // ==| || [PIN] AUD_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: CMake Leaf Status, Registry Records, Outcomes & 12B/16B PODs | Z=0 ONTOLOGY ]--------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `CmakeLeafStatus`, `RegFloor`, `RegModule`, `RegSection`, scan outcomes & 12B/16B PODs.     | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Gives `cmake::scan` pure read-only carriers decoupled from `cmake::verify` emission.                | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(C)]` PODs locked strictly to `12` and `16` bytes in Block 4 `A.1` calipers.                 | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: T4 Enum, Registry Records, Scan Carriers & PODs ([STD]) ]------------------------------------------ | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: Status Enum, Registry/Scan Records & 12B/16B PODs ] - - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/**
 * Quad-state T4 status enum for Wing-7B `cmake` leaf verification (`+1/0/-1/-2`).
 *
 * # Variants
 * - `Proceed (+1)`: All CMake leaf checks passed cleanly.
 * - `Await (0)`: Standby or partial state resting calmly.
 * - `Rollback (-1)`: Recoverable CMake syntax, guard, or DAG fault isolated.
 * - `Halt (-2)`: Revision, framework seal, or self-audit tripwire failed closed.
 *
 * # ABI & Memory Layout
 * `#[repr(i8)]` single-byte signed discriminant (`1`, `0`, `-1`, `-2`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0504 | Tryte5 243/0xF3 Halt]`: Maps directly to `Halt (-2)`.
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum CmakeLeafStatus {                                                                                           // | || [O.4] ST_DEF    ||
    /**
     * Positive `+1:PROCEED` leaf verdict: all checks passed cleanly.
     */                                                                                                              // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /**
     * Balanced `0:AWAIT` leaf verdict: standby posture resting cleanly.
     */                                                                                                              // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /**
     * Reject `-1:ROLLBACK` leaf verdict: recoverable CMake rule fault isolated.
     */                                                                                                              // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /**
     * Fail-closed `NULL:HALT` leaf verdict (`-2`): hard invariant tripwire tripped.
     */                                                                                                              // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/**
 * Parsed `[[floors]]` record extracted from `omnicode/cmake/registry.toml`.
 *
 * # Fields
 * - `name`: Logical floor identifier (e.g., `"f0"`..`"f7"`).
 * - `rank`: Optional monotonic integer rank (`0..=7`).
 * - `modules`: Relative `.cmake` module paths under `cmake/` registered on this floor.
 *
 * # Invariants
 * Populated strictly by `cmake::scan::parse_cmake_registry`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0502 | Tryte5 244/0xF4 Rollback]`: Missing rank or unknown module reference.
 */                                                                                                                  // | || [O.4] DOC_RF    ||
#[derive(Clone, Debug, Default, PartialEq, Eq)]                                                                      // | || [O.4] RF_DRV    ||
pub struct RegFloor {                                                                                                // | || [O.4] RF_DEF    ||
    /**
     * Logical CMake floor identifier declared by `name = "..."`.
     */                                                                                                              // | || [O.4] RF_F1     ||
    pub name: String,                                                                                                // | || [O.4] RF_NM     ||
    /**
     * Optional integer floor rank enforcing strict upward DAG monotonicity.
     */                                                                                                              // | || [O.4] RF_F2     ||
    pub rank: Option<i64>,                                                                                           // | || [O.4] RF_RK     ||
    /**
     * Ordered list of CMake module paths assigned to this floor.
     */                                                                                                              // | || [O.4] RF_F3     ||
    pub modules: Vec<String>,                                                                                        // | || [O.4] RF_MD     ||
}                                                                                                                    // | || [O.4] RF_END    ||
/**
 * Parsed `[[modules]]` record extracted from `omnicode/cmake/registry.toml`.
 *
 * # Fields
 * - `path`: Workspace-relative `.cmake` module path under `cmake/`.
 * - `floor`: Owning floor name cross-checked against [`RegFloor`].
 * - `rank`: Optional integer rank cross-checked against owning floor rank.
 * - `depends_on`: Strict lower-rank dependency paths (`rank(dep) < rank(mod)`).
 *
 * # Invariants
 * Populated strictly by `cmake::scan::parse_cmake_registry`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0502 | Tryte5 244/0xF4 Rollback]`: Rank inversion or unregistered dependency.
 */                                                                                                                  // | || [O.4] DOC_RM    ||
#[derive(Clone, Debug, Default, PartialEq, Eq)]                                                                      // | || [O.4] RM_DRV    ||
pub struct RegModule {                                                                                               // | || [O.4] RM_DEF    ||
    /**
     * Workspace-relative module file path declared by `path = "..."`.
     */                                                                                                              // | || [O.4] RM_F1     ||
    pub path: String,                                                                                                // | || [O.4] RM_PT     ||
    /**
     * Owning CMake floor name declared by `floor = "..."`.
     */                                                                                                              // | || [O.4] RM_F2     ||
    pub floor: String,                                                                                               // | || [O.4] RM_FL     ||
    /**
     * Optional integer rank cross-checked for exact agreement with its floor.
     */                                                                                                              // | || [O.4] RM_F3     ||
    pub rank: Option<i64>,                                                                                           // | || [O.4] RM_RK     ||
    /**
     * Ordered list of prerequisite CMake modules whose ranks must stay strictly lower.
     */                                                                                                              // | || [O.4] RM_F4     ||
    pub depends_on: Vec<String>,                                                                                     // | || [O.4] RM_DP     ||
}                                                                                                                    // | || [O.4] RM_END    ||
/**
 * Active section state while scanning `cmake/registry.toml` lines.
 *
 * # Variants
 * - `None`: Outside `[[floors]]` and `[[modules]]` tables.
 * - `Floor`: Inside a `[[floors]]` entry.
 * - `Module`: Inside a `[[modules]]` entry.
 *
 * # ABI & Memory Layout
 * `#[repr(u8)]` single-byte discriminant (`0..=2`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0502 | Tryte5 244/0xF4 Rollback]`: Drives registry floor/module parsing.
 */                                                                                                                  // | || [O.4] DOC_RS    ||
#[repr(u8)]                                                                                                          // | || [O.4] RS_REPR   ||
#[derive(Copy, Clone, Debug, PartialEq, Eq)]                                                                         // | || [O.4] RS_DRV    ||
pub enum RegSection {                                                                                                // | || [O.4] RS_DEF    ||
    /**
     * Outside any recognized registry array table.
     */                                                                                                              // | || [O.4] RS_D1     ||
    None = 0,                                                                                                        // | || [O.4] RS_0      ||
    /**
     * Inside an active `[[floors]]` table entry.
     */                                                                                                              // | || [O.4] RS_D2     ||
    Floor = 1,                                                                                                       // | || [O.4] RS_1      ||
    /**
     * Inside an active `[[modules]]` table entry.
     */                                                                                                              // | || [O.4] RS_D3     ||
    Module = 2,                                                                                                      // | || [O.4] RS_2      ||
}                                                                                                                    // | || [O.4] RS_END    ||
/**
 * Read-only parenthesis and quote-balance scan findings produced by `cmake::scan`.
 *
 * # Fields
 * - `unmatched_close_lines`: 1-based lines where a closing `)` appeared at depth `0`.
 * - `unclosed_string`: `true` when an unescaped `"` string literal remained open at EOF.
 * - `unclosed_open_line`: Optional 1-based line where an unclosed `(` opened.
 *
 * # Invariants
 * Comment-safe (`#` gutters ignored) and string-safe (`"..."` parens ignored).
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0501 | Tryte5 244/0xF4 Rollback]`: Emitted by `cmake::verify` on any defect.
 */                                                                                                                  // | || [O.4] DOC_PO    ||
#[derive(Clone, Debug, Default, PartialEq, Eq)]                                                                      // | || [O.4] PO_DRV    ||
pub struct CmakeParenScanOutcome {                                                                                   // | || [O.4] PO_DEF    ||
    /**
     * 1-based line numbers containing unmatched closing `)` parentheses.
     */                                                                                                              // | || [O.4] PO_F1     ||
    pub unmatched_close_lines: Vec<usize>,                                                                           // | || [O.4] PO_UC     ||
    /**
     * `true` when a double-quoted CMake string remained unclosed at EOF.
     */                                                                                                              // | || [O.4] PO_F2     ||
    pub unclosed_string: bool,                                                                                       // | || [O.4] PO_US     ||
    /**
     * 1-based line number of the opening `(` that remained unclosed at EOF, if any.
     */                                                                                                              // | || [O.4] PO_F3     ||
    pub unclosed_open_line: Option<usize>,                                                                           // | || [O.4] PO_UO     ||
}                                                                                                                    // | || [O.4] PO_END    ||
/**
 * Read-only Class B `*.cmake` module guard scan findings produced by `cmake::scan`.
 *
 * # Fields
 * - `has_include_guard`: `true` when active code calls `include_guard(...)`.
 * - `active_project_line`: First 1-based line declaring forbidden `project(...)` in a module.
 *
 * # Invariants
 * Pure read-only observation carrier with zero `CheckReport` side effects.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0501 | Tryte5 244/0xF4 Rollback]`: Missing `include_guard` or module `project`.
 */                                                                                                                  // | || [O.4] DOC_MO    ||
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]                                                                // | || [O.4] MO_DRV    ||
pub struct CmakeModuleScanOutcome {                                                                                  // | || [O.4] MO_DEF    ||
    /**
     * `true` when an active `include_guard(...)` call was observed.
     */                                                                                                              // | || [O.4] MO_F1     ||
    pub has_include_guard: bool,                                                                                     // | || [O.4] MO_IG     ||
    /**
     * Optional 1-based line number of a forbidden `project(...)` call inside `*.cmake`.
     */                                                                                                              // | || [O.4] MO_F2     ||
    pub active_project_line: Option<usize>,                                                                          // | || [O.4] MO_PRJ    ||
}                                                                                                                    // | || [O.4] MO_END    ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Flight Card POD for `cmake::types` leaf readiness.
 *
 * # Fields
 * - `baton_mask`: Earned leaf baton (`0x01` when ready, else `0x00`).
 * - `dar_code`: Escalation subcode (`0` clean, `504` halt).
 * - `macro_cpi` / `micro_si`: Double-Rail CPI-SI posture (`+1/0/-1/-2`).
 * - `leaf_index` / `reserved`: Leaf ordinal (`1`) and zero alignment tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `12` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0504 | Tryte5 243/0xF3 Halt]`: Emitted on halt card projection.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct CmakeTypesFlightCard {                                                                                    // | || [O.4] FC_DEF    ||
    /**
     * Earned intra-capsule baton bitmask (`0x01` when ready, else `0x00`).
     */                                                                                                              // | || [O.4] FC_F1     ||
    pub baton_mask: u32,                                                                                             // | || [POD] BATON     ||
    /**
     * DAR diagnostic subcode (`0` when clean, `504` on self-audit halt).
     */                                                                                                              // | || [O.4] FC_F2     ||
    pub dar_code: u32,                                                                                               // | || [POD] DAR       ||
    /**
     * Macro CPI- rail ground clarity (`+1` clear, `-2` trip).
     */                                                                                                              // | || [O.4] FC_F3     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /**
     * Micro -SI execution verdict (`+1`, `0`, `-1`, `-2`).
     */                                                                                                              // | || [O.4] FC_F4     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /**
     * Leaf ordinal inside the CMake capsule (`1` for `types`).
     */                                                                                                              // | || [O.4] FC_F5     ||
    pub leaf_index: u8,                                                                                              // | || [POD] LEAF      ||
    /**
     * Explicit zero alignment tail locking exact 12-byte C-ABI size (`0`).
     */                                                                                                              // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Proof Sheet POD synthesized in `cmake::types` Block 4.
 *
 * # Fields
 * - `earned_baton`: Earned baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
 * - `criteria_mask`: 4-bit section pass mask (`0x000F` full pass).
 * - `escalation_code`: Zero when clean, else `504` (`E-LANG-0504`).
 * - `sec1_verify..sec4_emerge`: Section 1..4 verdicts (`+1/0/-1/-2`).
 * - `validity` / `soundness` / `t4_verdict` / `reserved`: Formal proof summary and zero pad.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `16` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0504 | Tryte5 243/0xF3 Halt]`: Non-zero `escalation_code = 504`.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct CmakeTypesProofSheet {                                                                                    // | || [O.4] PS_DEF    ||
    /**
     * Earned baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
     */                                                                                                              // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /**
     * Four-bit pass mask across Section 1..Section 4 (`0x000F` full pass).
     */                                                                                                              // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /**
     * Zero when clean, else DAR escalation subcode `504` (`E-LANG-0504`).
     */                                                                                                              // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /**
     * Section 1 (`Always Pass`) static pin verification verdict (`+1/-2`).
     */                                                                                                              // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /**
     * Section 2 (`Never Fail`) self-audit validation verdict (`+1/-2`).
     */                                                                                                              // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /**
     * Section 3 (`Invariants`) helper/status gate verdict (`+1/0/-1/-2`).
     */                                                                                                              // | || [O.4] PS_F6     ||
    pub sec3_triad: i8,                                                                                              // | || [POD] PS_S3     ||
    /**
     * Section 4 (`Emergence`) earned-seal emergence verdict (`+1/0/-1/-2`).
     */                                                                                                              // | || [O.4] PS_F7     ||
    pub sec4_emerge: i8,                                                                                             // | || [POD] PS_S4     ||
    /**
     * Formal validity bit (`+1` valid, `-2` halted).
     */                                                                                                              // | || [O.4] PS_F8     ||
    pub validity: i8,                                                                                                // | || [POD] PS_VAL    ||
    /**
     * Formal soundness bit (`+1` sound, `0` await, `-1` unsound).
     */                                                                                                              // | || [O.4] PS_F9     ||
    pub soundness: i8,                                                                                               // | || [POD] PS_SND    ||
    /**
     * Collapsed minimum quad-state T4 verdict across Sections 1..4.
     */                                                                                                              // | || [O.4] PS_F10    ||
    pub t4_verdict: i8,                                                                                              // | || [POD] PS_T4     ||
    /**
     * Explicit zero alignment tail locking exact 16-byte C-ABI size (`0`).
     */                                                                                                              // | || [O.4] PS_F11    ||
    pub reserved: u8,                                                                                                // | || [POD] PS_PAD    ||
}                                                                                                                  // ==| || [POD] END_PS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model | O.6: Intake Posture Gate (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - + || [O.5..6] MODEL  ||
// ||   : For Everyday Builders: Names CMake floors, modules, and paren checks cleanly before auditing build scripts.   : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Separates `RegFloor`, `RegModule`, scan outcomes & `DIAG_LANG_CMAKE_*` codes     : || [O.5] INTERMED  ||
// ||   :   cleanly across `cmake/types`, `cmake/scan`, and `cmake/verify`.                                             : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B `rust_opening.lib` (`0x01`) pinning 12B/16B PODs, 8-Floor       : || [O.5] ENGINE    ||
// ||   :   registry records, and downward `FRAMEWORK_SEALED == 1` interlock inside Static Hemisphere X.                : || [O.5] ENGINE+   ||
// ||   : @intake_posture class=rust_opening.lib | domain=toolchain | role=types_leaf | zero_deps=true | no_leak=true   : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | CMake Registry & Helper Engine           | [Z:+1] BODY     || [Z:+1] BODY     ||
// || Level 2 Chambers: [B.0] Index | [B.1] String Helpers | [B.2] Outcome Helpers | [B.3] Status Gate | [B.4] Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: BODY INDEX (class=rust_body.lib | B.1..B.4 | OPENING --> BODY --> AUDIT) | Z=0 INDEX ]-----------------+ || [REQ] B.0 INDEX ||
// || | - [B.1] [Square]   TOML Reg Strings: `unquote_toml_str` & `push_quoted_items` for `cmake/registry.toml`.        | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Outcome Helpers : `CmakeParenScanOutcome::is_clean` & `CmakeModuleScanOutcome::is_clean`.    | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Leaf Status Gate: `eval_cmake_types_status` pure quad-state evaluator.                       | || [B.0] ITEM_3    ||
// || | - [B.4] [WHY]      Body Contract   : Tri-Audience WHY & `@body_contract` handoff to Block 4.                    | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Zero-Dependency Registry String & Array Helpers | Z=0 STRINGS ]-------------------------------+ || [B.1] STRINGS   ||
// || | DOC: WHAT - Exposes `unquote_toml_str` and `push_quoted_items` used by `cmake::scan::parse_cmake_registry`.     | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `cmake/registry.toml` floor/module parsing dependency-free and deterministic.                 | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Pure slice trimming and quoted-element iteration with zero regex or external crate dependencies.    | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Registry Scalar & Array-Item Extraction Helpers ([MIN/REQ]) ]-------------------------------------- | || [B.1.1] STR_FNS ||
// || | - - [ Group B.1.1.a: `unquote_toml_str` & `push_quoted_items` ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
/**
 * Strips whitespace, trailing commas, and outer double quotes from a `cmake/registry.toml`
 * scalar value.
 *
 * # Arguments
 * - `raw`: Raw right-hand-side slice after `=` in `registry.toml`.
 *
 * # Returns
 * Unquoted `String` ready for floor or module path storage.
 *
 * # Panics & Invariants
 * Pure slice transformation; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0502 | Tryte5 244/0xF4 Rollback]`: Normalizes floor names and module paths.
 */                                                                                                                  // | || [B.1] DOC_UQ    ||
#[must_use]                                                                                                          // | || [B.1] MU_UQ     ||
pub fn unquote_toml_str(raw: &str) -> String {                                                                       // | || [B.1] FN_UQ     ||
    raw.trim().trim_end_matches(',').trim_matches('"').to_string()                                                 // ==| || [B.1] UQ_RET    ||
}                                                                                                                    // | || [B.1] FN_UQE    ||
/**
 * Extracts all non-empty double-quoted string literals from `buf` and appends them to `out`.
 *
 * # Arguments
 * - `buf`: Single line or inline array segment from `cmake/registry.toml`.
 * - `out`: Mutable `Vec<String>` receiving extracted quoted module/dependency paths.
 *
 * # Returns
 * `()` after pushing every non-empty quoted item in left-to-right order.
 *
 * # Panics & Invariants
 * Stops cleanly if an odd trailing quote appears; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0502 | Tryte5 244/0xF4 Rollback]`: Populates `RegFloor::modules` and `depends_on`.
 */                                                                                                                  // | || [B.1] DOC_PQ    ||
pub fn push_quoted_items(buf: &str, out: &mut Vec<String>) {                                                         // | || [B.1] FN_PQ     ||
    let mut rest = buf;                                                                                              // | || [B.1] PQ_RST    ||
    while let Some(s) = rest.find('"') {                                                                             // | || [B.1] PQ_WH     ||
        let after = &rest[s + 1..];                                                                                  // | || [B.1] PQ_AFT    ||
        let Some(e) = after.find('"') else { break; };                                                               // | || [B.1] PQ_END    ||
        let item = &after[..e];                                                                                      // | || [B.1] PQ_ITM    ||
        if !item.is_empty() { out.push(item.to_string()); }                                                          // | || [B.1] PQ_PSH    ||
        rest = &after[e + 1..];                                                                                      // | || [B.1] PQ_ADV    ||
    }                                                                                                                // | || [B.1] PQ_EWH    ||
}                                                                                                                    // | || [B.1] FN_PQE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Pure Scan-Outcome Readiness Predicates | Z=0 PREDICATES ]-----------------------------------+ || [B.2] PRED      ||
// || | DOC: WHAT - Exposes `is_clean` convenience predicates on `CmakeParenScanOutcome` & `CmakeModuleScanOutcome`.    | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Lets `cmake::scan` self-audit and unit tests verify scan carriers cleanly in one expression.        | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Zero-allocation read-only predicates returning `bool`.                                              | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Outcome Cleanliness Predicates ([STD]) ]----------------------------------------------------------- | || [B.2.1] PRED_FN ||
// || | - - [ Group B.2.1.a: `CmakeParenScanOutcome` & `CmakeModuleScanOutcome` Predicates ] - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
impl CmakeParenScanOutcome {                                                                                         // | || [B.2] IMPL_PO   ||
    /**
     * Returns `true` when zero unmatched closing parens, unclosed strings, or open parens exist.
     *
     * # Arguments
     * - `&self`: Reference to [`CmakeParenScanOutcome`].
     *
     * # Returns
     * `true` when parenthesis and quote balance holds cleanly, else `false`.
     *
     * # Panics & Invariants
     * Pure read-only predicate; never panics.
     *
     * # Diagnostic & DAR Codes
     * - `[E-LANG-0501 | Tryte5 244/0xF4 Rollback]`: `false` signals a paren/quote error.
     */                                                                                                              // | || [B.2] DOC_POC   ||
    #[must_use]                                                                                                      // | || [B.2] MU_POC    ||
    pub fn is_clean(&self) -> bool {                                                                                 // | || [B.2] FN_POC    ||
        self.unmatched_close_lines.is_empty() && !self.unclosed_string                                               // | || [B.2] POC_1     ||
            && self.unclosed_open_line.is_none()                                                                   // ==| || [B.2] POC_2     ||
    }                                                                                                                // | || [B.2] FN_POCE   ||
}                                                                                                                    // | || [B.2] IMPL_POE  ||
impl CmakeModuleScanOutcome {                                                                                        // | || [B.2] IMPL_MO   ||
    /**
     * Returns `true` when a Class B `*.cmake` module declares `include_guard` and no `project()`.
     *
     * # Arguments
     * - `&self`: Reference to [`CmakeModuleScanOutcome`].
     *
     * # Returns
     * `true` when `has_include_guard` holds and `active_project_line` is `None`.
     *
     * # Panics & Invariants
     * Pure `const fn` predicate; never panics.
     *
     * # Diagnostic & DAR Codes
     * - `[E-LANG-0501 | Tryte5 244/0xF4 Rollback]`: `false` signals Class B module guard drift.
     */                                                                                                              // | || [B.2] DOC_MOC   ||
    #[must_use]                                                                                                      // | || [B.2] MU_MOC    ||
    pub const fn is_clean(&self) -> bool {                                                                           // | || [B.2] FN_MOC    ||
        self.has_include_guard && self.active_project_line.is_none()                                               // ==| || [B.2] MOC_RET   ||
    }                                                                                                                // | || [B.2] FN_MOCE   ||
}                                                                                                                    // | || [B.2] IMPL_MOE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Quad-State Leaf Status Evaluator | Z=0 GATE ]--------------------------------------------+ || [B.3] GATE      ||
// || | DOC: WHAT - Exposes `eval_cmake_types_status` evaluating Rev 5 and readiness into `CmakeLeafStatus`.            | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Grounds Block 4 Section 3 assertions and 16B Proof Sheet synthesis on one pure `const fn`.          | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Checks `FRAMEWORK_SEALED == 1`, `rev == 5`, and `ready` with zero heap allocation.                  | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Pure `const fn` Quad-State Status Evaluator ([MIN/REQ]) ]------------------------------------------ | || [B.3.1] EVAL    ||
// || | - - [ Group B.3.1.a: `eval_cmake_types_status` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/**
 * Evaluates [`CmakeLeafStatus`] for `cmake::types` from ABI revision and readiness flag.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 * - `ready`: `true` when registry helpers and outcome checks passed cleanly.
 *
 * # Returns
 * - [`CmakeLeafStatus::Halt`] (`-2`) if `FRAMEWORK_SEALED != 1` or `rev != 5`.
 * - [`CmakeLeafStatus::Rollback`] (`-1`) if `ready` is `false`.
 * - [`CmakeLeafStatus::Proceed`] (`+1`) otherwise.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0504 | Tryte5 243/0xF3 Halt]`: Maps directly to `Halt (-2)`.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub const fn eval_cmake_types_status(rev: u32, ready: bool) -> CmakeLeafStatus {                                     // | || [B.3] FN_EV     ||
    if FRAMEWORK_SEALED != 1 || rev != CMAKE_TYPES_INTERFACE_REV { CmakeLeafStatus::Halt }                           // | || [B.3] EV_H      ||
    else if !ready { CmakeLeafStatus::Rollback }                                                                     // | || [B.3] EV_R      ||
    else { CmakeLeafStatus::Proceed }                                                                              // ==| || [B.3] EV_P      ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: [WHY] Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [B.4] WHY       ||
// ||   : For Everyday Builders: Keeps CMake registry strings and balance checks simple and trustworthy.                : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Centralizes `unquote_toml_str`, `push_quoted_items`, and scan outcome helpers    : || [B.4] INTERMED  ||
// ||   :   with full docstrings and `DIAG_LANG_CMAKE_*` mappings.                                                      : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dependency Wing-7B `rust_body.lib` (`0x01`) handing pure helpers   : || [B.4] ENGINE    ||
// ||   :   to `cmake::scan` and `cmake::verify` with zero report mutation (`no_leak=true`).                            : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | domain=toolchain | pure=true | no_leak=true | audience=tri               : || [B.4] CONTRACT  ||
// ||   : @body_contract+ schema_tier=standard | subsections=3 | groups=3                                               : || [B.4] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT BLOCK | [Y-SPACE] VERIFY->VALIDATE->TRIAD->UNIT->PROOF | BODY --> AUDIT --> CLOSING | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Chambers: [A.0] Index | [A.1] Static | [A.2] Self-Audit | [A.3] DAR | [A.4] Tests | [A.5] Proof | [A.6] WHY || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: AUDIT INDEX (class=rust_audit.lib | A.1..A.6 | BODY --> AUDIT --> CLOSING) | Z=0 INDEX ]---------------+ || [REQ] A.0 INDEX ||
// || | - [A.1]   [VERIFY]   Always Pass : 7 compile-time calipers locking Rung 6, Rev 5, DAR codes & 12B/16B PODs.     | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `cmake_types_self_audit()` testing unquote, arrays & outcome predicates.     | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    DAR Matrix  : `cmake_types_triad_gate(rev)` + 4-row Tryte5 DAR escalation ledger.          | || [A.0] ITEM_3    ||
// || | - [A.4]   [UNIT]     Tests (1..4): Inline `#[cfg(test)]` suite proving string helpers, PODs & `0x01` commit.    | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable 16B `cmake_types_proof_sheet()` (1x eval -> `0x01` baton).        | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` handoff to Block 5 Closing.             | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers) | Z=0 STATIC ]--------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks `FRAMEWORK_SEALED == 1`, Rev 5, baton `0x01`, DAR subcodes `501..504` & 12B/16B PODs.         | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops compilation immediately if any ABI pin, DAR code, or POD size drifts.                         | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Seven zero-cost `const _: () = assert!(...)` assertions verified before any test executes.          | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Interlock, DAR Code & C-ABI Layout Assertions ([MIN/REQ]) ]--------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Seven Zero-Cost Compile-Time CMake Types Calipers ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(FRAMEWORK_SEALED == 1);                                                                      // ==| || [A.1] FW_PIN    ||
const _: () = assert!(CMAKE_TYPES_INTERFACE_REV == 5 && CMAKE_TYPES_BATON_BIT == 0x01);                            // ==| || [A.1] REV_PIN   ||
const _: () = assert!(!CMAKE_TYPES_MODULE_ID.is_empty() && !CMAKE_AUDITOR_ID.is_empty());                          // ==| || [A.1] ID_PIN    ||
const _: () = assert!(DIAG_LANG_CMAKE_FLOOR_OR_GUARD.subcode == 501);                                              // ==| || [A.1] D501_PIN  ||
const _: () = assert!(                                                                                               // | || [A.1] D502_0    ||
    DIAG_LANG_CMAKE_REGISTRY_PARITY.subcode == 502                                                                   // | || [A.1] D502_1    ||
        && DIAG_LANG_CMAKE_FORBIDDEN_CALL.subcode == 503                                                             // | || [A.1] D503_1    ||
        && DIAG_LANG_CMAKE_SELF_AUDIT_HALT.subcode == 504,                                                           // | || [A.1] D504_1    ||
);                                                                                                                 // ==| || [A.1] D504_E    ||
const _: () = assert!(core::mem::size_of::<CmakeTypesFlightCard>() == 12);                                         // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<CmakeTypesProofSheet>() == 16);                                         // ==| || [A.1] PS_SIZE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (In-Memory Self-Audit Probe) | Z=0 VALIDATE ]------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies `unquote_toml_str`, `push_quoted_items`, and scan outcome predicates in memory.            | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Certifies CMake helper primitives stay sound before `cmake::scan` parses `registry.toml`.           | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive `cmake_types_self_audit()` returning static `E-LANG-0504` messages on drift.        | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive `cmake_types_self_audit` Probe ([MIN/REQ]) ]--------------------------------------- | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: `cmake_types_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * Runs a non-destructive in-memory self-audit over `cmake::types` helpers and outcome types.
 *
 * # Arguments
 * None (validates compiled helper behavior strictly in memory).
 *
 * # Returns
 * `Ok(())` when `unquote_toml_str`, `push_quoted_items`, and outcome cleanliness predicates hold.
 *
 * # Errors
 * Returns a static `[E-LANG-0504]` reason if any helper or status predicate drifts.
 *
 * # Panics & Invariants
 * Never panics and never touches disk.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0504 | Tryte5 243/0xF3 Halt]`: Emitted on any leaf invariant drift.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn cmake_types_self_audit() -> Result<(), &'static str> {                                                        // | || [A.2] FN_SA     ||
    if unquote_toml_str(" \"cmake/a.cmake\", ") != "cmake/a.cmake" {                                                 // | || [A.2] SA_UQ     ||
        return Err("[E-LANG-0504] cmake::types self-audit failed: unquote_toml_str drifted");                        // | || [A.2] SA_E1     ||
    }                                                                                                                // | || [A.2] SA_UQE    ||
    let mut items = Vec::new();                                                                                      // | || [A.2] SA_IT     ||
    push_quoted_items("[\"cmake/a.cmake\", \"cmake/b.cmake\"]", &mut items);                                         // | || [A.2] SA_PQ     ||
    if items != ["cmake/a.cmake", "cmake/b.cmake"] {                                                                 // | || [A.2] SA_ITK    ||
        return Err("[E-LANG-0504] cmake::types self-audit failed: push_quoted_items drifted");                       // | || [A.2] SA_E2     ||
    }                                                                                                                // | || [A.2] SA_ITE    ||
    let ok_mod = CmakeModuleScanOutcome { has_include_guard: true, active_project_line: None };                      // | || [A.2] SA_MO     ||
    if !CmakeParenScanOutcome::default().is_clean() || !ok_mod.is_clean() {                                          // | || [A.2] SA_CLN    ||
        return Err("[E-LANG-0504] cmake::types self-audit failed: outcome is_clean drifted");                        // | || [A.2] SA_E3     ||
    }                                                                                                                // | || [A.2] SA_CLNE   ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Triad Gate & Tryte5 DAR Ledger | Z=0 TRIAD ]----------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `cmake_types_triad_gate(rev)` and documents the 4-state `DIAG_LANG_CMAKE_*` DAR ledger.        | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) on revision drift or self-audit fault before releasing baton `0x01`.          | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `cmake_types_self_audit()` then `eval_cmake_types_status(rev, true)`.                         | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: `cmake_types_triad_gate` & O(1) DAR Fault Map ([STD]) ]-------------------------------------------- | || [A.3.1] TRIAD   ||
// || | - - [ Group A.3.1.a: `cmake_types_triad_gate` & O(1) `DAR_MAP` ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/**
 * Runs the Wing-7B `cmake::types` Signal Triad gate for revision `rev`.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 *
 * # Returns
 * [`CmakeLeafStatus::Proceed`] when self-audit passes at Rev 5, else [`CmakeLeafStatus::Halt`].
 *
 * # Panics & Invariants
 * Fails closed on any self-audit failure or revision mismatch; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0504 | Tryte5 243/0xF3 Halt]`: Returned whenever self-audit or revision fails.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn cmake_types_triad_gate(rev: u32) -> CmakeLeafStatus {                                                         // | || [A.3] FN_TG     ||
    if cmake_types_self_audit().is_err() { return CmakeLeafStatus::Halt; }                                           // | || [A.3] TG_SA     ||
    eval_cmake_types_status(rev, true)                                                                             // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || | DAR_LEDGER : E-LANG-0501 (244/0xF4 Floor/Guard) | E-LANG-0502 (244/0xF4 Registry DAG)                           | || [A.3] DAR_1     ||
// || | DAR_LEDGER+: E-LANG-0503 (244/0xF4 Forbidden)   | E-LANG-0504 (243/0xF3 Halt)                                   | || [A.3] DAR_2     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [UNIT] Section 4 - Four-Section Inline Unit Tests | Z=0 UNIT_TESTS ]-----------------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Verifies registry string helpers, fault statuses, outcome predicates & 16B Proof Sheet commit.      | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Wing-7B `cmake::types` foundation stays green under `cargo test --lib`.                    | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]` with zero test leakage outside Block 4.                      | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section `cmake::types` Unit Suite ([STD]) ]--------------------------------------------------- | || [A.4.1] SUITE   ||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_T     ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] CLIPPY    ||
mod tests {                                                                                                          // | || [A.4] MOD_T     ||
    use super::*;                                                                                                    // | || [A.4] USE_S     ||
    /**
     * Section 1 (`Always Pass`) inline test verifying registry string unquoting & array items.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `unquote_toml_str` and `push_quoted_items` parse nominal registry inputs cleanly.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` if registry string extraction drifts.
     *
     * # Diagnostic & DAR Codes
     * Confirms clean `+1:PROCEED` helper behavior without `[E-LANG-0502]`.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_AT     ||
    fn test_cmake_types_sec1_always_pass_registry_strings() {                                                        // | || [A.4] T1_FN     ||
        assert_eq!(unquote_toml_str("\"cmake/toolchain.cmake\","), "cmake/toolchain.cmake");                         // | || [A.4] T1_A1     ||
        let mut out = Vec::new();                                                                                    // | || [A.4] T1_V      ||
        push_quoted_items("[\"cmake/f0.cmake\", \"cmake/f1.cmake\"]", &mut out);                                     // | || [A.4] T1_PQ     ||
        assert_eq!(out, vec!["cmake/f0.cmake", "cmake/f1.cmake"]);                                                   // | || [A.4] T1_A2     ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Section 2 (`Never Fail`) inline test verifying fail-closed status and dirty outcomes.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when revision drift halts, unready rolls back, and dirty outcomes return `false`.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` if fail-closed guards leak.
     *
     * # Diagnostic & DAR Codes
     * Verifies `[E-LANG-0504 | Tryte5 243/0xF3 Halt]` on wrong revision.
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_AT     ||
    fn test_cmake_types_sec2_never_fail_status_and_dirty_outcomes() {                                                // | || [A.4] T2_FN     ||
        assert_eq!(eval_cmake_types_status(4, true), CmakeLeafStatus::Halt);                                         // | || [A.4] T2_A1     ||
        assert_eq!(eval_cmake_types_status(5, false), CmakeLeafStatus::Rollback);                                    // | || [A.4] T2_A2     ||
        let bad_p = CmakeParenScanOutcome { unclosed_string: true, ..Default::default() };                           // | || [A.4] T2_BP     ||
        let bad_m = CmakeModuleScanOutcome {                                                                         // | || [A.4] T2_BM0    ||
            has_include_guard: true, active_project_line: Some(3),                                                   // | || [A.4] T2_BM1    ||
        };                                                                                                           // | || [A.4] T2_BM     ||
        assert!(!bad_p.is_clean() && !bad_m.is_clean());                                                             // | || [A.4] T2_A3     ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Section 3 (`Invariants`) inline test verifying DAR code formatting and self-audit.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `DIAG_LANG_CMAKE_*` labels and `cmake_types_self_audit()` pass cleanly.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` on code or triad gate drift.
     *
     * # Diagnostic & DAR Codes
     * Verifies `E-LANG-0501..E-LANG-0504` tags cleanly.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_AT     ||
    fn test_cmake_types_sec3_invariants_dar_codes_and_self_audit() {                                                 // | || [A.4] T3_FN     ||
        assert_eq!(DIAG_LANG_CMAKE_FLOOR_OR_GUARD.format_tag(), "E-LANG-0501");                                      // | || [A.4] T3_A1     ||
        assert_eq!(DIAG_LANG_CMAKE_REGISTRY_PARITY.format_tag(), "E-LANG-0502");                                     // | || [A.4] T3_A2     ||
        assert_eq!(DIAG_LANG_CMAKE_FORBIDDEN_CALL.format_tag(), "E-LANG-0503");                                      // | || [A.4] T3_A3     ||
        assert_eq!(DIAG_LANG_CMAKE_SELF_AUDIT_HALT.format_tag(), "E-LANG-0504");                                     // | || [A.4] T3_A4     ||
        assert!(cmake_types_self_audit().is_ok());                                                                   // | || [A.4] T3_A5     ||
        assert_eq!(cmake_types_triad_gate(5), CmakeLeafStatus::Proceed);                                             // | || [A.4] T3_A6     ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Section 4 (`Emergence`) inline test verifying 16B Proof Sheet, Flight Card & `0x01` commit.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `cmake_types_proof_sheet` packs `0x01` and `commit_cmake_types_baton` succeeds.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` on proof or commit law regression.
     *
     * # Diagnostic & DAR Codes
     * Verifies `+1:PROCEED` `0x01` release without `[E-LANG-0504 | Tryte5 243/0xF3 Halt]`.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_AT     ||
    fn test_cmake_types_sec4_emergence_proof_sheet_and_commit() {                                                    // | || [A.4] T4_FN     ||
        let ps = cmake_types_proof_sheet();                                                                          // | || [A.4] T4_PS     ||
        let card = cmake_types_flight_card();                                                                        // | || [A.4] T4_FC     ||
        assert_ne!(ps.earned_baton, 0);                                                                              // | || [A.4] T4_BT     ||
        assert_eq!(ps.criteria_mask, 0x000F);                                                                        // | || [A.4] T4_MK     ||
        assert!(is_cmake_types_ready());                                                                             // | || [A.4] T4_RD     ||
        assert_eq!(commit_cmake_types_baton(&card), Ok(CMAKE_TYPES_BATON_BIT));                                      // | || [A.4] T4_CM     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]---------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `CmakeTypesProofSheet` evaluating Sec 1..Sec 4 once (`1x`) & releasing `0x01`.      | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Lets `cmake/mod.rs` verify `cmake::types` in O(1) without cascading re-evaluations.                 | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `cmake_types_flight_card` and `is_cmake_types_ready`.                        | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `cmake_types_proof_sheet` & Baton Interlock ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates `cmake::types` criteria once (`1x`) and synthesizes a 16-byte [`CmakeTypesProofSheet`].
 *
 * # Arguments
 * None (evaluates compiled static pins and [`cmake_types_self_audit`] in a single pass).
 *
 * # Returns
 * Exact 16-byte `#[repr(C)]` [`CmakeTypesProofSheet`] packing `earned_baton`, criteria mask,
 * section verdicts, validity, soundness, and escalation subcode.
 *
 * # Panics & Invariants
 * Single-pass zero-heap evaluation consumed once by Block 5 Flight Card builders; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Releases `earned_baton` (`0x01` in high 16 bits) strictly when `validity > 0` and `t4 >= 0`.
 * - Encodes `escalation_code = 504` (`[E-LANG-0504 | Tryte5 243/0xF3 Halt]`) on failure.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn cmake_types_proof_sheet() -> CmakeTypesProofSheet {                                                           // | || [A.5] FN_PS     ||
    let s1: i8 = if FRAMEWORK_SEALED == 1 && CMAKE_TYPES_INTERFACE_REV == 5 { 1 } else { -2 };                       // | || [A.5] PS_S1     ||
    let s2: i8 = if cmake_types_self_audit().is_ok() { 1 } else { -2 };                                              // | || [A.5] PS_S2     ||
    let s3: i8 = if s2 == 1 {                                                                                        // | || [A.5] PS_S3A    ||
        eval_cmake_types_status(CMAKE_TYPES_INTERFACE_REV, true) as i8                                               // | || [A.5] PS_S3B    ||
    } else { -2 };                                                                                                   // | || [A.5] PS_S3E    ||
    let s4: i8 = if s1 == 1 && s2 == 1 && CMAKE_TYPES_SEALED == 1 { s3 } else { -2 };                                // | || [A.5] PS_S4     ||
    let t4 = s1.min(s2).min(s3).min(s4);                                                                             // | || [A.5] PS_T4     ||
    let validity: i8 = if s1 == 1 && s2 == 1 { 1 } else { -2 };                                                      // | || [A.5] PS_VAL    ||
    let soundness: i8 = if t4 >= 1 { 1 } else if t4 == 0 { 0 } else { -1 };                                          // | || [A.5] PS_SND    ||
    let mut mask: u16 = 0;                                                                                           // | || [A.5] PS_M0     ||
    if s1 >= 0 { mask |= 0x0001; }                                                                                   // | || [A.5] PS_M1     ||
    if s2 >= 0 { mask |= 0x0002; }                                                                                   // | || [A.5] PS_M2     ||
    if s3 >= 0 { mask |= 0x0004; }                                                                                   // | || [A.5] PS_M3     ||
    if s4 >= 0 { mask |= 0x0008; }                                                                                   // | || [A.5] PS_M4     ||
    let esc: u16 = if t4 < 0 { 504 } else { 0 };                                                                     // | || [A.5] PS_ESC    ||
    let earned: u32 = if validity > 0 && t4 >= 0 {                                                                   // | || [A.5] PS_E0     ||
        (CMAKE_TYPES_BATON_BIT << 16) | (u32::from(soundness > 0) << 8) | u32::from(mask)                            // | || [A.5] PS_E1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_EE     ||
    CmakeTypesProofSheet {                                                                                           // | || [A.5] PS_RET0   ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_RET1   ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_RET2   ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_RET3   ||
    }                                                                                                              // ==| || [A.5] PS_RETE   ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Confirms CMake registry strings and outcomes stay accurate before scanning starts.     : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Locks 7 compile-time calipers, self-audit, 4 unit tests & 16B Proof Sheet.       : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B CMake types leaf (`0x01`) `rust_audit.lib` bench releasing      : || [A.6] ENGINE    ||
// ||   :   `0x01` strictly when all helpers & 4 `DIAG_LANG_CMAKE_*` codes hold (`no_leak=true`).                       : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    Readiness & Card : `cmake_types_flight_card` & `is_cmake_types_ready`.                        | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] Double-Rail/T5   : `project_cmake_types_rail` & `project_cmake_types_tryte5`.                 | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  Earned Baton     : `CMAKE_TYPES_SEALED = 1` & Proof Card reconciliation (`0x01`).             | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  Commit Gate      : `can_commit_cmake_types` & `commit_cmake_types_baton`.                     | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] 4 States & 3rd   : Tri-Audience WHY, 4 witness states, `@closing_contract` & 3rd key.         | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Live Readiness & 12B Flight Card Synthesizer | Z=0 PLAY ]--------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 12B `CmakeTypesFlightCard` via 1x `cmake_types_proof_sheet` & exposes leaf readiness.   | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero double-eval: Flight Card reads `ProofSheet` once (`1x`) and maps its verdict onto both rails.  | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Stack-only constructors returning exact 12B POD and boolean readiness predicate.                    | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: `cmake_types_flight_card` & `is_cmake_types_ready` ([MIN/REQ]) ]----------------------------------- | || [C.1.1] PLAY    ||
// || | - - [ Group C.1.1.a: 1x Flight Card & Readiness Predicate ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Synthesizes the 12-byte [`CmakeTypesFlightCard`] by evaluating [`cmake_types_proof_sheet`]
 * once (`1x`).
 *
 * # Arguments
 * None (evaluates Block 4 `cmake_types_proof_sheet()` once cleanly).
 *
 * # Returns
 * Exact 12-byte `#[repr(C)]` [`CmakeTypesFlightCard`] carrying `baton_mask`, `dar_code`,
 * CPI-/SI rails, `leaf_index = 1`, and zero `reserved`.
 *
 * # Panics & Invariants
 * Single-pass zero-heap synthesis avoiding double evaluation of Block 4 checks; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Valid proof -> `baton_mask = 0x01`, `dar_code = 0`, `macro_cpi = +1`, `micro_si = +1`
 * - Self-audit halt -> `dar_code = 504` (`[E-LANG-0504 | Tryte5 243/0xF3 Halt]`)
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn cmake_types_flight_card() -> CmakeTypesFlightCard {                                                           // | || [C.1] FN_FC     ||
    let ps = cmake_types_proof_sheet();                                                                              // | || [C.1] FC_PS     ||
    CmakeTypesFlightCard {                                                                                           // | || [C.1] FC_0      ||
        baton_mask: if ps.earned_baton != 0 { CMAKE_TYPES_BATON_BIT } else { 0 },                                    // | || [C.1] FC_1      ||
        dar_code: u32::from(ps.escalation_code),                                                                     // | || [C.1] FC_2      ||
        macro_cpi: if ps.validity > 0 { 1 } else { -2 },                                                             // | || [C.1] FC_3      ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_4      ||
        leaf_index: 1,                                                                                               // | || [C.1] FC_5      ||
        reserved: 0,                                                                                                 // | || [C.1] FC_6      ||
    }                                                                                                              // ==| || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `cmake::types` earns its `0x01` leaf baton cleanly.
 *
 * # Arguments
 * None (evaluates `cmake_types_proof_sheet()` once).
 *
 * # Returns
 * `true` when `earned_baton != 0`, else `false`.
 *
 * # Panics & Invariants
 * Non-destructive readiness check; never panics or writes disk.
 *
 * # Diagnostic & DAR Codes
 * Returns `false` whenever `[E-LANG-0504 | Tryte5 243/0xF3 Halt]` trips in Block 4.
 */                                                                                                                  // | || [C.1] DOC_RD    ||
#[must_use]                                                                                                          // | || [C.1] MU_RD     ||
pub fn is_cmake_types_ready() -> bool { cmake_types_proof_sheet().earned_baton != 0 }                              // ==| || [C.1] FN_RD     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Double-Rail Label & Tryte5 Sentinel Projectors | Z=0 PROJECT ]-------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `CmakeTypesFlightCard` onto CPI-/SI Double-Rail labels & Tryte5 sentinel bytes.            | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Wing-7B CMake telemetry aligned with Track 0 Tryte5 (`243..246`) & Double-Rail labels.        | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` matchers reverse-walking `Closing <-- Audit` over `(macro_cpi, micro_si)`.          | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Double-Rail & Tryte5 Projection Functions ([STD]) ]------------------------------------------------ | || [C.2.1] PROJ    ||
// || | - - [ Group C.2.1.a: `project_cmake_types_rail` & `project_cmake_types_tryte5` ] - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
/**
 * Projects [`CmakeTypesFlightCard`] onto its CPI-/SI Double-Rail status label.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`CmakeTypesFlightCard`].
 *
 * # Returns
 * `"CLEAR:PROCEED"`, `"CLEAR:AWAIT"`, `"THROW:ROLLBACK"`, or `"TRIPWIRE:HALT"`.
 *
 * # Panics & Invariants
 * Pure `const fn` matching `(card.macro_cpi, card.micro_si)`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Maps `-2` -> `[E-LANG-0504 | Tryte5 243/0xF3 Halt]`, `-1` ->
 * `[E-LANG-0501 | Tryte5 244/0xF4 Rollback]`, `0` -> `0:AWAIT`.
 */                                                                                                                  // | || [C.2] DOC_RL    ||
#[must_use]                                                                                                          // | || [C.2] MU_RL     ||
pub const fn project_cmake_types_rail(card: &CmakeTypesFlightCard) -> &'static str {                                 // | || [C.2] FN_RL     ||
    match (card.macro_cpi, card.micro_si) {                                                                          // | || [C.2] RL_MT     ||
        (1, 1) => "CLEAR:PROCEED",                                                                                   // | || [C.2] RL_1      ||
        (1, 0) => "CLEAR:AWAIT",                                                                                     // | || [C.2] RL_2      ||
        (_, -1) => "THROW:ROLLBACK",                                                                                 // | || [C.2] RL_3      ||
        _ => "TRIPWIRE:HALT",                                                                                        // | || [C.2] RL_4      ||
    }                                                                                                                // | || [C.2] RL_MTE    ||
}                                                                                                                    // | || [C.2] FN_RLE    ||
/**
 * Projects [`CmakeTypesFlightCard`] onto its Track 0 Tryte5 sentinel byte (`243..=246`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`CmakeTypesFlightCard`].
 *
 * # Returns
 * `246` (`Proceed`), `245` (`Await`), `244` (`Rollback`), or `243` (`Halt`).
 *
 * # Panics & Invariants
 * Pure `const fn` grounded on `Tryte5Trunk::as_u8`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Maps directly to Track 0 Tryte5 sentinels (`243/0xF3 Halt` through `246/0xF6 Proceed`).
 */                                                                                                                  // | || [C.2] DOC_T5    ||
#[must_use]                                                                                                          // | || [C.2] MU_T5     ||
pub const fn project_cmake_types_tryte5(card: &CmakeTypesFlightCard) -> u8 {                                         // | || [C.2] FN_T5     ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { Tryte5Trunk::Halt.as_u8() }                                      // | || [C.2] T5_H      ||
    else if card.micro_si == -1 { Tryte5Trunk::Rollback.as_u8() }                                                    // | || [C.2] T5_R      ||
    else if card.micro_si == 0 { Tryte5Trunk::Await.as_u8() }                                                        // | || [C.2] T5_A      ||
    else { Tryte5Trunk::Proceed.as_u8() }                                                                          // ==| || [C.2] T5_P      ||
}                                                                                                                    // | || [C.2] FN_T5E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Earned Leaf Baton Seal (`0x01`) | Z=0 RECORD ]------------------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes compile-time sealed baton `CMAKE_TYPES_SEALED = 1` consumed by `scan`, `verify` & hub.    | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Enables O(1) earned-baton interlocking across Wing-7B `cmake/` without recursive runtime audits.    | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Single `pub const u32` locked by Block 4 `A.5` and verified by `cmake::scan` `A.1`.                 | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Compile-Time Earned Baton Lock ([MIN/REQ]) ]------------------------------------------------------- | || [C.3.1] BATON   ||
// || | - - [ Group C.3.1.a: `CMAKE_TYPES_SEALED` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Compile-time earned baton seal confirming Wing-7B `cmake::types` (`0x01`) stands sealed.
 *
 * # Value & Invariants
 * Fixed at `1` after Block 4 static calipers verify registry records, string helpers, and
 * 12B/16B PODs; read by `cmake::scan`, `cmake::verify`, and `cmake/mod.rs` in O(1).
 *
 * # Diagnostic & DAR Codes
 * Any non-`1` drift halts downstream compile-time assertions and
 * `[E-LANG-0504 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.3] DOC_SL    ||
pub const CMAKE_TYPES_SEALED: u32 = 1;                                                                             // ==| || [PIN] SEALED=1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Law Gate | Z=0 COMMIT ]---------------------------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Releases `CMAKE_TYPES_BATON_BIT` (`0x01`) strictly when `card` clears Commit Law invariants.        | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Refuses to release a baton when padding, leaf ordinal, or T4 state drifts (`-1`/`-2`).              | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_cmake_types` pure predicate gating `commit_cmake_types_baton`.                          | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Baton Release ([MIN/REQ]) ]------------------------------------------------- | || [C.4.1] COMMIT  ||
// || | - - [ Group C.4.1.a: `can_commit_cmake_types` & `commit_cmake_types_baton` ] - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release baton `0x01`.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`CmakeTypesFlightCard`].
 *
 * # Returns
 * `true` strictly when `baton_mask == 0x01`, `dar_code == 0`, `macro_cpi > 0`,
 * `micro_si >= 0`, `leaf_index == 1`, and `reserved == 0`.
 *
 * # Panics & Invariants
 * Pure `const fn` gating [`commit_cmake_types_baton`]; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal maps to `[E-LANG-0504 | Tryte5 243/0xF3 Halt]` in [`commit_cmake_types_baton`].
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_cmake_types(card: &CmakeTypesFlightCard) -> bool {                                           // | || [C.4] FN_CAN    ||
    CMAKE_TYPES_SEALED == 1 && card.baton_mask == CMAKE_TYPES_BATON_BIT && card.dar_code == 0                        // | || [C.4] CAN_1     ||
        && card.macro_cpi > 0 && card.micro_si >= 0 && card.leaf_index == 1 && card.reserved == 0                  // ==| || [C.4] CAN_RET   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_cmake_types`] before releasing `CMAKE_TYPES_BATON_BIT`
 * (`0x01`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`CmakeTypesFlightCard`] seeking leaf baton release.
 *
 * # Returns
 * `Ok(CMAKE_TYPES_BATON_BIT)` (`0x01`) when all Commit Law invariants pass cleanly.
 *
 * # Errors
 * Returns `Err("E-LANG-0504")` whenever [`can_commit_cmake_types`] returns `false`.
 *
 * # Panics & Invariants
 * Pure `const fn` atomic gate with zero side effects; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal emits `[E-LANG-0504 | Tryte5 243/0xF3 Halt]` (`DIAG_LANG_CMAKE_SELF_AUDIT_HALT`).
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_cmake_types_baton(card: &CmakeTypesFlightCard) -> Result<u32, &'static str> {                    // | || [C.4] FN_CMT    ||
    if can_commit_cmake_types(card) { Ok(CMAKE_TYPES_BATON_BIT) } else { Err("E-LANG-0504") }                      // ==| || [C.4] CMT_RET   ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness States, Contract & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Closes CMake registry and paren type labels cleanly before any build scan begins.      : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Exposes `RegFloor`, `RegModule`, scan outcomes, 4 DAR codes & `0x01` baton seal. : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B CMake types (`0x01`) leaf closing with 12B/16B PODs & witness.  : || [C.5] ENGINE    ||
// ||   : @closing_contract class=rust_closing.lib | archetype=operational | t4_state=+1:PROCEED | t4_positions=4       : || [C.5] CONTRACT  ||
// ||   : @closing_contract+ double_rail=true | proof_bound=true | commit_mode=pass_on | witness_states=4 | no_leak=true: || [C.5] CONTRACT+ ||
// ||   : @closing_contract+ audience=tri | schema_tier=standard | third_key=true | subsections=4 | groups=4            : || [C.5] CONTR_3   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Registry records, helpers & 4 DAR codes clear `0x01` baton cleanly.        : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Standby CMake posture resting calmly at `0:AWAIT`.                         : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Helper or outcome invariant mismatch isolated before scanning runs.        : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Rung-6 interlock or self-audit trip stops fail-closed (`E-LANG-0504`).     : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Proverbs 18:7 (open:WEB) [C69.145[0+0-0]]                                                : || [C.5] 3RD_KEY   ||
// ||   :   "A fool's mouth is his destruction, and his lips are a snare to his soul."                                  : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
