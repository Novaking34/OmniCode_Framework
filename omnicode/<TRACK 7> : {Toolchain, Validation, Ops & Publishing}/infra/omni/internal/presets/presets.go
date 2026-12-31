// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Preset TOML Parser & Manifest          | [Z:+1] METADATA || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, chassis, scale, directional seams & invariants.    | || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Tri-Audience Purpose  : Everyday Builder, Intermediate Dev & Senior/CPI-SI 0-dep Go guarantees.    | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 7> : {Toolchain, Validation, Ops & Publishing}/infra/omni/internal/presets/presets.go     | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track7.infra.omni.presets                                                               | || [M.2] ID        ||
// || | @group         track7.infra.omni                                                                                | || [M.2] GROUP     ||
// || | @layer         Track 7 Layer 3 - Toolchain Preset Manifest & Parser                                             | || [M.2] LAYER     ||
// || | @archetype     go_pkg | operational | std_only | zero_deps | cgo_disabled | tier_1_working                      | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> <preset_parser> [ go_pkg_presets ] | Option A 143+1 LF = 144 B                          | || [M.2] ONTOLOGY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.3] LIFECYCLE ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-11-27                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-31                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 7 Autonomic Toolchain Conductor (`omni`)                                          | || [M.4] SYSTEM    ||
// || | @role          Parse Option A `presets.toml` Without External Deps and Resolve Track & CMake Build Specs        | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; 5/5 +1:STANDARD Target)                                       | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | Go 1.26.8 stdlib-only | CGO_ENABLED=0 | static_binary                                | || [M.5] PROFILE   ||
// || | @scale         O(L) single linear pass over Option A `presets.toml` lines                                       | || [M.5] SCALE     ||
// || | @format        go_vault_package                                                                                 | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-trit <=> Option A 143+1 LF = 144 B                                 | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=16 | IDEAL=64 | MAX=256                                                     | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain lang:go pkg:presets toml_parser:zero_dep cgo:false                              | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: data/presets/presets.toml bytes | out: internal/runner + tests/{common..system}              | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; 80 banner).    | || [M.6] INVAR 1   ||
// || |                2. Strictly Go stdlib-only (quote-aware TOML parser strips `#` comments only outside quotes).    | || [M.6] INVAR 2   ||
// || |                3. Safe offline fallback via `DefaultManifest()` if disk preset overrides are absent.            | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv 2 Corinthians 10:13                                                                            : || [KJV 0] ANCHOR  ||
// ||   :   "But we will not boast of things without our measure, but according to the measure of the rule which God    : || [KJV 0] TXT     ||
// ||   :   hath distributed to us, a measure to reach even unto you." [C119.67[-+000]]                                 : || [KJV 0] TXT+    ||
// ||   : @scripture_web Numbers 9:14                                                                                   : || [WEB +1] LIGHT  ||
// ||   :   "If a foreigner lives among you, and desires to keep the Passover to Yahweh; according to the statute of    : || [WEB +1] TXT    ||
// ||   :   the Passover, and according to its ordinance, so shall he do. You shall have one statute, both for the      : || [WEB +1] TXT+   ||
// ||   :   foreigner, and for him who is born in the land.'" [C16.91[0-0-0]]                                           : || [WEB +1] COORD  ||
// ||   :   Coordinates: [C119.67[-+000]] (2 Corinthians 10:13) | [C16.91[0-0-0]] (Numbers 9:14) dual-witness anchor    : || [M.7] ANCHOR    ||
// ||   : @principle     One consistent TOML ordinance governs Track builds across compilers without external crates.   : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:1f44a0ce2c58b354fc6e8aa8:6d9e144ac7dde4e72d6f396a57bd3bdb3f4f42c3527d0644      : || [SEAL] ALGO-02  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Reads `presets.toml` so Track short names, `omniscaffold`, and CMake presets work.   : || [M.8] HUMAN     ||
// ||   :   For Intermediate Developers: Parses `[workspace]` (incl. `omniscaffold` binaries), `[[tracks]]`, and        : || [M.8] INTERMED  ||
// ||   :     `[[cmake_presets]]` with quote-aware `#` comment stripping and safe offline `DefaultManifest()` fallback. : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Zero-dep Go 1.26 `go_*.pkg` manifest parser verified natively by      : || [M.8] ENGINE    ||
// ||   :     `omnicheck go`, `PreflightPresets`, and 4-tier `-race` tests with zero external YAML/TOML crates.         : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=go_metadata.pkg | modules=10 | tags=24 | seal=V2 | zero_deps=true | no_leak=true : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard                                                       : || [M.9] CONTR_2   ||
// ||   : Identity, 0-dep TOML parser contract & ALGO-02 witness locked; yielding Static Hemisphere X to Block 2.       : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | IMPORTS, PINS & MANIFEST TYPES | [Z:+1] THRESHOLD  || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Imports | O.2 Status/Errs | O.3 Pins | O.4 Corridor | O.5 Types | O.6 Gate      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Presets Parser Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]------------+ || [REQ] O.0 INDEX ||
// || | - [class]  go_opening.pkg : Zero-dep Go 1.26 Option A TOML preset manifest parser (`internal/presets`).         | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Package & Imports : `package presets` + pure Go stdlib (`bufio`, `os`, `strconv`, `strings`| || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Status & Errors   : Quad-state `StatusCode` (-2..+1) & malformed/empty TOML errors.        | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Geometry & Rev    : Immutable Rev 5 & 16..64-bit <=> 8..32-trit width ladder constants.    | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Elastic Corridor  : MIN=16 / IDEAL=64 / MAX=256 bounds for Block 4 triad verification.     | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Manifest & Gate   : `WorkspacePaths`, `TrackSpec`, `CMakePreset`, `Manifest` & Intake Gate.| || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Package Identity & Pure Go Stdlib Imports | Z=0 THRESHOLD ]--------------------------------------------+ || [O.1] IMPORTS   ||
// || | DOC: WHAT - Declares `package presets` with pure Go stdlib scanning, error, file, strconv & string packages.    | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Option A `presets.toml` parsing 100% dependency-free without pulling third-party TOML crates. | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Imports standard library packages only inside 4-space Option A framing (`0` hard tabs).             | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Package Declaration & Stdlib Import Block ([MIN/REQ]) ]-------------------------------------------- | || [O.1.1] IMPORTS ||
// Package presets parses Option A `presets.toml` manifests and resolves Track and CMake presets.                    // | || [O.1] DOC_PKG   ||
package presets                                                                                                      // | || [O.1] PKG_DECL  ||
import (                                                                                                             // | || [O.1] IMP_OPEN  ||
    "bufio"                                                                                                          // | || [O.1] STD_BUF   ||
    "errors"                                                                                                         // | || [O.1] STD_ERR   ||
    "fmt"                                                                                                            // | || [O.1] STD_FMT   ||
    "os"                                                                                                             // | || [O.1] STD_OS    ||
    "strconv"                                                                                                        // | || [O.1] STD_CONV  ||
    "strings"                                                                                                        // | || [O.1] STD_STR   ||
)                                                                                                                    // | || [O.1] IMP_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Quad-State Status Sentinels & Preset Errors | Z=0 SENTINELS ]------------------------------------------+ || [O.2] ERRORS    ||
// || | DOC: WHAT - Locks Quad-State `StatusCode` (-2..+1) plus `ErrMalformedTOML` and `ErrPresetEmptySpec` sentinels.  | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Gives callers deterministic parse-failure errors when `presets.toml` syntax drifts or empties.      | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Declares exported `StatusCode` discriminants and `errors.New` sentinels read in Block 3 and 4.      | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Quad-State Status Enum & Parser Sentinel Errors ([MIN/REQ]) ]-------------------------------------- | || [O.2.1] ERRORS  ||
// StatusCode tracks Block 4 DAR verdicts across preset validation steps.                                            // | || [O.2] DOC_SC    ||
type StatusCode int8                                                                                                 // | || [O.2] TYPE_SC   ||
const (                                                                                                              // | || [O.2] CONST_B   ||
    StatusHalt     StatusCode = -2                                                                                   // | || [O.2] HALT      ||
    StatusRollback StatusCode = -1                                                                                   // | || [O.2] ROLLBACK  ||
    StatusAwait    StatusCode = 0                                                                                    // | || [O.2] AWAIT     ||
    StatusProceed  StatusCode = 1                                                                                    // | || [O.2] PROCEED   ||
)                                                                                                                    // | || [O.2] CONST_E   ||
var (                                                                                                                // | || [O.2] ERR_B     ||
    ErrMalformedTOML   = errors.New("malformed option A preset TOML syntax")                                         // | || [O.2] ERR_TOML  ||
    ErrPresetEmptySpec = errors.New("preset manifest defines zero tracks")                                           // | || [O.2] ERR_EMP   ||
)                                                                                                                    // | || [O.2] ERR_E     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Option A Geometry & ABI Revision Pins | Z=0 PINS ]-------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Pins Rev 5 ABI revision and 16..64-bit <=> 8..32-trit width ladder constants.                       | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives Block 4 `VerifyPresetsCalipers()` exact compile-time anchors for drift detection.             | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Declares exported uint32 constants aligned with `workspace` and `runner` packages.                  | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ABI Revision & Width Ladder Pins ([MIN/REQ]) ]----------------------------------------------------- | || [O.3.1] PINS    ||
const (                                                                                                              // | || [O.3] PINS_B    ||
    PresetsInterfaceRev uint32 = 5                                                                                   // | || [O.3] REV5      ||
    PresetsWordMinBits  uint32 = 16                                                                                  // | || [O.3] BITS_MIN  ||
    PresetsWordMaxBits  uint32 = 64                                                                                  // | || [O.3] BITS_MAX  ||
    PresetsTritMinLanes uint32 = 8                                                                                   // | || [O.3] TRIT_MIN  ||
    PresetsTritMaxLanes uint32 = 32                                                                                  // | || [O.3] TRIT_MAX  ||
)                                                                                                                    // | || [O.3] PINS_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Elastic Fallback Corridor (MIN / IDEAL / MAX) | Z=0 ENVELOPE ]-----------------------------------------+ || [O.4] ENVELOPE  ||
// || | DOC: WHAT - Declares MIN=16, IDEAL=64, MAX=256 & buffer capacity corridor constants for Block 4 triad checks.   | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps presets audit corridor bounds uniform across every Track 7 `infra/omni` package.              | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Sets immutable corridor pins checked directly by `PresetsBoundsProbe` and `PresetsTriadGate`.       | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Elastic Capacity Corridor Constants ([STD]) ]------------------------------------------------------ | || [O.4.1] CORRIDOR||
const (                                                                                                              // | || [O.4] ENV_B     ||
    PresetsFallbackMinCap uint32 = 16                                                                                // | || [O.4] MIN=16    ||
    PresetsIdealCap       uint32 = 64                                                                                // | || [O.4] IDEAL=64  ||
    PresetsMaxCap         uint32 = 256                                                                               // | || [O.4] MAX=256   ||
    PresetsBufferCap      uint32 = 64                                                                                // | || [O.4] BUF=64    ||
)                                                                                                                    // | || [O.4] ENV_E     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// || +---[ O.5: Workspace, Track & CMakePreset Structs | Z=0 TYPES ]---------------------------------------------------+ || [O.5] TYPES     ||
// || | DOC: WHAT - Defines `WorkspacePaths` (incl. `OmniscaffoldBin`), `TrackSpec`, `CMakePreset`, and `Manifest`.     | || [O.5] DOC_WHAT  ||
// || | DOC: WHY  - Gives `runner` typed access to every Track 0/7 preset, binary path, and CMake Ninja lane.           | || [O.5] DOC_WHY   ||
// || | DOC: HOW  - Populated by Block 3 `DefaultManifest()` and overridden cleanly by `ParseTOMLManifest()`.           | || [O.5] DOC_HOW   ||
// || | ---[ O.5.1: Manifest, Track & Preset Value Structs ([STD]) ]--------------------------------------------------- | || [O.5.1] TYPES   ||
// WorkspacePaths defines relative artifact and binary locations anchored at `omnicode/`.                            // | || [O.5] DOC_WP    ||
type WorkspacePaths struct {                                                                                         // | || [O.5] TYPE_WP   ||
    TargetDir           string                                                                                       // | || [O.5] WP_TGT    ||
    AliasesDir          string                                                                                       // | || [O.5] WP_AL     ||
    ReleaseBinDir       string                                                                                       // | || [O.5] WP_BIN    ||
    OmnicheckBin        string                                                                                       // | || [O.5] WP_CHK    ||
    OmnitoolBin         string                                                                                       // | || [O.5] WP_TOOL   ||
    OmniscaffoldBin     string                                                                                       // | || [O.5] WP_SCF    ||
    OmniscaffoldToolBin string                                                                                       // | || [O.5] WP_SCFT   ||
    OmniBin             string                                                                                       // | || [O.5] WP_OMNI   ||
}                                                                                                                    // | || [O.5] WP_END    ||
// TrackSpec captures toolchain orchestration metadata for a Track entry in `presets.toml`.                          // | || [O.5] DOC_TS    ||
type TrackSpec struct {                                                                                              // | || [O.5] TYPE_TS   ||
    ID            string                                                                                             // | || [O.5] TS_ID     ||
    Alias         string                                                                                             // | || [O.5] TS_AL     ||
    TrackNumber   int                                                                                                // | || [O.5] TS_NUM    ||
    DirPrefix     string                                                                                             // | || [O.5] TS_PRE    ||
    Kind          string                                                                                             // | || [O.5] TS_KIND   ||
    CMakePreset   string                                                                                             // | || [O.5] TS_CMK    ||
    CargoManifest string                                                                                             // | || [O.5] TS_CRG    ||
    GoModule      string                                                                                             // | || [O.5] TS_GO     ||
}                                                                                                                    // | || [O.5] TS_END    ||
// CMakePreset captures colon-free CMake/Ninja configure and build configuration parameters.                         // | || [O.5] DOC_CP    ||
type CMakePreset struct {                                                                                            // | || [O.5] TYPE_CP   ||
    Name        string                                                                                               // | || [O.5] CP_NAME   ||
    Track       string                                                                                               // | || [O.5] CP_TRK    ||
    Generator   string                                                                                               // | || [O.5] CP_GEN    ||
    BuildDir    string                                                                                               // | || [O.5] CP_BDIR   ||
    CCompiler   string                                                                                               // | || [O.5] CP_CC     ||
    CXXCompiler string                                                                                               // | || [O.5] CP_CXX    ||
    BuildType   string                                                                                               // | || [O.5] CP_TYPE   ||
    UseAlias    bool                                                                                                 // | || [O.5] CP_AL     ||
}                                                                                                                    // | || [O.5] CP_END    ||
// Manifest aggregates workspace paths, track targets, and CMake build presets.                                      // | || [O.5] DOC_MF    ||
type Manifest struct {                                                                                               // | || [O.5] TYPE_MF   ||
    Workspace    WorkspacePaths                                                                                      // | || [O.5] MF_WS     ||
    Tracks       []TrackSpec                                                                                         // | || [O.5] MF_TRK    ||
    CMakePresets []CMakePreset                                                                                       // | || [O.5] MF_CP     ||
}                                                                                                                    // | || [O.5] MF_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.5] END       ||
// ||   + - [ O.5b: Tri-Audience Mental Model | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Sets pure stdlib imports, binary paths, and preset records before reading TOML.        : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Locks `WorkspacePaths` (`omnicheck`, `omniscaffold`, `omni`), `TrackSpec`, and   : || [O.5] INTERMED  ||
// ||   :   `CMakePreset` schemas cleanly inside Block 2 ahead of Block 3 quote-aware Option A TOML parsing.            : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Isolates Static Hemisphere X contracts (`CGO_ENABLED=0`, zero external  : || [O.5] ENGINE    ||
// ||   :   TOML libraries) ahead of deterministic `LoadPresets()` and Block 4 caliper/self-audit checks.               : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=go_opening.pkg | archetype=operational | wx_safe=true | zero_deps=true | cgo=false      : || [O.6] POSTURE   ||
// ||   : @intake_posture+ python=false | width_ceiling=143 | record_bytes=144 | no_leak=true | audience=tri            : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ schema_tier=standard                                                                         : || [O.6] POSTURE2  ||
// ||   : Equilibrium Confirmed: All TOML preset schemas and pure stdlib imports locked cleanly at intake t = 0.        : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Quote-Aware TOML Parser & Lookups         | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org | [B.1] Default Manifest | [B.2] TOML Parser | [B.3] Lookups | [B.4] Tri-Audience WHY/Gate  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart & Structural Flow (B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]---------+ || [B.0] ORG CHART ||
// || | - [class] go_body.pkg : Zero-dep quote-aware Option A `presets.toml` manifest parser & Track/CMake resolvers.   | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Default Manifest : `DefaultManifest()` providing clean offline Track 0/7 preset defaults.    | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> TOML Parser      : `ParseTOMLManifest()` + quote-aware `#` comment stripper for Option A.    | || [B.0] ITEM_2    ||
// || | - [B.3] <Triangle> Preset Lookups   : `LoadPresets()`, `ResolveTrack()`, `ResolveCMakePreset()`.                | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   WHY & Contract   : Tri-Audience parsing notes + `@body_contract` yielding cleanly to Audit.  | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Safe Offline Default Preset Manifest | Z=0 DEFAULTS ]-----------------------------------------+ || [B.1] DEFAULTS  ||
// || | DOC: WHAT - Builds pinned Track 0/7 workspace paths (`omnicheck`, `omniscaffold`, `omni`) & 7 CMake presets.    | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `omni` deterministic offline even if `presets.toml` overrides are absent or partial.          | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Returns a pure value `Manifest` seeded with exact `target/release/*` binary paths.                  | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Offline Default Manifest Constructor ([MIN/REQ]) ]------------------------------------------------- | || [B.1.1] DEF_FN  ||
// DefaultManifest returns pinned Track 0/7 and Ninja preset configuration anchored at `omnicode/`.                  // | || [B.1] DOC_DEF   ||
func DefaultManifest() Manifest {                                                                                    // | || [B.1] FN_DEF    ||
    return Manifest{                                                                                                 // | || [B.1] RET_MF    ||
        Workspace: WorkspacePaths{                                                                                   // | || [B.1] DEF_WS    ||
            TargetDir:           "target",                                                                           // | || [B.1] WS_TGT    ||
            AliasesDir:          "target/.aliases",                                                                  // | || [B.1] WS_AL     ||
            ReleaseBinDir:       "target/release",                                                                   // | || [B.1] WS_BIN    ||
            OmnicheckBin:        "target/release/omnicheck",                                                         // | || [B.1] WS_CHK    ||
            OmnitoolBin:         "target/release/omnitool",                                                          // | || [B.1] WS_TOOL   ||
            OmniscaffoldBin:     "target/release/omniscaffold",                                                      // | || [B.1] WS_SCF    ||
            OmniscaffoldToolBin: "target/release/omniscaffold_tool",                                                 // | || [B.1] WS_SCFT   ||
            OmniBin:             "target/release/omni",                                                              // | || [B.1] WS_OMNI   ||
        },                                                                                                           // | || [B.1] END_WS    ||
        Tracks: []TrackSpec{                                                                                         // | || [B.1] DEF_TRK   ||
            {                                                                                                        // | || [B.1] TRK0_B    ||
                ID:            "t0",                                                                                 // | || [B.1] T0_ID     ||
                Alias:         "track0",                                                                             // | || [B.1] T0_AL     ||
                TrackNumber:   0,                                                                                    // | || [B.1] T0_NUM    ||
                DirPrefix:     "<TRACK 0>",                                                                          // | || [B.1] T0_PRE    ||
                Kind:          "c_rust",                                                                             // | || [B.1] T0_KIND   ||
                CMakePreset:   "track0-gcc-ninja",                                                                   // | || [B.1] T0_CMK    ||
                CargoManifest: "Cargo.toml",                                                                         // | || [B.1] T0_CRG    ||
            },                                                                                                       // | || [B.1] TRK0_E    ||
            {                                                                                                        // | || [B.1] TRK7_B    ||
                ID:            "t7",                                                                                 // | || [B.1] T7_ID     ||
                Alias:         "track7",                                                                             // | || [B.1] T7_AL     ||
                TrackNumber:   7,                                                                                    // | || [B.1] T7_NUM    ||
                DirPrefix:     "<TRACK 7>",                                                                          // | || [B.1] T7_PRE    ||
                Kind:          "rust_go",                                                                            // | || [B.1] T7_KIND   ||
                CMakePreset:   "track7-gcc-ninja",                                                                   // | || [B.1] T7_CMK    ||
                CargoManifest: "validator/omnicheck/Cargo.toml",                                                     // | || [B.1] T7_CRG    ||
                GoModule:      "infra/omni",                                                                         // | || [B.1] T7_GO     ||
            },                                                                                                       // | || [B.1] TRK7_E    ||
        },                                                                                                           // | || [B.1] END_TRK   ||
        CMakePresets: []CMakePreset{                                                                                 // | || [B.1] DEF_CP    ||
            {                                                                                                        // | || [B.1] CP0_B     ||
                Name:        "track0-gcc-ninja",                                                                     // | || [B.1] CP0_NM    ||
                Track:       "t0",                                                                                   // | || [B.1] CP0_TRK   ||
                Generator:   "Ninja",                                                                                // | || [B.1] CP0_GEN   ||
                BuildDir:    "target/cmake_track0",                                                                  // | || [B.1] CP0_BD    ||
                CCompiler:   "gcc",                                                                                  // | || [B.1] CP0_CC    ||
                CXXCompiler: "g++",                                                                                  // | || [B.1] CP0_CXX   ||
                BuildType:   "Debug",                                                                                // | || [B.1] CP0_TY    ||
                UseAlias:    true,                                                                                   // | || [B.1] CP0_AL    ||
            },                                                                                                       // | || [B.1] CP0_E     ||
            {                                                                                                        // | || [B.1] CP1_B     ||
                Name:        "track0-clang-ninja",                                                                   // | || [B.1] CP1_NM    ||
                Track:       "t0",                                                                                   // | || [B.1] CP1_TRK   ||
                Generator:   "Ninja",                                                                                // | || [B.1] CP1_GEN   ||
                BuildDir:    "target/cmake_track0_clang",                                                            // | || [B.1] CP1_BD    ||
                CCompiler:   "clang",                                                                                // | || [B.1] CP1_CC    ||
                CXXCompiler: "clang++",                                                                              // | || [B.1] CP1_CXX   ||
                BuildType:   "Debug",                                                                                // | || [B.1] CP1_TY    ||
                UseAlias:    true,                                                                                   // | || [B.1] CP1_AL    ||
            },                                                                                                       // | || [B.1] CP1_E     ||
            {                                                                                                        // | || [B.1] CP2_B     ||
                Name:        "track0-gcc-ninja-release",                                                             // | || [B.1] CP2_NM    ||
                Track:       "t0",                                                                                   // | || [B.1] CP2_TRK   ||
                Generator:   "Ninja",                                                                                // | || [B.1] CP2_GEN   ||
                BuildDir:    "target/cmake_track0_release",                                                          // | || [B.1] CP2_BD    ||
                CCompiler:   "gcc",                                                                                  // | || [B.1] CP2_CC    ||
                CXXCompiler: "g++",                                                                                  // | || [B.1] CP2_CXX   ||
                BuildType:   "Release",                                                                              // | || [B.1] CP2_TY    ||
                UseAlias:    true,                                                                                   // | || [B.1] CP2_AL    ||
            },                                                                                                       // | || [B.1] CP2_E     ||
            {                                                                                                        // | || [B.1] CP3_B     ||
                Name:        "track0-clang-ninja-release",                                                           // | || [B.1] CP3_NM    ||
                Track:       "t0",                                                                                   // | || [B.1] CP3_TRK   ||
                Generator:   "Ninja",                                                                                // | || [B.1] CP3_GEN   ||
                BuildDir:    "target/cmake_track0_clang_release",                                                    // | || [B.1] CP3_BD    ||
                CCompiler:   "clang",                                                                                // | || [B.1] CP3_CC    ||
                CXXCompiler: "clang++",                                                                              // | || [B.1] CP3_CXX   ||
                BuildType:   "Release",                                                                              // | || [B.1] CP3_TY    ||
                UseAlias:    true,                                                                                   // | || [B.1] CP3_AL    ||
            },                                                                                                       // | || [B.1] CP3_E     ||
            {                                                                                                        // | || [B.1] CP4_B     ||
                Name:        "track7-gcc-ninja",                                                                     // | || [B.1] CP4_NM    ||
                Track:       "t7",                                                                                   // | || [B.1] CP4_TRK   ||
                Generator:   "Ninja",                                                                                // | || [B.1] CP4_GEN   ||
                BuildDir:    "target/cmake_track7",                                                                  // | || [B.1] CP4_BD    ||
                CCompiler:   "gcc",                                                                                  // | || [B.1] CP4_CC    ||
                CXXCompiler: "g++",                                                                                  // | || [B.1] CP4_CXX   ||
                BuildType:   "Debug",                                                                                // | || [B.1] CP4_TY    ||
                UseAlias:    true,                                                                                   // | || [B.1] CP4_AL    ||
            },                                                                                                       // | || [B.1] CP4_E     ||
            {                                                                                                        // | || [B.1] CP5_B     ||
                Name:        "track7-clang-ninja",                                                                   // | || [B.1] CP5_NM    ||
                Track:       "t7",                                                                                   // | || [B.1] CP5_TRK   ||
                Generator:   "Ninja",                                                                                // | || [B.1] CP5_GEN   ||
                BuildDir:    "target/cmake_track7_clang",                                                            // | || [B.1] CP5_BD    ||
                CCompiler:   "clang",                                                                                // | || [B.1] CP5_CC    ||
                CXXCompiler: "clang++",                                                                              // | || [B.1] CP5_CXX   ||
                BuildType:   "Debug",                                                                                // | || [B.1] CP5_TY    ||
                UseAlias:    true,                                                                                   // | || [B.1] CP5_AL    ||
            },                                                                                                       // | || [B.1] CP5_E     ||
            {                                                                                                        // | || [B.1] CP6_B     ||
                Name:        "track7-gcc-ninja-release",                                                             // | || [B.1] CP6_NM    ||
                Track:       "t7",                                                                                   // | || [B.1] CP6_TRK   ||
                Generator:   "Ninja",                                                                                // | || [B.1] CP6_GEN   ||
                BuildDir:    "target/cmake_track7_release",                                                          // | || [B.1] CP6_BD    ||
                CCompiler:   "gcc",                                                                                  // | || [B.1] CP6_CC    ||
                CXXCompiler: "g++",                                                                                  // | || [B.1] CP6_CXX   ||
                BuildType:   "Release",                                                                              // | || [B.1] CP6_TY    ||
                UseAlias:    true,                                                                                   // | || [B.1] CP6_AL    ||
            },                                                                                                       // | || [B.1] CP6_E     ||
        },                                                                                                           // | || [B.1] END_CP    ||
    }                                                                                                                // | || [B.1] RET_END   ||
}                                                                                                                    // | || [B.1] DEF_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Quote-Aware Option A TOML Line Stripper & Manifest Parser | Z=0 PARSER ]--------------------+ || [B.2] PARSER    ||
// || | DOC: WHAT - Strips Option A `# | || ... ||` gutters outside quotes and parses `[workspace]`, `[[tracks]]`, CMake| || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Avoids third-party TOML libraries while honoring `omniscaffold_bin` & `omniscaffold_tool_bin` keys. | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Single linear `bufio.Scanner` pass returning `ErrMalformedTOML` or `ErrPresetEmptySpec` on errors.  | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Comment Stripper, Scalar Unquoter & Manifest KV Dispatch ([MIN/REQ]) ]----------------------------- | || [B.2.1] PARSE   ||
func stripTOMLComment(line string) string {                                                                          // | || [B.2] FN_STRP   ||
    inDouble := false                                                                                                // | || [B.2] FLG_DBL   ||
    inSingle := false                                                                                                // | || [B.2] FLG_SGL   ||
    escaped := false                                                                                                 // | || [B.2] FLG_ESC   ||
    for i := 0; i < len(line); i++ {                                                                                 // | || [B.2] LP_BYTE   ||
        ch := line[i]                                                                                                // | || [B.2] CUR_CH    ||
        if escaped {                                                                                                 // | || [B.2] IF_ESC    ||
            escaped = false                                                                                          // | || [B.2] CLR_ESC   ||
            continue                                                                                                 // | || [B.2] CONT_ESC  ||
        }                                                                                                            // | || [B.2] END_ESC   ||
        if inDouble {                                                                                                // | || [B.2] IN_DBL    ||
            if ch == '\\' {                                                                                          // | || [B.2] CHK_BSL   ||
                escaped = true                                                                                       // | || [B.2] SET_ESC   ||
            } else if ch == '"' {                                                                                    // | || [B.2] CHK_Q     ||
                inDouble = false                                                                                     // | || [B.2] CLR_DBL   ||
            }                                                                                                        // | || [B.2] END_Q     ||
            continue                                                                                                 // | || [B.2] CONT_DBL  ||
        }                                                                                                            // | || [B.2] END_DBL   ||
        if inSingle {                                                                                                // | || [B.2] IN_SGL    ||
            if ch == '\'' {                                                                                          // | || [B.2] CHK_SQ    ||
                inSingle = false                                                                                     // | || [B.2] CLR_SGL   ||
            }                                                                                                        // | || [B.2] END_SQ    ||
            continue                                                                                                 // | || [B.2] CONT_SGL  ||
        }                                                                                                            // | || [B.2] END_SGL   ||
        switch ch {                                                                                                  // | || [B.2] SW_CH     ||
        case '"':                                                                                                    // | || [B.2] CASE_DBL  ||
            inDouble = true                                                                                          // | || [B.2] SET_DBL   ||
        case '\'':                                                                                                   // | || [B.2] CASE_SGL  ||
            inSingle = true                                                                                          // | || [B.2] SET_SGL   ||
        case '#':                                                                                                    // | || [B.2] CASE_HSH  ||
            return strings.TrimSpace(line[:i])                                                                       // | || [B.2] CUT_HSH   ||
        }                                                                                                            // | || [B.2] END_SW    ||
    }                                                                                                                // | || [B.2] END_LP    ||
    return strings.TrimSpace(line)                                                                                   // | || [B.2] RET_TRM   ||
}                                                                                                                    // | || [B.2] STRP_END  ||
                                                                                                                     // | || [B.2] SP_B2A    ||
