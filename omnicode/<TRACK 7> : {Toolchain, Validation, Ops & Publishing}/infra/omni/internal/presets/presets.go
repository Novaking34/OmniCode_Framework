// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | TRACK 7 PRESET TOML PARSER & MANIFEST (Option A 143+1 LF = 144 B Go)  | [Z:+1] OUTER HULL || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +===[ FILE:IDENTITY | TRACK 7 ZERO-DEPENDENCY WORKSPACE & CMAKE PRESET TOML PARSER (GO 1.26) ]====================+ || [Z:+1] IDENTITY ||
// ||                                                                                                                     ||                 ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | ||                 ||
// || | @file          <TRACK 7> : {Toolchain, Validation, Ops & Publishing}/infra/omni/internal/presets/presets.go     | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.2 ID    ||
// || | @id            omnicode.track7.infra.omni.presets                                                               | ||                 ||
// || | @group         track7.infra.omni                                                                                | ||                 ||
// || | @layer         Track 7 Layer 3 - Toolchain Preset Manifest & Parser                                             | ||                 ||
// || | @archetype     operational | zero_dep_go_package                                                                | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.3 VER   ||
// || | @version       0.1.3-dev                                                                                        | ||                 ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | ||                 ||
// || | @interface_rev Rev 5                                                                                            | ||                 ||
// || | @created       2026-11-27                                                                                       | ||                 ||
// || | @updated       2026-11-28                                                                                       | ||                 ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | ||                 ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS ]----------------------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 7 Autonomic Toolchain Conductor (`omni`)                                          | ||                 ||
// || | @role          Parse Option A `presets.toml` Without External Deps and Resolve Track & CMake Build Specs        | ||                 ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Target)                                           | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.5 SCALE ||
// || | @chassis       zero-deps | Go 1.26.8 stdlib-only | CGO_ENABLED=0 | static_binary                                | ||                 ||
// || | @scale         O(L) single linear pass over Option A `presets.toml` lines                                       | ||                 ||
// || | @format        go_vault_package                                                                                 | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-trit <=> Option A 143+1 LF = 144 B                                 | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=16 | IDEAL=64 | MAX=256                                                     | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain lang:go pkg:presets toml_parser:zero_dep cgo:false                              | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.6 SEAMS ||
// || | @seams         in: data/presets/presets.toml bytes | out: internal/runner + tests/unit                          | ||                 ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; 80 banner).    | ||                 ||
// || |                2. Strictly Go stdlib-only (quote-aware TOML parser strips `#` comments only outside quotes).    | ||                 ||
// || |                3. Safe offline fallback via `DefaultManifest()` if disk preset overrides are absent.            | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv 2 Corinthians 10:13                                                                            : || [KJV 0] ANCHOR  ||
// ||   :   "But we will not boast of things without our measure, but according to the measure of the rule which God    : ||                 ||
// ||   :   hath distributed to us, a measure to reach even unto you." [C119.67[-+000]]                                 : ||                 ||
// ||   : @scripture_web Numbers 9:14                                                                                   : || [WEB +1] LIGHT  ||
// ||   :   "If a foreigner lives among you, and desires to keep the Passover to Yahweh; according to the statute of    : ||                 ||
// ||   :   the Passover, and according to its ordinance, so shall he do. You shall have one statute, both for the      : ||                 ||
// ||   :   foreigner, and for him who is born in the land.'" [C16.91[0-0-0]]                                           : ||                 ||
// ||   :   Coordinates: [C119.67[-+000]] (2 Corinthians 10:13) | [C16.91[0-0-0]] (Numbers 9:14) dual-witness anchor    : ||                 ||
// ||   : @principle     One consistent TOML ordinance governs Track builds across compilers without external crates.   : ||                 ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:eeeca9a58782d975344a5f26:15ae8b621c0b70b364c2f3af08de4e5f5907b31876777d7e      : || [SEAL] ALGO-02  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : ||                 ||
// ||   :   For Everyday Builders: Reads `presets.toml` so Track short names and CMake presets just work.               : || [M.8] HUMAN     ||
// ||   :   For Systems Programmers & Architects: Implements a deterministic quote-aware TOML reader over Option A `#`  : || [M.8] ENGINE    ||
// ||   :     right-rail comments without pulling any third-party Go YAML/TOML dependency into the toolchain.           : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | IMPORTS, PINS & MANIFEST TYPES | [Z:+1] THRESHOLD  || [Z:+1] OPENING  ||
// || Level 2 Chambers: O.1 Package/Imports | O.2 Status Constants | O.3 Pins | O.4 Corridor | O.5 Structs | O.6 Gate     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ O.1: Package Identity & Pure Go Stdlib Imports | Z=0 THRESHOLD ]--------------------------------------------+ || [O.1] IMPORTS   ||
// Package presets parses Option A `presets.toml` manifests and resolves Track and CMake presets.                    // | || [O.1] DOC_PKG   ||
package presets                                                                                                      // | || [O.1] PKG_DECL  ||
                                                                                                                     // | || [O.1] SPACER    ||