func unquoteTOMLScalar(raw string) (string, error) {                                                                 // | || [B.2] FN_UNQ    ||
    s := strings.TrimSpace(raw)                                                                                      // | || [B.2] TRM_RAW   ||
    if len(s) >= 2 && s[0] == '"' && s[len(s)-1] == '"' {                                                            // | || [B.2] DBL_QUO   ||
        return strconv.Unquote(s)                                                                                    // | || [B.2] RET_UNQ   ||
    }                                                                                                                // | || [B.2] END_DBL   ||
    if len(s) >= 2 && s[0] == '\'' && s[len(s)-1] == '\'' {                                                          // | || [B.2] SGL_QUO   ||
        return s[1 : len(s)-1], nil                                                                                  // | || [B.2] RET_SGL   ||
    }                                                                                                                // | || [B.2] END_SGL   ||
    return s, nil                                                                                                    // | || [B.2] RET_RAW   ||
}                                                                                                                    // | || [B.2] UNQ_END   ||
                                                                                                                     // | || [B.2] SP_B2B    ||
func applyWorkspaceKV(ws *WorkspacePaths, key, val string) {                                                         // | || [B.2] FN_WSKV   ||
    switch key {                                                                                                     // | || [B.2] SW_WS     ||
    case "target_dir":                                                                                               // | || [B.2] K_TGT     ||
        ws.TargetDir = val                                                                                           // | || [B.2] S_TGT     ||
    case "aliases_dir":                                                                                              // | || [B.2] K_AL      ||
        ws.AliasesDir = val                                                                                          // | || [B.2] S_AL      ||
    case "release_bin_dir":                                                                                          // | || [B.2] K_BIN     ||
        ws.ReleaseBinDir = val                                                                                       // | || [B.2] S_BIN     ||
    case "omnicheck_bin":                                                                                            // | || [B.2] K_CHK     ||
        ws.OmnicheckBin = val                                                                                        // | || [B.2] S_CHK     ||
    case "omnitool_bin":                                                                                             // | || [B.2] K_TOOL    ||
        ws.OmnitoolBin = val                                                                                         // | || [B.2] S_TOOL    ||
    case "omniscaffold_bin":                                                                                         // | || [B.2] K_SCF     ||
        ws.OmniscaffoldBin = val                                                                                     // | || [B.2] S_SCF     ||
    case "omniscaffold_tool_bin":                                                                                    // | || [B.2] K_SCFT    ||
        ws.OmniscaffoldToolBin = val                                                                                 // | || [B.2] S_SCFT    ||
    case "omni_bin":                                                                                                 // | || [B.2] K_OMNI    ||
        ws.OmniBin = val                                                                                             // | || [B.2] S_OMNI    ||
    }                                                                                                                // | || [B.2] END_SW    ||
}                                                                                                                    // | || [B.2] WSKV_END  ||
                                                                                                                     // | || [B.2] SP_B2C    ||
func applyTrackKV(ts *TrackSpec, key, val string) error {                                                            // | || [B.2] FN_TRKV   ||
    switch key {                                                                                                     // | || [B.2] SW_TRK    ||
    case "id":                                                                                                       // | || [B.2] TK_ID     ||
        ts.ID = val                                                                                                  // | || [B.2] ST_ID     ||
    case "alias":                                                                                                    // | || [B.2] TK_AL     ||
        ts.Alias = val                                                                                               // | || [B.2] ST_AL     ||
    case "track_number":                                                                                             // | || [B.2] TK_NUM    ||
        n, err := strconv.Atoi(val)                                                                                  // | || [B.2] ATOI_TN   ||
        if err != nil {                                                                                              // | || [B.2] CHK_TNE   ||
            return err                                                                                               // | || [B.2] RET_TNE   ||
        }                                                                                                            // | || [B.2] END_TNE   ||
        ts.TrackNumber = n                                                                                           // | || [B.2] ST_NUM    ||
    case "dir_prefix":                                                                                               // | || [B.2] TK_PRE    ||
        ts.DirPrefix = val                                                                                           // | || [B.2] ST_PRE    ||
    case "kind":                                                                                                     // | || [B.2] TK_KND    ||
        ts.Kind = val                                                                                                // | || [B.2] ST_KND    ||
    case "cmake_preset":                                                                                             // | || [B.2] TK_CMK    ||
        ts.CMakePreset = val                                                                                         // | || [B.2] ST_CMK    ||
    case "cargo_manifest":                                                                                           // | || [B.2] TK_CRG    ||
        ts.CargoManifest = val                                                                                       // | || [B.2] ST_CRG    ||
    case "go_module":                                                                                                // | || [B.2] TK_GO     ||
        ts.GoModule = val                                                                                            // | || [B.2] ST_GO     ||
    }                                                                                                                // | || [B.2] END_SW    ||
    return nil                                                                                                       // | || [B.2] TRKV_OK   ||
}                                                                                                                    // | || [B.2] TRKV_END  ||
                                                                                                                     // | || [B.2] SP_B2D    ||