import (                                                                                                             // | || [O.1] IMP_OPEN  ||
    "bufio"                                                                                                          // | || [O.1] STD_BUF   ||
    "errors"                                                                                                         // | || [O.1] STD_ERR   ||
    "fmt"                                                                                                            // | || [O.1] STD_FMT   ||
    "os"                                                                                                             // | || [O.1] STD_OS    ||
    "strconv"                                                                                                        // | || [O.1] STD_CONV  ||
    "strings"                                                                                                        // | || [O.1] STD_STR   ||
)                                                                                                                    // | || [O.1] IMP_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.2: Quad-State Status Sentinels & Preset Errors | Z=0 SENTINELS ]------------------------------------------+ || [O.2] ERRORS    ||
// StatusCode tracks Block 4 DAR verdicts across preset validation steps.                                            // | || [O.2] DOC_SC    ||
type StatusCode int8                                                                                                 // | || [O.2] TYPE_SC   ||
                                                                                                                     // | || [O.2] SPACER    ||
const (                                                                                                              // | || [O.2] CONST_B   ||
    StatusHalt     StatusCode = -2                                                                                   // | || [O.2] HALT      ||
    StatusRollback StatusCode = -1                                                                                   // | || [O.2] ROLLBACK  ||
    StatusAwait    StatusCode = 0                                                                                    // | || [O.2] AWAIT     ||
    StatusProceed  StatusCode = 1                                                                                    // | || [O.2] PROCEED   ||
)                                                                                                                    // | || [O.2] CONST_E   ||
                                                                                                                     // | || [O.2] SPACER_E  ||
var (                                                                                                                // | || [O.2] ERR_B     ||
    ErrMalformedTOML   = errors.New("malformed option A preset TOML syntax")                                         // | || [O.2] ERR_TOML  ||
    ErrPresetEmptySpec = errors.New("preset manifest defines zero tracks")                                           // | || [O.2] ERR_EMP   ||
)                                                                                                                    // | || [O.2] ERR_E     ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.3: Immutable Option A Geometry & ABI Revision Pins | Z=0 PINS ]-------------------------------------------+ || [REQ] O.3 PINS  ||
const (                                                                                                              // | || [O.3] PINS_B    ||
    PresetsInterfaceRev uint32 = 5                                                                                   // | || [O.3] REV5      ||
    PresetsWordMinBits  uint32 = 16                                                                                  // | || [O.3] BITS_MIN  ||
    PresetsWordMaxBits  uint32 = 64                                                                                  // | || [O.3] BITS_MAX  ||
    PresetsTritMinLanes uint32 = 8                                                                                   // | || [O.3] TRIT_MIN  ||
    PresetsTritMaxLanes uint32 = 32                                                                                  // | || [O.3] TRIT_MAX  ||
)                                                                                                                    // | || [O.3] PINS_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.4: Elastic Fallback Corridor (MIN / IDEAL / MAX) | Z=0 ENVELOPE ]-----------------------------------------+ || [O.4] ENVELOPE  ||
const (                                                                                                              // | || [O.4] ENV_B     ||
    PresetsFallbackMinCap uint32 = 16                                                                                // | || [O.4] MIN=16    ||
    PresetsIdealCap       uint32 = 64                                                                                // | || [O.4] IDEAL=64  ||
    PresetsMaxCap         uint32 = 256                                                                               // | || [O.4] MAX=256   ||
    PresetsBufferCap      uint32 = 64                                                                                // | || [O.4] BUF=64    ||
)                                                                                                                    // | || [O.4] ENV_E     ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.5: Workspace, Track & CMakePreset Structs | Z=0 TYPES ]---------------------------------------------------+ || [O.5] TYPES     ||
// WorkspacePaths defines relative artifact and binary locations anchored at `omnicode/`.                            // | || [O.5] DOC_WP    ||
type WorkspacePaths struct {                                                                                         // | || [O.5] TYPE_WP   ||
    TargetDir     string                                                                                             // | || [O.5] WP_TGT    ||
    AliasesDir    string                                                                                             // | || [O.5] WP_AL     ||
    ReleaseBinDir string                                                                                             // | || [O.5] WP_BIN    ||
    OmnicheckBin  string                                                                                             // | || [O.5] WP_CHK    ||
    OmnitoolBin   string                                                                                             // | || [O.5] WP_TOOL   ||
    OmniBin       string                                                                                             // | || [O.5] WP_OMNI   ||
}                                                                                                                    // | || [O.5] WP_END    ||
                                                                                                                     // | || [O.5] SP_1      ||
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
                                                                                                                     // | || [O.5] SP_2      ||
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
                                                                                                                     // | || [O.5] SP_3      ||