func applyCMakeKV(cp *CMakePreset, key, val string) error {                                                          // | || [B.2] FN_CMKV   ||
    switch key {                                                                                                     // | || [B.2] SW_CP     ||
    case "name":                                                                                                     // | || [B.2] CK_NM     ||
        cp.Name = val                                                                                                // | || [B.2] SC_NM     ||
    case "track":                                                                                                    // | || [B.2] CK_TRK    ||
        cp.Track = val                                                                                               // | || [B.2] SC_TRK    ||
    case "generator":                                                                                                // | || [B.2] CK_GEN    ||
        cp.Generator = val                                                                                           // | || [B.2] SC_GEN    ||
    case "build_dir":                                                                                                // | || [B.2] CK_BD     ||
        cp.BuildDir = val                                                                                            // | || [B.2] SC_BD     ||
    case "c_compiler":                                                                                               // | || [B.2] CK_CC     ||
        cp.CCompiler = val                                                                                           // | || [B.2] SC_CC     ||
    case "cxx_compiler":                                                                                             // | || [B.2] CK_CXX    ||
        cp.CXXCompiler = val                                                                                         // | || [B.2] SC_CXX    ||
    case "build_type":                                                                                               // | || [B.2] CK_TY     ||
        cp.BuildType = val                                                                                           // | || [B.2] SC_TY     ||
    case "use_alias":                                                                                                // | || [B.2] CK_AL     ||
        b, err := strconv.ParseBool(val)                                                                             // | || [B.2] PAR_AL    ||
        if err != nil {                                                                                              // | || [B.2] CHK_BE    ||
            return err                                                                                               // | || [B.2] RET_BE    ||
        }                                                                                                            // | || [B.2] END_BE    ||
        cp.UseAlias = b                                                                                              // | || [B.2] SC_AL     ||
    }                                                                                                                // | || [B.2] END_SW    ||
    return nil                                                                                                       // | || [B.2] CMKV_OK   ||
}                                                                                                                    // | || [B.2] CMKV_END  ||
                                                                                                                     // | || [B.2] SP_B2E    ||