// Manifest aggregates workspace paths, track targets, and CMake build presets.                                      // | || [O.5] DOC_MF    ||
type Manifest struct {                                                                                               // | || [O.5] TYPE_MF   ||
    Workspace    WorkspacePaths                                                                                      // | || [O.5] MF_WS     ||
    Tracks       []TrackSpec                                                                                         // | || [O.5] MF_TRK    ||
    CMakePresets []CMakePreset                                                                                       // | || [O.5] MF_CP     ||
}                                                                                                                    // | || [O.5] MF_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.5b: Dual-Audience Mental Model | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - -+ || [O.5] MODEL     ||
// ||   : For Everyday Builders: Sets pure stdlib imports, constants, and data structs upfront before code runs.        : || [O.5] HUMAN     ||
// ||   : For Systems Programmers & Architects: Isolates Static Hemisphere X contracts ahead of Block 3 logic.          : || [O.5] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture archetype=go_opening | wx_safe=true | zero_deps=true | cgo=false                              : || [O.6] POSTURE   ||
// ||   : @intake_posture+ python=false | width_ceiling=143 | record_bytes=144                                          : || [O.6] POSTURE+  ||
// ||   : Equilibrium Confirmed: All TOML preset schemas and pure stdlib imports locked cleanly at intake t = 0.        : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Quote-Aware TOML Parser & Lookups    | [Z:+1] BODY         || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org | [B.1] Default Manifest | [B.2] TOML Parser | [B.3] Lookups | [B.4] WHY & Contract         || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ B.0: Internal Org Chart & Structural Flow (B.0 -> B.1..B.4) | Z=0 NAVIGATION MAP ]--------------------------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   Default Manifest : `DefaultManifest()` providing clean offline Track 0/7 preset defaults.    | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> TOML Parser      : `ParseTOMLManifest()` + quote-aware `#` comment stripper for Option A.    | || [B.0] ITEM_2    ||
// || | - [B.3] <Triangle> Preset Lookups   : `LoadPresets()`, `ResolveTrack()`, `ResolveCMakePreset()`.                | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   WHY & Contract   : Pure stdlib parsing notes + `@body_contract` yielding cleanly to Block 4. | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.1: [Square] Safe Offline Default Preset Manifest | Z=0 DEFAULTS ]-----------------------------------------+ || [B.1] DEFAULTS  ||
// DefaultManifest returns pinned Track 0/7 and Ninja preset configuration anchored at `omnicode/`.                  // | || [B.1] DOC_DEF   ||
func DefaultManifest() Manifest {                                                                                    // | || [B.1] FN_DEF    ||
    return Manifest{                                                                                                 // | || [B.1] RET_MF    ||
        Workspace: WorkspacePaths{                                                                                   // | || [B.1] DEF_WS    ||
            TargetDir:     "target",                                                                                 // | || [B.1] WS_TGT    ||
            AliasesDir:    "target/.aliases",                                                                        // | || [B.1] WS_AL     ||
            ReleaseBinDir: "target/release",                                                                         // | || [B.1] WS_BIN    ||
            OmnicheckBin:  "target/release/omnicheck",                                                               // | || [B.1] WS_CHK    ||
            OmnitoolBin:   "target/release/omnitool",                                                                // | || [B.1] WS_TOOL   ||
            OmniBin:       "target/release/omni",                                                                    // | || [B.1] WS_OMNI   ||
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
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.2: <Triangle> Quote-Aware Option A TOML Line Stripper & Manifest Parser | Z=0 PARSER ]--------------------+ || [B.2] PARSER    ||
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
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.3: <Triangle> Disk Loader & Track/CMakePreset Resolvers | Z=0 LOOKUP ]------------------------------------+ || [B.3] LOOKUPS   ||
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
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [B.4] Z=-1 BOX  ||
// ||   : For Everyday Builders: Parses presets.toml cleanly without downloading external YAML or TOML libraries.       : || [B.4] HUMAN     ||
// ||   : For Systems Programmers & Architects: Quote-aware Option A comment stripping isolates machine values cleanly  : || [B.4] ENGINE    ||
// ||   :   past `# | || ... ||` gutters before Block 4 verifies round-trip parsing invariants.                         : ||                 ||
// ||   : @body_contract archetype=operational|cgo=false|zero_deps=true|no_leak=true                                    : || [B.4] CONTRACT  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Cell-Level DAR Bench    | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] QA Index | [A.1] Const Pins | [A.2] Self-Audit | [A.3] Signal Triad | [A.4] Test Bench Spec    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ A.0: QA INDEX & Cell-Level DAR Map (A.0 -> A.1..A.4) | Z=0 BENCH ]------------------------------------------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Calipers        : `VerifyPresetsCalipers()` checks Rev 5, trit/bit ladder & MIN..MAX.        | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] Self-Audit      : `PresetsBoundsProbe()` + `PreflightPresets()` parses nominal & bad TOML.   | || [A.0] ITEM_2    ||
// || | - [A.3] [TRIAD]    Signal Triad    : `PresetsTriadGate()` returns +1:PROCEED | 0:AWAIT | -1:ROLLBACK | NULL.    | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   Test Spec       : `tests/unit/omni_test.go` (`go test -race`) & `@audit_contract`.           | || [A.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.1: [VERIFY] O.3..O.4 Caliper Bounds Verification | Z=0 CALIBERS ]-----------------------------------------+ || [A.1] PINS      ||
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
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.2: [VALIDATE] Non-Destructive In-Memory Preset Self-Audit | Z=0 RUNTIME PROBE ]---------------------------+ || [A.2] AUDIT     ||
// PresetsBoundsProbe checks caller capacity inside [PresetsFallbackMinCap ..= PresetsMaxCap].                       // | || [A.2] DOC_BP    ||
func PresetsBoundsProbe(capVal uint32) StatusCode {                                                                  // | || [A.2] FN_BP     ||
    if capVal < PresetsFallbackMinCap || capVal > PresetsMaxCap {                                                    // | || [A.2] CORR_CHK  ||
        return StatusRollback                                                                                        // | || [A.2] CORR_ERR  ||
    }                                                                                                                // | || [A.2] CORR_END  ||
    return StatusProceed                                                                                             // | || [A.2] CORR_OK   ||
}                                                                                                                    // | || [A.2] BP_END    ||
                                                                                                                     // | || [A.2] SP_A2     ||