// ParseTOMLManifest parses Option A `presets.toml` bytes without external crates or regexes.                        // | || [B.2] DOC_PTM   ||
func ParseTOMLManifest(data []byte) (Manifest, error) {                                                              // | || [B.2] FN_PTM    ||
    out := Manifest{Workspace: DefaultManifest().Workspace}                                                          // | || [B.2] INIT_M    ||
    sec := ""                                                                                                        // | || [B.2] CUR_SEC   ||
    scanner := bufio.NewScanner(strings.NewReader(string(data)))                                                     // | || [B.2] NEW_SCN   ||
    lineNo := 0                                                                                                      // | || [B.2] LNO_CTR   ||
    for scanner.Scan() {                                                                                             // | || [B.2] SCAN_LP   ||
        lineNo++                                                                                                     // | || [B.2] INC_LNO   ||
        clean := stripTOMLComment(scanner.Text())                                                                    // | || [B.2] STRP_LN   ||
        if clean == "" {                                                                                             // | || [B.2] SKIP_EMP  ||
            continue                                                                                                 // | || [B.2] CONT_EMP  ||
        }                                                                                                            // | || [B.2] END_EMP   ||
        if strings.HasPrefix(clean, "[[") && strings.HasSuffix(clean, "]]") {                                        // | || [B.2] ARR_HDR   ||
            sec = "[[" + strings.TrimSpace(clean[2:len(clean)-2]) + "]]"                                             // | || [B.2] SET_ASEC  ||
            if sec == "[[tracks]]" {                                                                                 // | || [B.2] PUSH_TRK  ||
                out.Tracks = append(out.Tracks, TrackSpec{})                                                         // | || [B.2] APP_TRK   ||
            } else if sec == "[[cmake_presets]]" {                                                                   // | || [B.2] PUSH_CP   ||
                out.CMakePresets = append(out.CMakePresets, CMakePreset{})                                           // | || [B.2] APP_CP    ||
            }                                                                                                        // | || [B.2] END_PUSH  ||
            continue                                                                                                 // | || [B.2] CONT_ARR  ||
        }                                                                                                            // | || [B.2] END_ARR   ||
        if strings.HasPrefix(clean, "[") && strings.HasSuffix(clean, "]") {                                          // | || [B.2] TBL_HDR   ||
            sec = strings.TrimSpace(clean[1 : len(clean)-1])                                                         // | || [B.2] SET_SEC   ||
            continue                                                                                                 // | || [B.2] CONT_TBL  ||
        }                                                                                                            // | || [B.2] END_TBL   ||
        if strings.HasPrefix(clean, "[") {                                                                           // | || [B.2] BAD_HDR   ||
            return Manifest{}, fmt.Errorf("%w: line %d unclosed header", ErrMalformedTOML, lineNo)                   // | || [B.2] ERR_HDR   ||
        }                                                                                                            // | || [B.2] END_BADH  ||
        eq := strings.IndexByte(clean, '=')                                                                          // | || [B.2] FIND_EQ   ||
        if eq <= 0 {                                                                                                 // | || [B.2] BAD_KV    ||
            return Manifest{}, fmt.Errorf(                                                                           // | || [B.2] ERR_KV    ||
                "%w: line %d expected key = value", ErrMalformedTOML, lineNo)                                        // | || [B.2] ERR_KV2   ||
        }                                                                                                            // | || [B.2] END_BADK  ||
        key := strings.TrimSpace(clean[:eq])                                                                         // | || [B.2] EXT_KEY   ||
        val, err := unquoteTOMLScalar(clean[eq+1:])                                                                  // | || [B.2] EXT_VAL   ||
        if err != nil {                                                                                              // | || [B.2] CHK_VE    ||
            return Manifest{}, fmt.Errorf(                                                                           // | || [B.2] ERR_VE    ||
                "%w: line %d invalid literal: %v", ErrMalformedTOML, lineNo, err)                                    // | || [B.2] ERR_VE2   ||
        }                                                                                                            // | || [B.2] END_VE    ||
        switch sec {                                                                                                 // | || [B.2] SW_SEC    ||
        case "workspace":                                                                                            // | || [B.2] SEC_WS    ||
            applyWorkspaceKV(&out.Workspace, key, val)                                                               // | || [B.2] APP_WS    ||
        case "[[tracks]]":                                                                                           // | || [B.2] SEC_TRK   ||
            idx := len(out.Tracks) - 1                                                                               // | || [B.2] IDX_TRK   ||
            if err := applyTrackKV(&out.Tracks[idx], key, val); err != nil {                                         // | || [B.2] APP_TK    ||
                return Manifest{}, fmt.Errorf("%w: line %d %v", ErrMalformedTOML, lineNo, err)                       // | || [B.2] ERR_TK    ||
            }                                                                                                        // | || [B.2] END_TK    ||
        case "[[cmake_presets]]":                                                                                    // | || [B.2] SEC_CP    ||
            idx := len(out.CMakePresets) - 1                                                                         // | || [B.2] IDX_CP    ||
            if err := applyCMakeKV(&out.CMakePresets[idx], key, val); err != nil {                                   // | || [B.2] APP_CPV   ||
                return Manifest{}, fmt.Errorf("%w: line %d %v", ErrMalformedTOML, lineNo, err)                       // | || [B.2] ERR_CPV   ||
            }                                                                                                        // | || [B.2] END_CPV   ||
        }                                                                                                            // | || [B.2] END_SWS   ||
    }                                                                                                                // | || [B.2] SCAN_END  ||
    if err := scanner.Err(); err != nil {                                                                            // | || [B.2] SCN_ERR   ||
        return Manifest{}, err                                                                                       // | || [B.2] RET_SERR  ||
    }                                                                                                                // | || [B.2] END_SCNE  ||
    if len(out.Tracks) == 0 {                                                                                        // | || [B.2] CHK_TRKS  ||
        return Manifest{}, ErrPresetEmptySpec                                                                        // | || [B.2] RET_NO_T  ||
    }                                                                                                                // | || [B.2] END_NT    ||
    return out, nil                                                                                                  // | || [B.2] PTM_OK    ||
}                                                                                                                    // | || [B.2] PTM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: <Triangle> Disk Loader & Track/CMakePreset Resolvers | Z=0 LOOKUP ]------------------------------------+ || [B.3] LOOKUPS   ||
// || | DOC: WHAT - Loads `presets.toml` from disk and resolves Track aliases (`t0`, `track0`, `0`) & CMake presets.    | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Normalizes user queries case-insensitively so CLI callers can address Tracks and Ninja lanes cleanly| || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Wraps `os.ReadFile` -> `ParseTOMLManifest` and scans `Tracks` / `CMakePresets` slices cleanly.      | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Disk Loader & Case-Insensitive Resolvers ([MIN/REQ]) ]--------------------------------------------- | || [B.3.1] LOOKUP  ||
// LoadPresets reads and parses `presets.toml` from path cleanly.                                                    // | || [B.3] DOC_LD    ||
func LoadPresets(path string) (Manifest, error) {                                                                    // | || [B.3] FN_LD     ||
    raw, err := os.ReadFile(path)                                                                                    // | || [B.3] RD_FILE   ||
    if err != nil {                                                                                                  // | || [B.3] CHK_RD    ||
        return Manifest{}, err                                                                                       // | || [B.3] RET_RDE   ||
    }                                                                                                                // | || [B.3] END_RD    ||
    return ParseTOMLManifest(raw)                                                                                    // | || [B.3] PAR_FILE  ||
}                                                                                                                    // | || [B.3] LD_END    ||
                                                                                                                     // | || [B.3] SP_B3A    ||
// ResolveTrack matches `"t0"`, `"track0"`, `"0"`, `"t7"`, etc. against manifest Tracks.                             // | || [B.3] DOC_RT    ||
func ResolveTrack(m Manifest, query string) (TrackSpec, bool) {                                                      // | || [B.3] FN_RT     ||
    q := strings.ToLower(strings.TrimSpace(query))                                                                   // | || [B.3] NORM_Q    ||
    for _, ts := range m.Tracks {                                                                                    // | || [B.3] LOOP_TS   ||
        numStr := strconv.Itoa(ts.TrackNumber)                                                                       // | || [B.3] NUM_S     ||
        if q == strings.ToLower(ts.ID) || q == strings.ToLower(ts.Alias) || q == numStr {                            // | || [B.3] MATCH_Q   ||
            return ts, true                                                                                          // | || [B.3] HIT_TS    ||
        }                                                                                                            // | || [B.3] END_MTCH  ||
    }                                                                                                                // | || [B.3] END_LPTS  ||
    return TrackSpec{}, false                                                                                        // | || [B.3] MISS_TS   ||
}                                                                                                                    // | || [B.3] RT_END    ||
                                                                                                                     // | || [B.3] SP_B3B    ||
// ResolveCMakePreset locates a named CMake build preset in manifest.                                                // | || [B.3] DOC_RC    ||
func ResolveCMakePreset(m Manifest, name string) (CMakePreset, bool) {                                               // | || [B.3] FN_RC     ||
    want := strings.ToLower(strings.TrimSpace(name))                                                                 // | || [B.3] NORM_NM   ||
    for _, cp := range m.CMakePresets {                                                                              // | || [B.3] LOOP_CP   ||
        if strings.ToLower(cp.Name) == want {                                                                        // | || [B.3] HIT_CP    ||
            return cp, true                                                                                          // | || [B.3] RET_CP    ||
        }                                                                                                            // | || [B.3] END_HCP   ||
    }                                                                                                                // | || [B.3] END_LPCP  ||
    return CMakePreset{}, false                                                                                      // | || [B.3] MISS_CP   ||
}                                                                                                                    // | || [B.3] RC_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] Z=-1 BOX  ||
// ||   : For Everyday Builders: Parses `presets.toml` cleanly without downloading external YAML or TOML libraries.     : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Strips `# | || ... ||` comments strictly outside quotes and populates Track 0/7  : || [B.4] INTERMED  ||
// ||   :   specs plus `omnicheck`, `omniscaffold`, and `omni` binary paths with safe offline fallback defaults.        : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep `go_body.pkg` Option A TOML parser (`CGO_ENABLED=0`, 0 regex)  : || [B.4] ENGINE    ||
// ||   :   yielding cleanly to Block 4 round-trip preflight and fault-inversion assertions.                            : || [B.4] ENGINE+   ||
// ||   : @body_contract class=go_body.pkg | archetype=operational | cgo=false | zero_deps=true | no_leak=true          : || [B.4] CONTRACT  ||
// ||   : @body_contract+ audience=tri | schema_tier=standard | subsections=3                                           : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Presets DAR Bench       | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | A.1 Always | A.2 Never | A.3 Assert | A.4 Emerge+DAR | A.5 Proof | A.6 WHY             || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Presets Cell Bench (class=go_audit.pkg | A.0->A.1..A.6) | Z=0 BENCH ]-----------------------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Always Pass  : `VerifyPresetsCalipers()` checks Rev 5, trit/bit ladder & MIN..MAX bounds.    | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] Never Fail   : `PresetsBoundsProbe()` rejects out-of-corridor values cleanly to ROLLBACK.    | || [A.0] ITEM_2    ||
// || | - [A.3] [ASSERT]   Assertions   : `PreflightPresets()` parses nominal, `omniscaffold` & malformed TOML inputs.  | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   Triad & DAR  : `PresetsTriadGate()` + `DAR_MAP 1..4` recovery coordinates.                   | || [A.0] ITEM_4    ||
// || | - [A.5] [PROOF]    Proof Sheet  : Synthesized VALID / SOUND proof record handed across Audit --> Closing.       | || [A.0] ITEM_5    ||
// || | - [A.6] [WHY]      Contract     : Tri-Audience WHY & `@audit_contract` (`class=go_audit.pkg`, `no_leak=true`).  | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (O.3..O.4 Caliper Verification) | Z=0 ALWAYS_PASS ]-------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Checks Rev 5, bit/trit symmetry, and MIN..IDEAL..MAX buffer corridor constants.                     | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures preset parser pins stay aligned with sibling `workspace` and `runner` packages.             | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluates pure arithmetic invariants inside `VerifyPresetsCalipers()` with zero I/O.                | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Immutable Geometry & Corridor Caliper Check (`VerifyPresetsCalipers`) ]---------------------------- | || [A.1.1] CALIPER ||
// VerifyPresetsCalipers checks immutable O.3..O.4 revision, bit/trit symmetry, and bounds.                          // | || [A.1] DOC_CAL   ||
func VerifyPresetsCalipers() bool {                                                                                  // | || [A.1] FN_CAL    ||
    return PresetsInterfaceRev == 5 &&                                                                               // | || [A.1] REV_PIN   ||
        (PresetsWordMinBits/2) == PresetsTritMinLanes &&                                                             // | || [A.1] LAD_MIN   ||
        (PresetsTritMaxLanes*2) == PresetsWordMaxBits &&                                                             // | || [A.1] LAD_MAX   ||
        PresetsFallbackMinCap > 0 &&                                                                                 // | || [A.1] ENV_NZ    ||
        PresetsFallbackMinCap <= PresetsIdealCap &&                                                                  // | || [A.1] ENV_MID   ||
        PresetsIdealCap <= PresetsMaxCap &&                                                                          // | || [A.1] ENV_HI    ||
        PresetsBufferCap >= PresetsFallbackMinCap &&                                                                 // | || [A.1] CORR_MIN  ||
        PresetsBufferCap <= PresetsMaxCap                                                                          // ==| || [A.1] CORR_PIN  ||
}                                                                                                                    // | || [A.1] CAL_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Corridor Bounds Trap) | Z=0 NEVER_FAIL ]----------------------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Verifies caller capacity lies inside `[PresetsFallbackMinCap ..= PresetsMaxCap]`.                   | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Rejects out-of-corridor values cleanly with `StatusRollback` before manifest parsing runs.          | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Evaluates pure range bounds inside `PresetsBoundsProbe()`.                                          | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Corridor Bounds Trap Verification (`PresetsBoundsProbe`) ]----------------------------------------- | || [A.2.1] BOUNDS  ||
// PresetsBoundsProbe checks caller capacity inside [PresetsFallbackMinCap ..= PresetsMaxCap].                       // | || [A.2] DOC_BP    ||
func PresetsBoundsProbe(capVal uint32) StatusCode {                                                                  // | || [A.2] FN_BP     ||
    if capVal < PresetsFallbackMinCap || capVal > PresetsMaxCap {                                                    // | || [A.2] CORR_CHK  ||
        return StatusRollback                                                                                        // | || [A.2] CORR_ERR  ||
    }                                                                                                                // | || [A.2] CORR_END  ||
    return StatusProceed                                                                                             // | || [A.2] CORR_OK   ||
}                                                                                                                    // | || [A.2] BP_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Live Assertions (TOML Round-Trip & Fault Inversion) | Z=0 ASSERTIONS ]------------+ || [A.3] ASSERT    ||
// || | DOC: WHAT - Runs in-memory TOML parser round-trips (`omniscaffold_bin`, tracks, CMake) & malformed TOML traps.  | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Proves quote-aware comment stripping & error paths hold before `LoadValidatedManifest()` reads disk.| || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Exercises `ParseTOMLManifest`, `ResolveTrack`, `ResolveCMakePreset` & malformed headers in memory.  | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Composite Non-Destructive Preflight Assertion (`PreflightPresets`) ]------------------------------- | ||[A.3.1] PREFLIGHT||
// PreflightPresets executes O(1) in-memory TOML parser checks and fault-inversion assertions.                       // | || [A.3] DOC_PF    ||
func PreflightPresets() error {                                                                                      // | || [A.3] FN_PF     ||
    if !VerifyPresetsCalipers() {                                                                                    // | || [A.3] CAL_CHK   ||
        return errors.New("presets preflight failed: static caliper bounds drifted")                                 // | || [A.3] CAL_ERR   ||
    }                                                                                                                // | || [A.3] CAL_END   ||
    def := DefaultManifest()                                                                                         // | || [A.3] DEF_CHK   ||
    if def.Workspace.OmniscaffoldBin == "" || def.Workspace.OmniscaffoldToolBin == "" {                              // | || [A.3] CHK_OSB   ||
        return errors.New("presets preflight failed: default omniscaffold bin paths empty")                          // | || [A.3] ERR_OSB   ||
    }                                                                                                                // | || [A.3] END_OSB   ||
    sample := "[workspace]\ntarget_dir = \"target\" # | rail\n" +                                                    // | || [A.3] FIX_1     ||
        "omniscaffold_bin = \"target/release/omniscaffold\"\n" +                                                     // | || [A.3] FIX_1B    ||
        "[[tracks]]\nid = \"t0\"\nalias = \"track0\"\ntrack_number = 0\n" +                                          // | || [A.3] FIX_2     ||
        "[[cmake_presets]]\nname = \"track0-gcc-ninja\"\ntrack = \"t0\"\nuse_alias = true\n"                         // | || [A.3] FIX_3     ||
    m, err := ParseTOMLManifest([]byte(sample))                                                                      // | || [A.3] PAR_OK    ||
    if err != nil {                                                                                                  // | || [A.3] CHK_OK    ||
        return err                                                                                                   // | || [A.3] RET_ERR   ||
    }                                                                                                                // | || [A.3] END_OK    ||
    if m.Workspace.OmniscaffoldBin != "target/release/omniscaffold" {                                                // | || [A.3] CHK_POS   ||
        return errors.New("presets preflight failed: omniscaffold_bin parse drifted")                                // | || [A.3] ERR_POS   ||
    }                                                                                                                // | || [A.3] END_POS   ||
    if _, ok := ResolveTrack(m, "track0"); !ok {                                                                     // | || [A.3] CHK_RT    ||
        return errors.New("presets preflight failed: ResolveTrack miss")                                             // | || [A.3] ERR_RT    ||
    }                                                                                                                // | || [A.3] END_RT    ||
    if _, ok := ResolveCMakePreset(m, "track0-gcc-ninja"); !ok {                                                     // | || [A.3] CHK_CP    ||
        return errors.New("presets preflight failed: ResolveCMakePreset miss")                                       // | || [A.3] ERR_CP    ||
    }                                                                                                                // | || [A.3] END_CP    ||
    if _, err := ParseTOMLManifest([]byte("[unclosed")); err == nil {                                                // | || [A.3] CHK_BAD   ||
        return errors.New("presets preflight failed: malformed TOML escaped")                                        // | || [A.3] ERR_BAD   ||
    }                                                                                                                // | || [A.3] END_BAD   ||
    return nil                                                                                                     // ==| || [A.3] PF_OK     ||
}                                                                                                                    // | || [A.3] PF_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Signal Triad, T4 Interlock & DAR_MAP | Z=0 EMERGENCE ]----------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Runs `PresetsTriadGate()` (Catch/Throw/Tripwire +1/0/-1/NULL) & maps `DAR_MAP 1..4` coordinates.    | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`StatusHalt`) on preflight drift before Block 5 `LoadValidatedManifest` reads disk.   | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Evaluates `PreflightPresets()` (HALT), corridor bounds (ROLLBACK), MIN cap (AWAIT), else PROCEED.   | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Quad-State Signal Triad Gate (`PresetsTriadGate`) ]------------------------------------------------ | || [A.4.1] TRIAD_FN||
// PresetsTriadGate evaluates preflight tripwires and corridor bounds before Block 5 loading.                        // | || [A.4] DOC_TG    ||
func PresetsTriadGate(capVal uint32) StatusCode {                                                                    // | || [A.4] FN_TG     ||
    if PreflightPresets() != nil {                                                                                   // | || [A.4] GATE_WIRE ||
        return StatusHalt                                                                                            // | || [A.4] RET_HALT  ||
    }                                                                                                                // | || [A.4] END_WIRE  ||
    if PresetsBoundsProbe(capVal) != StatusProceed {                                                                 // | || [A.4] THROW_CHK ||
        return StatusRollback                                                                                        // | || [A.4] RET_RBK   ||
    }                                                                                                                // | || [A.4] END_THW   ||
    if capVal == PresetsFallbackMinCap {                                                                             // | || [A.4] AWAIT_CHK ||
        return StatusAwait                                                                                           // | || [A.4] RET_AWAIT ||
    }                                                                                                                // | || [A.4] END_AW    ||
    return StatusProceed                                                                                           // ==| || [A.4] RET_PRO   ||
}                                                                                                                    // | || [A.4] TG_END    ||
// || | ---[ A.4.2: DAR Fault-Localization Table (DAR_MAP 1..4) ]------------------------------------------------------ | || [A.4.2] DAR_MAP ||
// || | DAR_MAP 1: sec=A.1 -> target=presets_calipers | fix=restore O.3..O.4 Rev 5, bit/trit ladder & corridor pins     | || [A.4.2] DAR_1   ||
// || | DAR_MAP 2: sec=A.2 -> target=presets_bounds | fix=pass capacity inside [PresetsFallbackMinCap ..= PresetsMaxCap]| || [A.4.2] DAR_2   ||
// || | DAR_MAP 3: sec=A.3 -> target=toml_parser | fix=repair B.1 DefaultManifest & B.2 quote-aware Option A parser     | || [A.4.2] DAR_3   ||
// || | DAR_MAP 4: sec=A.4 -> target=presets_triad | fix=verify PresetsTriadGate fails closed on preflight drift        | || [A.4.2] DAR_4   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Proof Sheet Synthesis (Live VALID / SOUND -> AUDIT --> CLOSING) | Z=0 PROOF_SHEET ]------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes `A.1..A.4` presets parser verdicts into a unified Block 4 Proof Sheet.                  | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Anchors Block 5 `PROOF_CARD` directly to audited calipers, TOML parser checks & `-race` tests.      | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Records static section states and hands control cleanly across the Audit --> Closing airlock.       | || [A.5] DOC_HOW   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Tests valid presets and broken TOML in memory before any build uses them.              : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Verifies `DefaultManifest()` (`omniscaffold` paths), quote-aware `#` stripping,  : || [A.6] INTERMED  ||
// ||   :   and malformed-TOML rejection under `go_audit.pkg` before Block 5 `LoadValidatedManifest` runs.              : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Non-destructive Go QA bench verified under 4-tier `go test -race` and   : || [A.6] ENGINE    ||
// ||   :   locked by `PresetsTriadGate()` with 4x4 coverage and explicit `DAR_MAP 1..4` localization pointers.         : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=go_audit.pkg | archetype=go_qa_bench | verify=calipers | validate=go_test_race          : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ four_sections=true | self_audit=true | signal_triad=true | t4_tripwires=true | dar_cell=true : || [A.6] CONTR_2   ||
// ||   : @audit_contract+ non_destructive=true | no_leak=true | audience=tri | schema_tier=standard                    : || [A.6] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING        | [Z:+1] CLOSE    || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | C.1 Exec+Ready | C.2 Safe-Stop | C.3 Proof Card | C.4 Commit | C.5 Witness & 3rd Key   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX & Output Map (C.0 -> C.1..C.5 | AUDIT --> CLOSING) | Z=0 PORT ]--------------------------+ || [C.0] INDEX     ||
// || | - [C.1] [PLAY]     : `LoadValidatedManifest()`, `IsPresetsReady()` & `PresetsStatus()`.                         | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT]  : 4 safe-stop T4 positions (`POS_1..POS_4`) & downstream `runner`/test consumers.            | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]   : `PROOF_CARD` binding + canonical `PresetsModuleID` identity constant.                      | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]   : Tri-Audience WHY, `@closing_contract` (`go_closing.pkg`) & 4 witness clauses.              | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS]  : Outward derived 3rd Scripture key (`Matthew 26:9`) sealed cleanly inside Sanctuary.        | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] Audited Preset Manifest Loader & Readiness Handshake | Z=0 PLAY ]-------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Publishes `LoadValidatedManifest()`, `IsPresetsReady()` & `PresetsStatus()`.                        | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Gates disk TOML parsing behind Block 4 round-trip checks with clean `DefaultManifest()` fallback.   | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Runs `PresetsTriadGate` before `LoadPresets`, degrading to offline defaults on `os.ErrNotExist`.    | || [C.1] DOC_HOW   ||
// LoadValidatedManifest passes Block 4 checks before reading path, falling back on ErrNotExist.                     // | || [C.1] DOC_EX    ||
func LoadValidatedManifest(path string) (Manifest, error) {                                                          // | || [C.1] FN_EX     ||
    st := PresetsTriadGate(PresetsIdealCap)                                                                          // | || [C.1] EX_GATE   ||
    if st != StatusProceed && st != StatusAwait {                                                                    // | || [C.1] CHK_ST    ||
        return Manifest{}, ErrMalformedTOML                                                                          // | || [C.1] RET_ERR   ||
    }                                                                                                                // | || [C.1] END_CHK   ||
    m, err := LoadPresets(path)                                                                                      // | || [C.1] CALL_LD   ||
    if errors.Is(err, os.ErrNotExist) {                                                                              // | || [C.1] CHK_MISS  ||
        return DefaultManifest(), nil                                                                                // | || [C.1] FALL_DEF  ||
    }                                                                                                                // | || [C.1] END_MISS  ||
    return m, err                                                                                                    // | || [C.1] RET_LD    ||
}                                                                                                                    // | || [C.1] EX_END    ||
// IsPresetsReady returns true when PreflightPresets() verifies all TOML invariants.                                 // | || [C.1] DOC_RDY   ||
func IsPresetsReady() bool {                                                                                         // | || [C.1] FN_RDY    ||
    return PreflightPresets() == nil                                                                                 // | || [C.1] RDY_RET   ||
}                                                                                                                    // | || [C.1] RDY_END   ||
// PresetsStatus returns "READY" or "UNAVAILABLE" for startup diagnostics.                                           // | || [C.1] DOC_STS   ||
func PresetsStatus() string {                                                                                        // | || [C.1] FN_STS    ||
    if IsPresetsReady() {                                                                                            // | || [C.1] STS_CHK   ||
        return "READY"                                                                                               // | || [C.1] STS_OK    ||
    }                                                                                                                // | || [C.1] STS_END   ||
    return "UNAVAILABLE"                                                                                             // | || [C.1] STS_BAD   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Quad-State T4 Safe-Stop Positions (+1 / 0 / -1 / NULL) | Z=0 T4_SWITCH ]---------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Defines the 4 T4 exit states and downstream consumers for `presets.go`.                             | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps manifest loading deterministic across `omnicheck`, `omniscaffold`, Tracks & Ninja presets.    | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Maps `+1`, `0`, `-1`, and `NULL` cleanly across `runner` and 4-tier Clean Water Filter suites.      | || [C.2] DOC_HOW   ||
// || | - proceed  : +1:PROCEED  ( Parsed `presets.toml` cleanly; tracks, `omniscaffold` & CMake presets resolved )     | || [C.2.1] POS_1   ||
// || | - await    : 0:AWAIT     ( Healthy MIN-cap fallback or offline `DefaultManifest()` awaiting disk manifest )     | || [C.2.1] POS_2   ||
// || | - rollback : -1:ROLLBACK ( Malformed TOML header/literal or empty `[[tracks]]` array rejected cleanly )         | || [C.2.1] POS_3   ||
// || | - halt     : NULL:HALT   ( Static caliper drift or preflight tripwire failure locks preset resolution )         | || [C.2.1] POS_4   ||
// || | - batons   : internal/runner | tests/{functional,unit,integrated} | data/presets/presets.toml                   | ||[C.2.1] CONSUMERS||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card Binding & Module Identity Seal | Z=0 SEAL ]----------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 `PROOF_SHEET` to `PROOF_CARD` and publishes `PresetsModuleID`.                        | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Provides deterministic provenance and module identity for Track 7 audits and tests.                 | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - References `A.5` proof verdict and exports constant dot-separated package ID string.                | || [C.3] DOC_HOW   ||
// || | PROOF_CARD: proof_sheet_ref=A.5 | verdict=+1:PROCEED | validity=VALID | soundness=SOUND | zero_deps=true        | || [C.3] CARD      ||
// PresetsModuleID publishes the canonical dot-separated presets package identity.                                   // | || [C.3] DOC_ID    ||
const PresetsModuleID string = "omnicode.track7.infra.omni.presets"                                                  // | || [C.3] SEAL_ID   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Tri-Audience WHY, Closing Contract & 4 Witness Clauses | Z=0 COMMIT ]-------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Locks closing commitment contract and all 4 T4 witness statements inside Block 5 Sanctuary.         | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Satisfies `closing.rs` 5/5 `+1:STANDARD` verification and binds outward behavior honestly.          | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Declares closing contract fields (`go_closing.pkg`) and `witness_proceed..witness_halt` clauses.    | || [C.4] DOC_HOW   ||
// ||   + - [ Tri-Audience WHY, @closing_contract & Witness Clauses | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - -+ || [C.4] Z=-1 BOX  ||
// ||   : For Everyday Builders: Exposes checked manifest loading and readiness status safely to `runner`.              : || [C.4] HUMAN     ||
// ||   : For Intermediate Developers: Publishes `LoadValidatedManifest`, `IsPresetsReady`, `PresetsStatus` &           : || [C.4] INTERMED  ||
// ||   :   `omniscaffold` binary defaults with quote-aware `#` comment stripping and zero external dependencies.       : || [C.4] INTERMED+ ||
// ||   : For Systems Programmers & Consumers: Pins `PresetsModuleID`, offline fallback & zero-dep `CGO_ENABLED=0` law. : || [C.4] ENGINE    ||
// ||   : @closing_contract class=go_closing.pkg | audience=tri | schema_tier=standard | archetype=go_closing           : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | t4_positions=4 | third_key=true | zero_deps=true   : || [C.4] CONTR_2   ||
// ||   : @closing_contract+ cgo=false | no_leak=true                                                                   : || [C.4] CONTR_3   ||
// ||   : witness_proceed: Valid Option A `presets.toml` resolves Tracks, CMake Ninja presets & `omniscaffold` cleanly. : || [C.4] WIT_PRO   ||
// ||   : witness_await: Missing manifest files fall back cleanly to offline `DefaultManifest()` without error.         : || [C.4] WIT_AWT   ||
// ||   : witness_rollback: Unclosed TOML headers, bad literals, or empty `[[tracks]]` fail closed cleanly.             : || [C.4] WIT_RBK   ||
// ||   : witness_halt: Broken preset calipers or parser self-audit regressions lock preflight closed upfront.          : || [C.4] WIT_HLT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// || +---[ C.5: [WITNESS] Outward 3rd Key Witness (Derived from M.7) | Z=-1 SANCTUARY ]--------------------------------+ || [C.5] THIRD_KEY ||
// || | DOC: WHAT - Carries the ALGO-02 derived 3rd Scripture key anchoring outward stewardship to Block 1 M.7.         | || [C.5] DOC_WHAT  ||
// || | DOC: WHY  - Completes the triadic witness chain (`KJV=0 + WEB=+1 -> 3rd Key`) verified by `omnicheck seal`.     | || [C.5] DOC_WHY   ||
// || | DOC: HOW  - Populated deterministically by `omnicheck seal` from Block 1 M.7 witnesses.                         | || [C.5] DOC_HOW   ||
// ||   + - [ SCRIPTURE:THIRD:KEY | DERIVED FROM BLOCK 1 M.7 WITNESSES ] - - - - - - - - - - - - - - - - - - - - - - - -+ || [C.5] Z=-1 BOX  ||
// ||   : @scripture_third_key Matthew 26:9 (open:WEB) [C99.14[--00+]]                                                  : || [C.5] THIRD_REF ||
// ||   :   "For this ointment might have been sold for much, and given to the poor."                                   : || [C.5] THIRD_TXT ||
// ||   :   Triadic origin: [C119.67[-+000]] + [C16.91[0-0-0]] -> [C99.14[--00+]]                                       : || [C.5] ANCHOR    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.5] END       ||
// +======================================================================================================================+===================+