// PreflightPresets executes O(1) in-memory TOML parser checks and fault-inversion assertions.                       // | || [A.2] DOC_PF    ||
func PreflightPresets() error {                                                                                      // | || [A.2] FN_PF     ||
    if !VerifyPresetsCalipers() {                                                                                    // | || [A.2] CAL_CHK   ||
        return errors.New("presets preflight failed: static caliper bounds drifted")                                 // | || [A.2] CAL_ERR   ||
    }                                                                                                                // | || [A.2] CAL_END   ||
    sample := "[workspace]\ntarget_dir = \"target\" # | rail\n" +                                                    // | || [A.2] FIX_1     ||
        "[[tracks]]\nid = \"t0\"\nalias = \"track0\"\ntrack_number = 0\n" +                                          // | || [A.2] FIX_2     ||
        "[[cmake_presets]]\nname = \"track0-gcc-ninja\"\ntrack = \"t0\"\nuse_alias = true\n"                         // | || [A.2] FIX_3     ||
    m, err := ParseTOMLManifest([]byte(sample))                                                                      // | || [A.2] PAR_OK    ||
    if err != nil {                                                                                                  // | || [A.2] CHK_OK    ||
        return err                                                                                                   // | || [A.2] RET_ERR   ||
    }                                                                                                                // | || [A.2] END_OK    ||
    if _, ok := ResolveTrack(m, "track0"); !ok {                                                                     // | || [A.2] CHK_RT    ||
        return errors.New("presets preflight failed: ResolveTrack miss")                                             // | || [A.2] ERR_RT    ||
    }                                                                                                                // | || [A.2] END_RT    ||
    if _, ok := ResolveCMakePreset(m, "track0-gcc-ninja"); !ok {                                                     // | || [A.2] CHK_CP    ||
        return errors.New("presets preflight failed: ResolveCMakePreset miss")                                       // | || [A.2] ERR_CP    ||
    }                                                                                                                // | || [A.2] END_CP    ||
    if _, err := ParseTOMLManifest([]byte("[unclosed")); err == nil {                                                // | || [A.2] CHK_BAD   ||
        return errors.New("presets preflight failed: malformed TOML escaped")                                        // | || [A.2] ERR_BAD   ||
    }                                                                                                                // | || [A.2] END_BAD   ||
    return nil                                                                                                     // ==| || [A.2] PF_OK     ||
}                                                                                                                    // | || [A.2] PF_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.3: [TRIAD] Catch / Throw / Tripwire Signal Triad & T4 Interlock | AUDIT --> CLOSING ]---------------------+ || [A.3] TRIAD     ||
// PresetsTriadGate evaluates preflight tripwires and corridor bounds before Block 5 loading.                        // | || [A.3] DOC_TG    ||
func PresetsTriadGate(capVal uint32) StatusCode {                                                                    // | || [A.3] FN_TG     ||
    if PreflightPresets() != nil {                                                                                   // | || [A.3] GATE_WIRE ||
        return StatusHalt                                                                                            // | || [A.3] RET_HALT  ||
    }                                                                                                                // | || [A.3] END_WIRE  ||
    if PresetsBoundsProbe(capVal) != StatusProceed {                                                                 // | || [A.3] THROW_CHK ||
        return StatusRollback                                                                                        // | || [A.3] RET_RBK   ||
    }                                                                                                                // | || [A.3] END_THW   ||
    if capVal == PresetsFallbackMinCap {                                                                             // | || [A.3] AWAIT_CHK ||
        return StatusAwait                                                                                           // | || [A.3] RET_AWAIT ||
    }                                                                                                                // | || [A.3] END_AW    ||
    return StatusProceed                                                                                           // ==| || [A.3] RET_PRO   ||
}                                                                                                                    // | || [A.3] TG_END    ||
// ||   + - [ Signal Triad & DAR Interlock | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] TRIAD    ||
// ||   : Catch  (+1 / 0 adapt)     : Returns Proceed (+1) on valid input or Await (0) on nominal fallback state.       : || [A.3] CATCH     ||
// ||   : Throw  (-1:ROLLBACK)      : Rejects out-of-corridor capacity or bad input cleanly with Rollback (-1).         : || [A.3] THROW     ||
// ||   : Tripwire (NULL:HALT)      : Static caliper or Preflight failure traps closed cleanly with Halt (-2).          : || [A.3] TRIPWIRE  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.4: [EMERGE] External Four-Section Go Test Spec & @audit_contract | Z=0 EMERGENCE ]------------------------+ || [A.4] EMERGE    ||
// ||   + - [ Dual WHY & @audit_contract Handshake | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] WHY      ||
// ||   : For Everyday Builders: Tests valid presets and broken TOML in memory before any build uses them.              : || [A.4] HUMAN     ||
// ||   : For Systems Programmers & Architects: Pins quote-aware Option A comment stripping via PreflightPresets.       : || [A.4] ENGINE    ||
// ||   : @audit_contract archetype=go_qa_bench|verify=calipers|validate=go_test_race                                   : || [A.4] CONTRACT  ||
// ||   : @audit_contract+ self_audit=true|signal_triad=true|t4_tripwires=true|bounds_checked=true|dar_cell=true        : || [A.4] CONTRACT+ ||
// ||   : @audit_contract+ non_destructive=true|no_leak=true                                                            : || [A.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] EXEC PORT, READINESS & 3RD KEY | AUDIT --> CLOSING         | [Z:+1] CLOSE           || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] Exec | [C.2] Readiness | [C.3] T4 Switch | [C.4] Seal | [C.5] 3rd Key            || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ C.0: CLOSING INDEX & Output Map (C.0 -> C.1..C.5) | Z=0 BENCH ]---------------------------------------------+ || [C.0] INDEX     ||
// || | - [C.1] [EXEC] Manifest Loader : `LoadValidatedManifest()` gated by `PresetsTriadGate` with offline fallback.   | || [C.0] ITEM_1    ||
// || | - [C.2] Readiness & Status     : `IsPresetsReady()`, `PresetsStatus()` ("READY" / "UNAVAILABLE").               | || [C.0] ITEM_2    ||
// || | - [C.3] Quad-State T4 Switch   : +1:PROCEED | 0:AWAIT | -1:ROLLBACK | NULL:HALT & downstream consumers.         | || [C.0] ITEM_3    ||
// || | - [C.4] Canonical Seal & WHY   : `PresetsModuleID` + Dual WHY + honest `@closing_contract`.                     | || [C.0] ITEM_4    ||
// || | - [C.5] Outward 3rd Key        : Derived `@scripture_third_key` sealed cleanly inside Sanctuary.                | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.1: [EXEC] Audited Preset Manifest Execution Port | Z=0 EXEC ]---------------------------------------------+ || [C.1] EXEC      ||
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
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.2: Epilogue Readiness Probe & Status Handshake | Z=0 PLAY ]-----------------------------------------------+ || [C.2] PORT      ||
// IsPresetsReady returns true when PreflightPresets() verifies all TOML invariants.                                 // | || [C.2] DOC_RDY   ||
func IsPresetsReady() bool {                                                                                         // | || [C.2] FN_RDY    ||
    return PreflightPresets() == nil                                                                                 // | || [C.2] RDY_RET   ||
}                                                                                                                    // | || [C.2] RDY_END   ||
                                                                                                                     // | || [C.2] SP_C2     ||
// PresetsStatus returns "READY" or "UNAVAILABLE" for startup diagnostics.                                           // | || [C.2] DOC_STS   ||
func PresetsStatus() string {                                                                                        // | || [C.2] FN_STS    ||
    if IsPresetsReady() {                                                                                            // | || [C.2] STS_CHK   ||
        return "READY"                                                                                               // | || [C.2] STS_OK    ||
    }                                                                                                                // | || [C.2] STS_END   ||
    return "UNAVAILABLE"                                                                                             // | || [C.2] STS_BAD   ||
}                                                                                                                    // | || [C.2] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.3: Quad-State T4 Switch Positions (+1 / 0 / -1 / NULL) & Batons | Z=0 T4 ]--------------------------------+ || [C.3] T4_SWITCH ||
// || | - proceed  : +1:PROCEED   ( Parsed `presets.toml` cleanly; tracks and CMake Ninja presets resolved )            | || [C.3] POS_1     ||
// || | - await    : 0:AWAIT      ( Healthy MIN-cap fallback or offline `DefaultManifest()` awaiting disk manifest )    | || [C.3] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Malformed TOML header/literal or empty `[[tracks]]` array rejected cleanly )        | || [C.3] POS_3     ||
// || | - halt     : NULL:HALT    ( Static caliper drift or preflight tripwire failure locks preset resolution )        | || [C.3] POS_4     ||
// || | - batons   : internal/runner | tests/unit/omni_test.go | data/presets/presets.toml                              | || [C.3] CONSUMERS ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.4: Canonical Module Identity Seal, Dual WHY & Contract | Z=0 SEAL ]---------------------------------------+ || [C.4] SEAL      ||
// PresetsModuleID publishes the canonical dot-separated presets package identity.                                   // | || [C.4] DOC_ID    ||
const PresetsModuleID string = "omnicode.track7.infra.omni.presets"                                                  // | || [C.4] SEAL_ID   ||
// ||   + - [ T4 Dual-Audience WHY & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] WHY_SEAL  ||
// ||   : For Everyday Builders: Exposes checked manifest loading and readiness status safely to `runner`.              : || [C.4] HUMAN     ||
// ||   : For Systems Programmers & Consumers: Publishes `IsPresetsReady`, `PresetsStatus`, ID & offline fallback.      : || [C.4] ENGINE    ||
// ||   : @closing_contract archetype=go_closing|readiness_probe=true|module_id=true                                    : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ t4_positions=4|third_key=true|zero_deps=true|cgo=false|no_leak=true                        : || [C.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.5: Outward 3rd Key Witness (Derived from M.7) | Z=-1 SANCTUARY ]------------------------------------------+ || [C.5] THIRD_KEY ||
// ||   + - [ SCRIPTURE:THIRD:KEY | DERIVED FROM BLOCK 1 M.7 WITNESSES ] - - - - - - - - - - - - - - - - - - - - - - - -+ ||                 ||
// ||   : @scripture_third_key Matthew 26:9 (open:WEB) [C99.14[--00+]]                                                  : || [C.5] THIRD_REF ||
// ||   :   "For this ointment might have been sold for much, and given to the poor."                                   : || [C.5] THIRD_TXT ||
// ||   :   Triadic origin: [C119.67[-+000]] + [C16.91[0-0-0]] -> [C99.14[--00+]]                                       : || [C.5] ANCHOR    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// +======================================================================================================================+===================+
