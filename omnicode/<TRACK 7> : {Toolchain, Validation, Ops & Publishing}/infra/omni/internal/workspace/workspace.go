// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Workspace, Alias & Env Secret Guards   | [Z:+1] METADATA || [Z:+1] METADATA ||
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
// || | @file          <TRACK 7> : {Toolchain, Validation, Ops & Publishing}/infra/omni/internal/workspace/workspace.go | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track7.infra.omni.workspace                                                             | || [M.2] ID        ||
// || | @group         track7.infra.omni                                                                                | || [M.2] GROUP     ||
// || | @layer         Track 7 Layer 3 - Toolchain Workspace Discovery, Alias & Env Secret-Guard Nerve                  | || [M.2] LAYER     ||
// || | @archetype     go_pkg | operational | std_only | zero_deps | cgo_disabled | tier_1_working                      | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> <workspace_nerve> [ go_pkg_workspace ] | Option A 143+1 LF = 144 B                      | || [M.2] ONTOLOGY  ||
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
// || | @role          Discover Root, Tracks, Tools, Ephemeral `.aliases/` Symlinks & Enforce Env-Only Secret Guards    | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; 5/5 +1:STANDARD Target)                                       | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | Go 1.26.8 stdlib-only | CGO_ENABLED=0 | static_binary                                | || [M.5] PROFILE   ||
// || | @scale         O(D + T) over ancestor directory depth and local Track entries                                   | || [M.5] SCALE     ||
// || | @format        go_vault_package                                                                                 | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-trit <=> Option A 143+1 LF = 144 B                                 | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=16 | IDEAL=64 | MAX=256                                                     | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain lang:go pkg:workspace zero_deps:true cgo:false secret_guard:true                | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: OS filesystem, PATH & process env | out: internal/runner + tests/{common..system}            | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; 80 banner).    | || [M.6] INVAR 1   ||
// || |                2. Strictly Go stdlib-only (`CGO_ENABLED=0`); secret lookups read process env ONLY (0 disk .env).| || [M.6] INVAR 2   ||
// || |                3. Ephemeral `.aliases/` symlinks stay strictly inside gitignored `target/.aliases/`.            | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Isaiah 58:12                                                                                   : || [KJV 0] ANCHOR  ||
// ||   :   "And they that shall be of thee shall build the old waste places: thou shalt raise up the foundations of    : || [KJV 0] TXT     ||
// ||   :   many generations; and thou shalt be called, The repairer of the breach, The restorer of paths to dwell in." : || [KJV 0] TXT+    ||
// ||   :   [C77.87[0--+-]]                                                                                             : || [KJV 0] COORD   ||
// ||   : @scripture_web Deuteronomy 19:14                                                                              : || [WEB +1] LIGHT  ||
// ||   :   "You shall not remove your neighbor's landmark, which they of old time have set, in your inheritance which  : || [WEB +1] TXT    ||
// ||   :   you shall inherit, in the land that Yahweh your God gives you to possess it." [C22.74[-++-+]]               : || [WEB +1] TXT+   ||
// ||   :   Coordinates: [C77.87[0--+-]] (Isaiah 58:12) | [C22.74[-++-+]] (Deuteronomy 19:14) dual-witness anchor       : || [M.7] ANCHOR    ||
// ||   : @principle     Isolated aliases restore clean build paths without moving Track landmarks.                     : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:c7f7e40feecf16733735b405:2e7fa79b4c8fb2544bf3bbd3c010fb032121d4e6025613e2      : || [SEAL] ALGO-02  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Finds your OmniCode folder automatically from any directory, maintains safe build    : || [M.8] HUMAN     ||
// ||   :     shortcuts inside `target/.aliases/`, and rejects placeholder API keys before any command uses them.       : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Implements `DiscoverRoot`, `DiscoverTracks`, `EnsureAlias`, `ProbeHostTools`,  : || [M.8] INTERMED  ||
// ||   :     and process-env-only `IsPlaceholderSecret`, `LookupSecretEnv` & `LookupConfigEnv` guards cleanly.         : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Zero-dep `go_*.pkg` workspace nerve keeping `.aliases/` inside        : || [M.8] ENGINE    ||
// ||   :     `target/` and guaranteeing `.env` / `keys.env` are never parsed from disk by Track 7 tooling.             : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=go_metadata.pkg | modules=10 | tags=24 | seal=V2 | zero_deps=true | no_leak=true : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard                                                       : || [M.9] CONTR_2   ||
// ||   : Identity, alias containment, env-only secret guards & V2 witness locked; yielding Static Hemisphere X.        : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | PACKAGE IMPORTS, PINS & TYPES | [Z:+1] THRESHOLD   || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Imports | O.2 Status/Errs | O.3 Pins | O.4 Corridor | O.5 Types | O.6 Gate      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Workspace Nerve Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-----------+ || [REQ] O.0 INDEX ||
// || | - [class]  go_opening.pkg : Zero-dep Go 1.26 workspace discovery, alias containment & env-only secret guards.   | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Package & Imports : `package workspace` + pure Go stdlib OS, path, exec & string pkgs.     | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Status & Errors   : Quad-state `StatusCode`, alias errors & env-secret sentinel errors.    | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Geometry & Rev    : Immutable Rev 5 & 16..64-bit <=> 8..32-trit width ladder constants.    | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Elastic Corridor  : MIN=16 / IDEAL=64 / MAX=256 bounds for Block 4 triad verification.     | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Types, Model/Gate : `TrackDir`, `AliasStatus`, `HostTools`, Tri-Audience & Intake Gate.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Package Identity & Pure Go Stdlib Imports | Z=0 THRESHOLD ]--------------------------------------------+ || [O.1] IMPORTS   ||
// || | DOC: WHAT - Declares `package workspace` with pure Go stdlib OS, exec, filepath, sort, strconv & strings pkgs.  | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Preserves 100% zero-external-dep offline builds and zero CGO bridges across workspace discovery.    | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Imports standard library packages only and never touches disk `.env` or `keys.env` files.           | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Package Declaration & Stdlib Import Block ([MIN/REQ]) ]-------------------------------------------- | || [O.1.1] IMPORTS ||
// Package workspace discovers OmniCode roots, Tracks, tools, ephemeral aliases & env guards.                        // | || [O.1] DOC_PKG   ||
package workspace                                                                                                    // | || [O.1] PKG_DECL  ||
import (                                                                                                             // | || [O.1] IMP_OPEN  ||
    "errors"                                                                                                         // | || [O.1] STD_ERR   ||
    "fmt"                                                                                                            // | || [O.1] STD_FMT   ||
    "os"                                                                                                             // | || [O.1] STD_OS    ||
    "os/exec"                                                                                                        // | || [O.1] STD_EXEC  ||
    "path/filepath"                                                                                                  // | || [O.1] STD_PATH  ||
    "sort"                                                                                                           // | || [O.1] STD_SORT  ||
    "strconv"                                                                                                        // | || [O.1] STD_CONV  ||
    "strings"                                                                                                        // | || [O.1] STD_STR   ||
)                                                                                                                    // | || [O.1] IMP_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: T4 Status Sentinels & Error Definitions | Z=0 SENTINELS ]----------------------------------------------+ || [O.2] ERRORS    ||
// || | DOC: WHAT - Locks Quad-State `StatusCode` (-2..+1) plus workspace, alias & env-secret placeholder errors.       | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Gives callers deterministic sentinel errors for missing roots, escaping aliases, and placeholder env| || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Declares exported sentinel `errors.New` values checked across `internal/runner` and 4-tier tests.   | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Quad-State Status Enum & Exported Sentinel Errors ([MIN/REQ]) ]------------------------------------ | || [O.2.1] ERRORS  ||
// StatusCode models the Quad-State T4 operational ladder across workspace checks.                                   // | || [O.2] DOC_SC    ||
type StatusCode int8                                                                                                 // | || [O.2] TYPE_SC   ||
const (                                                                                                              // | || [O.2] CONST_B   ||
    StatusHalt     StatusCode = -2                                                                                   // | || [O.2] HALT      ||
    StatusRollback StatusCode = -1                                                                                   // | || [O.2] ROLLBACK  ||
    StatusAwait    StatusCode = 0                                                                                    // | || [O.2] AWAIT     ||
    StatusProceed  StatusCode = 1                                                                                    // | || [O.2] PROCEED   ||
)                                                                                                                    // | || [O.2] CONST_E   ||
var (                                                                                                                // | || [O.2] ERR_OPEN  ||
    ErrWorkspaceNotFound  = errors.New("omnicode workspace root not found")                                          // | || [O.2] ERR_ROOT  ||
    ErrInvalidAlias       = errors.New("invalid colon-free alias identifier")                                        // | || [O.2] ERR_ALIAS ||
    ErrAliasUnsafe        = errors.New("alias path violates gitignored target containment")                          // | || [O.2] ERR_CONT  ||
    ErrSecretPlaceholder  = errors.New("secret env holds unconfigured placeholder")                                  // | || [O.2] ERR_PLHD  ||
    ErrSecretKeyForbidden = errors.New("secret key refused by non-secret config lookup")                             // | || [O.2] ERR_SKEY  ||
)                                                                                                                    // | || [O.2] ERR_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Option A Geometry & ABI Revision Pins | Z=0 PINS ]-------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Pins Rev 5 ABI revision and 16..64-bit <=> 8..32-trit width ladder constants.                       | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives Block 4 `VerifyWorkspaceCalipers()` exact compile-time anchors for drift detection.           | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Declares exported uint32 constants matching sibling `presets` and `runner` packages.                | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ABI Revision & Width Ladder Pins ([MIN/REQ]) ]----------------------------------------------------- | || [O.3.1] PINS    ||
const (                                                                                                              // | || [O.3] PINS_B    ||
    WorkspaceInterfaceRev uint32 = 5                                                                                 // | || [O.3] REV5      ||
    WorkspaceWordMinBits  uint32 = 16                                                                                // | || [O.3] BITS_MIN  ||
    WorkspaceWordMaxBits  uint32 = 64                                                                                // | || [O.3] BITS_MAX  ||
    WorkspaceTritMinLanes uint32 = 8                                                                                 // | || [O.3] TRIT_MIN  ||
    WorkspaceTritMaxLanes uint32 = 32                                                                                // | || [O.3] TRIT_MAX  ||
)                                                                                                                    // | || [O.3] PINS_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Elastic Fallback Corridor (MIN / IDEAL / MAX) | Z=0 ENVELOPE ]-----------------------------------------+ || [O.4] ENVELOPE  ||
// || | DOC: WHAT - Declares MIN=16, IDEAL=64, MAX=256 & buffer capacity corridor constants for Block 4 triad checks.   | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps workspace audit bounds uniform across every Track 7 `infra/omni` Go package.                  | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Sets immutable corridor pins checked directly by `WorkspaceBoundsProbe` and `WorkspaceTriadGate`.   | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Elastic Capacity Corridor Constants ([STD]) ]------------------------------------------------------ | || [O.4.1] CORRIDOR||
const (                                                                                                              // | || [O.4] ENV_B     ||
    WorkspaceFallbackMinCap uint32 = 16                                                                              // | || [O.4] MIN=16    ||
    WorkspaceIdealCap       uint32 = 64                                                                              // | || [O.4] IDEAL=64  ||
    WorkspaceMaxCap         uint32 = 256                                                                             // | || [O.4] MAX=256   ||
    WorkspaceBufferCap      uint32 = 64                                                                              // | || [O.4] BUF=64    ||
)                                                                                                                    // | || [O.4] ENV_E     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// || +---[ O.5: Domain Types & Tool Probe Records | Z=0 TYPES ]--------------------------------------------------------+ || [O.5] TYPES     ||
// || | DOC: WHAT - Defines value structs `TrackDir`, `AliasStatus`, and `HostTools` for workspace discovery telemetry. | || [O.5] DOC_WHAT  ||
// || | DOC: WHY  - Keeps discovered track metadata, alias states, and PATH tool locations strongly typed across pkgs.  | || [O.5] DOC_WHY   ||
// || | DOC: HOW  - Populated purely by Block 3 `DiscoverTracks`, `InspectAliases`, and `ProbeHostTools`.               | || [O.5] DOC_HOW   ||
// || | ---[ O.5.1: Track, Alias & Host Tool Telemetry Structs ([STD]) ]----------------------------------------------- | || [O.5.1] TYPES   ||
// TrackDir describes a discovered Track directory inside the OmniCode workspace.                                    // | || [O.5] DOC_TD    ||
type TrackDir struct {                                                                                               // | || [O.5] TYPE_TD   ||
    Number  int                                                                                                      // | || [O.5] TD_NUM    ||
    ID      string                                                                                                   // | || [O.5] TD_ID     ||
    Alias   string                                                                                                   // | || [O.5] TD_ALIAS  ||
    Name    string                                                                                                   // | || [O.5] TD_NAME   ||
    DirName string                                                                                                   // | || [O.5] TD_DIR    ||
    AbsPath string                                                                                                   // | || [O.5] TD_ABS    ||
}                                                                                                                    // | || [O.5] TD_END    ||
// AliasStatus describes one ephemeral symlink state inside target/.aliases.                                         // | || [O.5] DOC_AS    ||
type AliasStatus struct {                                                                                            // | || [O.5] TYPE_AS   ||
    Alias      string                                                                                                // | || [O.5] AS_NAME   ||
    LinkPath   string                                                                                                // | || [O.5] AS_LINK   ||
    TargetPath string                                                                                                // | || [O.5] AS_TGT    ||
    Exists     bool                                                                                                  // | || [O.5] AS_EX     ||
    Valid      bool                                                                                                  // | || [O.5] AS_VAL    ||
}                                                                                                                    // | || [O.5] AS_END    ||
// HostTools summarizes external compiler and build tool paths resolved on PATH.                                     // | || [O.5] DOC_HT    ||
type HostTools struct {                                                                                              // | || [O.5] TYPE_HT   ||
    Go      string                                                                                                   // | || [O.5] HT_GO     ||
    Cargo   string                                                                                                   // | || [O.5] HT_CARGO  ||
    CMake   string                                                                                                   // | || [O.5] HT_CMAKE  ||
    Ninja   string                                                                                                   // | || [O.5] HT_NINJA  ||
    Sccache string                                                                                                   // | || [O.5] HT_SCC    ||
    Mold    string                                                                                                   // | || [O.5] HT_MOLD   ||
    GCC     string                                                                                                   // | || [O.5] HT_GCC    ||
    GXX     string                                                                                                   // | || [O.5] HT_GXX    ||
    Clang   string                                                                                                   // | || [O.5] HT_CLANG  ||
}                                                                                                                    // | || [O.5] HT_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.5] END       ||
// ||   + - [ O.5b: Tri-Audience Mental Model | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Sets pure stdlib imports, safe error checks, and folder records before anything runs.  : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Pins `TrackDir`, `AliasStatus`, `HostTools`, and env-only secret sentinel errors : || [O.5] INTERMED  ||
// ||   :   cleanly inside Block 2 so Block 3 discovery, symlink containment, and secret lookups stay deterministic.    : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Isolates Static Hemisphere X contracts (`CGO_ENABLED=0`, zero disk      : || [O.5] ENGINE    ||
// ||   :   `.env` parsing) ahead of Block 3 discovery and Block 4 self-audit probes.                                   : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=go_opening.pkg | archetype=operational | wx_safe=true | zero_deps=true | cgo=false      : || [O.6] POSTURE   ||
// ||   : @intake_posture+ python=false | width_ceiling=143 | record_bytes=144 | no_leak=true | audience=tri            : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ schema_tier=standard                                                                         : || [O.6] POSTURE2  ||
// ||   : Equilibrium Confirmed: All pure Go stdlib imports, T4 sentinels, and domain structs locked at intake t = 0.   : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Workspace, Alias & Env Secret Guards      | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org | [B.1] Discovery | [B.2] Alias | [B.3] Tools | [B.4] Env Secret Guards | [B.5] WHY/Gate    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart & Structural Flow (B.0 -> B.1..B.5 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]---------+ || [B.0] ORG CHART ||
// || | - [class] go_body.pkg : Zero-dep workspace root discovery, alias containment, PATH probes & env-only guards.    | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Discovery      : `isWorkspaceCandidate`, `DiscoverRoot`, `DiscoverTracks`, `parseTrackDir`.  | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Alias Engine   : `AliasesRoot`, `ValidateAliasName`, `EnsureAlias`, `InspectAliases`, Clean. | || [B.0] ITEM_2    ||
// || | - [B.3] <Triangle> Tool Probes    : `ProbeHostTools` inspecting PATH non-destructively via `exec.LookPath`.     | || [B.0] ITEM_3    ||
// || | - [B.4] <Triangle> Secret Guards  : `IsPlaceholderSecret`, `IsSecretEnvKey`, `LookupSecretEnv`, `LookupConfig`. | || [B.0] ITEM_4    ||
// || | - [B.5] {Circle}   WHY & Contract : Tri-Audience notes + `@body_contract` yielding cleanly to Block 4 QA.       | || [B.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Workspace Root & Track Directory Discovery | Z=0 DISCOVERY ]----------------------------------+ || [B.1] DISCOVERY ||
// || | DOC: WHAT - Walks ancestor dirs for `.cargo/config.toml` + `<TRACK N> : {...}` entries ordered by track number. | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Lets `omni` run cleanly from repo root, `omnicode/`, or any deep Track 0..7 subfolder.              | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Uses pure Go stdlib `os.ReadDir` + `filepath.Abs` with zero disk mutations.                         | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Root Discovery & Track Folder Parser ([MIN/REQ]) ]------------------------------------------------- | || [B.1.1] DISC_FN ||
func isWorkspaceCandidate(dir string) bool {                                                                         // | || [B.1] FN_CAND   ||
    cargoCfg := filepath.Join(dir, ".cargo", "config.toml")                                                          // | || [B.1] CARGO_CHK ||
    if info, err := os.Stat(cargoCfg); err != nil || info.IsDir() {                                                  // | || [B.1] STAT_CFG  ||
        return false                                                                                                 // | || [B.1] NO_CFG    ||
    }                                                                                                                // | || [B.1] END_CFG   ||
    tracks, err := DiscoverTracks(dir)                                                                               // | || [B.1] TRK_CHK   ||
    return err == nil && len(tracks) > 0                                                                             // | || [B.1] CAND_OK   ||
}                                                                                                                    // | || [B.1] CAND_END  ||
                                                                                                                     // | || [B.1] SP_B1A    ||
// DiscoverRoot locates the `omnicode/` workspace root walking upward from startDir.                                 // | || [B.1] DOC_ROOT  ||
func DiscoverRoot(startDir string) (string, error) {                                                                 // | || [B.1] FN_ROOT   ||
    if strings.TrimSpace(startDir) == "" {                                                                           // | || [B.1] DEF_CWD   ||
        cwd, err := os.Getwd()                                                                                       // | || [B.1] GET_CWD   ||
        if err != nil {                                                                                              // | || [B.1] CWD_ERR   ||
            return "", err                                                                                           // | || [B.1] RET_CERR  ||
        }                                                                                                            // | || [B.1] END_CERR  ||
        startDir = cwd                                                                                               // | || [B.1] SET_START ||
    }                                                                                                                // | || [B.1] END_DEF   ||
    cur, err := filepath.Abs(startDir)                                                                               // | || [B.1] ABS_START ||
    if err != nil {                                                                                                  // | || [B.1] ABS_ERR   ||
        return "", err                                                                                               // | || [B.1] RET_AERR  ||
    }                                                                                                                // | || [B.1] END_AERR  ||
    for {                                                                                                            // | || [B.1] WALK_LP   ||
        if isWorkspaceCandidate(cur) {                                                                               // | || [B.1] HIT_CUR   ||
            return cur, nil                                                                                          // | || [B.1] RET_CUR   ||
        }                                                                                                            // | || [B.1] END_HC    ||
        nested := filepath.Join(cur, "omnicode")                                                                     // | || [B.1] NEST_PATH ||
        if isWorkspaceCandidate(nested) {                                                                            // | || [B.1] HIT_NEST  ||
            return nested, nil                                                                                       // | || [B.1] RET_NEST  ||
        }                                                                                                            // | || [B.1] END_HN    ||
        parent := filepath.Dir(cur)                                                                                  // | || [B.1] STEP_UP   ||
        if parent == cur {                                                                                           // | || [B.1] AT_TOP    ||
            break                                                                                                    // | || [B.1] BRK_TOP   ||
        }                                                                                                            // | || [B.1] END_TOP   ||
        cur = parent                                                                                                 // | || [B.1] NEXT_ANC  ||
    }                                                                                                                // | || [B.1] WALK_END  ||
    return "", ErrWorkspaceNotFound                                                                                  // | || [B.1] MISS_ROOT ||
}                                                                                                                    // | || [B.1] ROOT_END  ||
                                                                                                                     // | || [B.1] SP_B1B    ||
func parseTrackDirName(entry string, wsRoot string) (TrackDir, bool) {                                               // | || [B.1] FN_PARSE  ||
    const prefix = "<TRACK "                                                                                         // | || [B.1] T_PREFIX  ||
    if !strings.HasPrefix(entry, prefix) {                                                                           // | || [B.1] CHK_PRE   ||
        return TrackDir{}, false                                                                                     // | || [B.1] NO_PRE    ||
    }                                                                                                                // | || [B.1] END_PRE   ||
    rest := entry[len(prefix):]                                                                                      // | || [B.1] TRIM_PRE  ||
    closeIdx := strings.IndexByte(rest, '>')                                                                         // | || [B.1] FIND_GT   ||
    if closeIdx <= 0 {                                                                                               // | || [B.1] BAD_GT    ||
        return TrackDir{}, false                                                                                     // | || [B.1] NO_GT     ||
    }                                                                                                                // | || [B.1] END_GT    ||
    num, err := strconv.Atoi(strings.TrimSpace(rest[:closeIdx]))                                                     // | || [B.1] ATOI_NUM  ||
    if err != nil || num < 0 {                                                                                       // | || [B.1] BAD_NUM   ||
        return TrackDir{}, false                                                                                     // | || [B.1] NO_NUM    ||
    }                                                                                                                // | || [B.1] END_NUM   ||
    humanName := entry                                                                                               // | || [B.1] DEF_NAME  ||
    if lBrace := strings.IndexByte(rest, '{'); lBrace >= 0 {                                                         // | || [B.1] FIND_LB   ||
        if rBrace := strings.LastIndexByte(rest, '}'); rBrace > lBrace {                                             // | || [B.1] FIND_RB   ||
            humanName = rest[lBrace+1 : rBrace]                                                                      // | || [B.1] EXT_NAME  ||
        }                                                                                                            // | || [B.1] END_RB    ||
    }                                                                                                                // | || [B.1] END_LB    ||
    return TrackDir{                                                                                                 // | || [B.1] RET_TD    ||
        Number:  num,                                                                                                // | || [B.1] SET_NUM   ||
        ID:      fmt.Sprintf("t%d", num),                                                                            // | || [B.1] SET_ID    ||
        Alias:   fmt.Sprintf("track%d", num),                                                                        // | || [B.1] SET_AL    ||
        Name:    humanName,                                                                                          // | || [B.1] SET_NM    ||
        DirName: entry,                                                                                              // | || [B.1] SET_DIR   ||
        AbsPath: filepath.Join(wsRoot, entry),                                                                       // | || [B.1] SET_ABS   ||
    }, true                                                                                                          // | || [B.1] TD_TRUE   ||
}                                                                                                                    // | || [B.1] PARSE_END ||
                                                                                                                     // | || [B.1] SP_B1C    ||
// DiscoverTracks scans wsRoot for `<TRACK N> : {...}` directories ordered by track number.                          // | || [B.1] DOC_TRKS  ||
func DiscoverTracks(wsRoot string) ([]TrackDir, error) {                                                             // | || [B.1] FN_TRKS   ||
    entries, err := os.ReadDir(wsRoot)                                                                               // | || [B.1] READ_WS   ||
    if err != nil {                                                                                                  // | || [B.1] RD_ERR    ||
        return nil, err                                                                                              // | || [B.1] RET_RDERR ||
    }                                                                                                                // | || [B.1] END_RDE   ||
    var tracks []TrackDir                                                                                            // | || [B.1] SLICE_T   ||
    for _, ent := range entries {                                                                                    // | || [B.1] LOOP_ENT  ||
        if !ent.IsDir() {                                                                                            // | || [B.1] SKIP_FILE ||
            continue                                                                                                 // | || [B.1] CONT_ENT  ||
        }                                                                                                            // | || [B.1] END_DIR   ||
        if td, ok := parseTrackDirName(ent.Name(), wsRoot); ok {                                                     // | || [B.1] PARSE_ENT ||
            tracks = append(tracks, td)                                                                              // | || [B.1] ADD_TRK   ||
        }                                                                                                            // | || [B.1] END_PAR   ||
    }                                                                                                                // | || [B.1] LOOP_END  ||
    sort.Slice(tracks, func(i, j int) bool { return tracks[i].Number < tracks[j].Number })                           // | || [B.1] SORT_TRK  ||
    return tracks, nil                                                                                               // | || [B.1] RET_TRKS  ||
}                                                                                                                    // | || [B.1] TRKS_END  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Decoupled Ephemeral Alias Symlink Engine (`target/.aliases/`) | Z=0 ALIAS ]-----------------+ || [B.2] ALIAS_ENG ||
// || | DOC: WHAT - Validates colon-free alias names and maintains idempotent symlinks inside `target/.aliases/`.       | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps CMake/Ninja paths free of `:` colons without renaming tracked `<TRACK N> : {...}` folders.    | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Enforces strict `isContainedChild` confinement before any symlink creation or removal.              | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Alias Sanitizer, Containment & Idempotent Symlink Helpers ([MIN/REQ]) ]---------------------------- | || [B.2.1] ALIAS   ||
// AliasesRoot returns the gitignored `<wsRoot>/target/.aliases` directory path.                                     // | || [B.2] DOC_AROOT ||
func AliasesRoot(wsRoot string) string {                                                                             // | || [B.2] FN_AROOT  ||
    return filepath.Join(wsRoot, "target", ".aliases")                                                               // | || [B.2] RET_AROOT ||
}                                                                                                                    // | || [B.2] AROOT_END ||
                                                                                                                     // | || [B.2] SP_B2A    ||
// ValidateAliasName rejects empty strings, colons, separators, and traversal tokens.                                // | || [B.2] DOC_VAN   ||
func ValidateAliasName(aliasName string) error {                                                                     // | || [B.2] FN_VAN    ||
    if aliasName == "" || aliasName == "." || aliasName == ".." {                                                    // | || [B.2] CHK_EMP   ||
        return ErrInvalidAlias                                                                                       // | || [B.2] RET_EMP   ||
    }                                                                                                                // | || [B.2] END_EMP   ||
    if strings.ContainsAny(aliasName, ":/\\ \t\r\n") || strings.Contains(aliasName, "..") {                          // | || [B.2] CHK_BAD   ||
        return ErrInvalidAlias                                                                                       // | || [B.2] RET_BAD   ||
    }                                                                                                                // | || [B.2] END_BAD   ||
    return nil                                                                                                       // | || [B.2] VAN_OK    ||
}                                                                                                                    // | || [B.2] VAN_END   ||
                                                                                                                     // | || [B.2] SP_B2B    ||
func isContainedChild(rootDir string, childPath string) bool {                                                       // | || [B.2] FN_CONT   ||
    absRoot, err1 := filepath.Abs(rootDir)                                                                           // | || [B.2] ABS_R     ||
    absChild, err2 := filepath.Abs(childPath)                                                                        // | || [B.2] ABS_C     ||
    if err1 != nil || err2 != nil {                                                                                  // | || [B.2] CHK_ABSE  ||
        return false                                                                                                 // | || [B.2] RET_ABSE  ||
    }                                                                                                                // | || [B.2] END_ABSE  ||
    rel, err := filepath.Rel(absRoot, absChild)                                                                      // | || [B.2] REL_RC    ||
    sep := ".." + string(filepath.Separator)                                                                         // | || [B.2] SEP_PRE   ||
    if err != nil || rel == "." || rel == ".." || strings.HasPrefix(rel, sep) {                                      // | || [B.2] CHK_REL   ||
        return false                                                                                                 // | || [B.2] RET_REL   ||
    }                                                                                                                // | || [B.2] END_REL   ||
    return true                                                                                                      // | || [B.2] CONT_OK   ||
}                                                                                                                    // | || [B.2] CONT_END  ||
                                                                                                                     // | || [B.2] SP_B2C    ||
// EnsureAlias maintains an idempotent colon-free symlink inside gitignored target/.aliases/.                        // | || [B.2] DOC_ENS   ||
func EnsureAlias(wsRoot string, aliasName string, targetDir string) (string, error) {                                // | || [B.2] FN_ENS    ||
    if err := ValidateAliasName(aliasName); err != nil {                                                             // | || [B.2] CHK_VAN   ||
        return "", err                                                                                               // | || [B.2] RET_VAN   ||
    }                                                                                                                // | || [B.2] END_VAN   ||
    absTarget, err := filepath.Abs(targetDir)                                                                        // | || [B.2] ABS_TGT   ||
    if err != nil {                                                                                                  // | || [B.2] ERR_ATGT  ||
        return "", err                                                                                               // | || [B.2] RET_ATGT  ||
    }                                                                                                                // | || [B.2] END_ATGT  ||
    info, err := os.Stat(absTarget)                                                                                  // | || [B.2] STAT_TGT  ||
    if err != nil || !info.IsDir() {                                                                                 // | || [B.2] CHK_TDIR  ||
        return "", fmt.Errorf("alias target is not an existing directory: %s", absTarget)                            // | || [B.2] ERR_TDIR  ||
    }                                                                                                                // | || [B.2] END_TDIR  ||
    evalTarget, err := filepath.EvalSymlinks(absTarget)                                                              // | || [B.2] EVAL_TGT  ||
    if err != nil {                                                                                                  // | || [B.2] EV_FALL   ||
        evalTarget = absTarget                                                                                       // | || [B.2] SET_EV    ||
    }                                                                                                                // | || [B.2] END_EV    ||
    aliasesDir := AliasesRoot(wsRoot)                                                                                // | || [B.2] GET_AD    ||
    if err := os.MkdirAll(aliasesDir, 0o755); err != nil {                                                           // | || [B.2] MK_AD     ||
        return "", err                                                                                               // | || [B.2] ERR_MKAD  ||
    }                                                                                                                // | || [B.2] END_MKAD  ||
    linkPath := filepath.Join(aliasesDir, aliasName)                                                                 // | || [B.2] LNK_PATH  ||
    if !isContainedChild(aliasesDir, linkPath) {                                                                     // | || [B.2] CHK_CONT  ||
        return "", ErrAliasUnsafe                                                                                    // | || [B.2] RET_SAFE  ||
    }                                                                                                                // | || [B.2] END_SAFE  ||
    if st, err := os.Lstat(linkPath); err == nil {                                                                   // | || [B.2] LSTAT_LN  ||
        if st.Mode()&os.ModeSymlink == 0 {                                                                           // | || [B.2] NOT_SYM   ||
            return "", fmt.Errorf("refusing to overwrite non-symlink alias entry: %s", linkPath)                     // | || [B.2] ERR_NSYM  ||
        }                                                                                                            // | || [B.2] END_NSYM  ||
        if resolved, err := filepath.EvalSymlinks(linkPath); err == nil && resolved == evalTarget {                  // | || [B.2] IDEM_CHK  ||
            return linkPath, nil                                                                                     // | || [B.2] IDEM_HIT  ||
        }                                                                                                            // | || [B.2] END_IDEM  ||
        if err := os.Remove(linkPath); err != nil {                                                                  // | || [B.2] RM_STALE  ||
            return "", err                                                                                           // | || [B.2] ERR_RMST  ||
        }                                                                                                            // | || [B.2] END_RMST  ||
    }                                                                                                                // | || [B.2] END_LST   ||
    relTarget, err := filepath.Rel(aliasesDir, absTarget)                                                            // | || [B.2] REL_TGT   ||
    if err != nil {                                                                                                  // | || [B.2] REL_FALL  ||
        relTarget = absTarget                                                                                        // | || [B.2] ABS_FALL  ||
    }                                                                                                                // | || [B.2] END_RFALL ||
    if err := os.Symlink(relTarget, linkPath); err != nil {                                                          // | || [B.2] DO_SYM    ||
        return "", err                                                                                               // | || [B.2] ERR_SYM   ||
    }                                                                                                                // | || [B.2] END_SYM   ||
    return linkPath, nil                                                                                             // | || [B.2] ENS_OK    ||
}                                                                                                                    // | || [B.2] ENS_END   ||
                                                                                                                     // | || [B.2] SP_B2D    ||
// InspectAliases lists current symlink aliases inside target/.aliases without mutating disk.                        // | || [B.2] DOC_INSP  ||
func InspectAliases(wsRoot string) ([]AliasStatus, error) {                                                          // | || [B.2] FN_INSP   ||
    aliasesDir := AliasesRoot(wsRoot)                                                                                // | || [B.2] GET_ADIR  ||
    entries, err := os.ReadDir(aliasesDir)                                                                           // | || [B.2] RD_ADIR   ||
    if err != nil {                                                                                                  // | || [B.2] CHK_NOAD  ||
        if errors.Is(err, os.ErrNotExist) {                                                                          // | || [B.2] NO_ADIR   ||
            return nil, nil                                                                                          // | || [B.2] EMPTY_AS  ||
        }                                                                                                            // | || [B.2] END_NOAD  ||
        return nil, err                                                                                              // | || [B.2] ERR_ADIR  ||
    }                                                                                                                // | || [B.2] END_RDER  ||
    var out []AliasStatus                                                                                            // | || [B.2] OUT_AS    ||
    for _, ent := range entries {                                                                                    // | || [B.2] LOOP_AS   ||
        lp := filepath.Join(aliasesDir, ent.Name())                                                                  // | || [B.2] AS_LP     ||
        rawTgt, _ := os.Readlink(lp)                                                                                 // | || [B.2] RDLNK     ||
        resolved, evalErr := filepath.EvalSymlinks(lp)                                                               // | || [B.2] EV_LP     ||
        info, statErr := os.Stat(lp)                                                                                 // | || [B.2] STAT_LP   ||
        valid := evalErr == nil && statErr == nil && info.IsDir()                                                    // | || [B.2] VAL_LP    ||
        tgt := rawTgt                                                                                                // | || [B.2] SET_TP    ||
        if valid {                                                                                                   // | || [B.2] IF_VAL    ||
            tgt = resolved                                                                                           // | || [B.2] SET_RES   ||
        }                                                                                                            // | || [B.2] END_VAL   ||
        out = append(out, AliasStatus{                                                                               // | || [B.2] APP_AS    ||
            Alias:      ent.Name(),                                                                                  // | || [B.2] AS_F1     ||
            LinkPath:   lp,                                                                                          // | || [B.2] AS_F2     ||
            TargetPath: tgt,                                                                                         // | || [B.2] AS_F3     ||
            Exists:     true,                                                                                        // | || [B.2] AS_F4     ||
            Valid:      valid,                                                                                       // | || [B.2] AS_F5     ||
        })                                                                                                           // | || [B.2] APP_END   ||
    }                                                                                                                // | || [B.2] LOOP_ASE  ||
    sort.Slice(out, func(i, j int) bool { return out[i].Alias < out[j].Alias })                                      // | || [B.2] SORT_AS   ||
    return out, nil                                                                                                  // | || [B.2] RET_AS    ||
}                                                                                                                    // | || [B.2] INSP_END  ||
                                                                                                                     // | || [B.2] SP_B2E    ||
// CleanAliases removes symlink entries strictly inside `<wsRoot>/target/.aliases`.                                  // | || [B.2] DOC_CLN   ||
func CleanAliases(wsRoot string) (int, error) {                                                                      // | || [B.2] FN_CLN    ||
    aliasesDir := AliasesRoot(wsRoot)                                                                                // | || [B.2] GET_CAD   ||
    entries, err := os.ReadDir(aliasesDir)                                                                           // | || [B.2] RD_CAD    ||
    if err != nil {                                                                                                  // | || [B.2] CHK_NCAD  ||
        if errors.Is(err, os.ErrNotExist) {                                                                          // | || [B.2] NO_CAD    ||
            return 0, nil                                                                                            // | || [B.2] ZERO_CAD  ||
        }                                                                                                            // | || [B.2] END_NCAD  ||
        return 0, err                                                                                                // | || [B.2] ERR_CAD   ||
    }                                                                                                                // | || [B.2] END_RCAD  ||
    removed := 0                                                                                                     // | || [B.2] CNT_RM    ||
    for _, ent := range entries {                                                                                    // | || [B.2] LOOP_RM   ||
        lp := filepath.Join(aliasesDir, ent.Name())                                                                  // | || [B.2] RM_LP     ||
        if !isContainedChild(aliasesDir, lp) {                                                                       // | || [B.2] GUARD_RM  ||
            return removed, ErrAliasUnsafe                                                                           // | || [B.2] RET_GRD   ||
        }                                                                                                            // | || [B.2] END_GRD   ||
        st, err := os.Lstat(lp)                                                                                      // | || [B.2] LST_RM    ||
        if err != nil || st.Mode()&os.ModeSymlink == 0 {                                                             // | || [B.2] SKIP_DIR  ||
            continue                                                                                                 // | || [B.2] CONT_RM   ||
        }                                                                                                            // | || [B.2] END_SKIP  ||
        if err := os.Remove(lp); err != nil {                                                                        // | || [B.2] DO_RM     ||
            return removed, err                                                                                      // | || [B.2] ERR_DORM  ||
        }                                                                                                            // | || [B.2] END_DORM  ||
        removed++                                                                                                    // | || [B.2] INC_RM    ||
    }                                                                                                                // | || [B.2] LOOP_RME  ||
    return removed, nil                                                                                              // | || [B.2] RET_RM    ||
}                                                                                                                    // | || [B.2] CLN_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: <Triangle> Non-Destructive Host Toolchain Probes | Z=0 PROBES ]----------------------------------------+ || [B.3] PROBES    ||
// || | DOC: WHAT - Resolves Go, Cargo, CMake, Ninja, sccache, mold, GCC, G++ & Clang binaries on host PATH.            | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives `omni status` and `omni env` honest host visibility with zero subprocess execution.           | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Wraps `exec.LookPath` returning empty string cleanly for absent optional tools.                     | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Host Binary Lookups ([MIN/REQ]) ]------------------------------------------------------------------ | || [B.3.1] PROBE   ||
func lookupBin(name string) string {                                                                                 // | || [B.3] FN_LOOK   ||
    if p, err := exec.LookPath(name); err == nil {                                                                   // | || [B.3] HIT_BIN   ||
        return p                                                                                                     // | || [B.3] RET_BIN   ||
    }                                                                                                                // | || [B.3] END_HIT   ||
    return ""                                                                                                        // | || [B.3] MISS_BIN  ||
}                                                                                                                    // | || [B.3] LOOK_END  ||
                                                                                                                     // | || [B.3] SP_B3A    ||
// ProbeHostTools locates host Go, Rust, CMake, Ninja, sccache, mold, and C/C++ compilers.                           // | || [B.3] DOC_PHT   ||
func ProbeHostTools() HostTools {                                                                                    // | || [B.3] FN_PHT    ||
    return HostTools{                                                                                                // | || [B.3] RET_HT    ||
        Go:      lookupBin("go"),                                                                                    // | || [B.3] SET_GO    ||
        Cargo:   lookupBin("cargo"),                                                                                 // | || [B.3] SET_CRG   ||
        CMake:   lookupBin("cmake"),                                                                                 // | || [B.3] SET_CMK   ||
        Ninja:   lookupBin("ninja"),                                                                                 // | || [B.3] SET_NIN   ||
        Sccache: lookupBin("sccache"),                                                                               // | || [B.3] SET_SCC   ||
        Mold:    lookupBin("mold"),                                                                                  // | || [B.3] SET_MLD   ||
        GCC:     lookupBin("gcc"),                                                                                   // | || [B.3] SET_GCC   ||
        GXX:     lookupBin("g++"),                                                                                   // | || [B.3] SET_GXX   ||
        Clang:   lookupBin("clang"),                                                                                 // | || [B.3] SET_CLG   ||
    }                                                                                                                // | || [B.3] END_HT    ||
}                                                                                                                    // | || [B.3] PHT_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// || +---[ B.4: <Triangle> Process-Env-Only Secret & Placeholder Guards | Z=0 SECRET_GUARD ]---------------------------+ || [B.4] SEC_GRD   ||
// || | DOC: WHAT - Rejects placeholder secret values, flags sensitive env keys, and enforces process-env-only reads.   | || [B.4] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees `omni` NEVER reads disk `.env` / `keys.env` files or mistakes `<PLACEHOLDER>` for keys.  | || [B.4] DOC_WHY   ||
// || | DOC: HOW  - Uses `os.LookupEnv` exclusively with case-insensitive placeholder and secret-suffix classifiers.    | || [B.4] DOC_HOW   ||
// || | ---[ B.4.1: Placeholder, Secret-Key & Process-Env Lookup Guards ([MIN/REQ]) ]---------------------------------- | || [B.4.1] SEC_FNS ||
// IsPlaceholderSecret returns true when val is empty, bracketed <...>, or holds placeholder tokens.                 // | || [B.4] DOC_IPS   ||
func IsPlaceholderSecret(val string) bool {                                                                          // | || [B.4] FN_IPS    ||
    s := strings.TrimSpace(val)                                                                                      // | || [B.4] IPS_TRM   ||
    if s == "" {                                                                                                     // | || [B.4] IPS_EMP   ||
        return true                                                                                                  // | || [B.4] IPS_RETE  ||
    }                                                                                                                // | || [B.4] IPS_EE    ||
    if strings.HasPrefix(s, "<") && strings.HasSuffix(s, ">") {                                                      // | || [B.4] IPS_ANG   ||
        return true                                                                                                  // | || [B.4] IPS_RETA  ||
    }                                                                                                                // | || [B.4] IPS_EA    ||
    up := strings.ToUpper(s)                                                                                         // | || [B.4] IPS_UP    ||
    markers := []string{                                                                                             // | || [B.4] IPS_MRK0  ||
        "YOUR_", "REPLACE_ME", "PLACEHOLDER", "CHANGEME",                                                            // | || [B.4] IPS_MRK1  ||
        "REDACTED", "TODO", "EXAMPLE", "DUMMY", "XXXX",                                                              // | || [B.4] IPS_MRK2  ||
    }                                                                                                                // | || [B.4] IPS_MRKE  ||
    for _, m := range markers {                                                                                      // | || [B.4] IPS_LP    ||
        if strings.Contains(up, m) {                                                                                 // | || [B.4] IPS_HIT   ||
            return true                                                                                              // | || [B.4] IPS_RETM  ||
        }                                                                                                            // | || [B.4] IPS_EH    ||
    }                                                                                                                // | || [B.4] IPS_ELP   ||
    return false                                                                                                     // | || [B.4] IPS_OK    ||
}                                                                                                                    // | || [B.4] IPS_END   ||
// IsSecretEnvKey returns true when an env var name represents a credential, token, or secret.                       // | || [B.4] DOC_ISEK  ||
func IsSecretEnvKey(key string) bool {                                                                               // | || [B.4] FN_ISEK   ||
    up := strings.ToUpper(strings.TrimSpace(key))                                                                    // | || [B.4] ISEK_UP   ||
    if up == "" {                                                                                                    // | || [B.4] ISEK_EMP  ||
        return false                                                                                                 // | || [B.4] ISEK_RE   ||
    }                                                                                                                // | || [B.4] ISEK_EE   ||
    tokens := []string{                                                                                              // | || [B.4] ISEK_TK0  ||
        "_KEY", "_TOKEN", "_SECRET", "_PASSWORD", "_PASSWD",                                                         // | || [B.4] ISEK_TK1  ||
        "_CREDENTIAL", "_CREDENTIALS", "_PAT", "BEARER", "OAUTH",                                                    // | || [B.4] ISEK_TK2  ||
    }                                                                                                                // | || [B.4] ISEK_TKE  ||
    for _, tok := range tokens {                                                                                     // | || [B.4] ISEK_LP   ||
        if strings.Contains(up, tok) {                                                                               // | || [B.4] ISEK_HIT  ||
            return true                                                                                              // | || [B.4] ISEK_RT   ||
        }                                                                                                            // | || [B.4] ISEK_EH   ||
    }                                                                                                                // | || [B.4] ISEK_ELP  ||
    return false                                                                                                     // | || [B.4] ISEK_OK   ||
}                                                                                                                    // | || [B.4] ISEK_END  ||
// LookupSecretEnv reads a secret strictly from process env (never disk) rejecting placeholders.                     // | || [B.4] DOC_LSE   ||
func LookupSecretEnv(key string) (string, bool) {                                                                    // | || [B.4] FN_LSE    ||
    k := strings.TrimSpace(key)                                                                                      // | || [B.4] LSE_KEY   ||
    if k == "" {                                                                                                     // | || [B.4] LSE_EMP   ||
        return "", false                                                                                             // | || [B.4] LSE_RE    ||
    }                                                                                                                // | || [B.4] LSE_EE    ||
    raw, ok := os.LookupEnv(k)                                                                                       // | || [B.4] LSE_ENV   ||
    if !ok || IsPlaceholderSecret(raw) {                                                                             // | || [B.4] LSE_CHK   ||
        return "", false                                                                                             // | || [B.4] LSE_BAD   ||
    }                                                                                                                // | || [B.4] LSE_EC    ||
    return strings.TrimSpace(raw), true                                                                              // | || [B.4] LSE_OK    ||
}                                                                                                                    // | || [B.4] LSE_END   ||
// LookupConfigEnv reads a non-secret process env setting, refusing any secret-named env key.                        // | || [B.4] DOC_LCE   ||
func LookupConfigEnv(key string) (string, bool) {                                                                    // | || [B.4] FN_LCE    ||
    k := strings.TrimSpace(key)                                                                                      // | || [B.4] LCE_KEY   ||
    if k == "" || IsSecretEnvKey(k) {                                                                                // | || [B.4] LCE_CHK   ||
        return "", false                                                                                             // | || [B.4] LCE_RE    ||
    }                                                                                                                // | || [B.4] LCE_EC    ||
    raw, ok := os.LookupEnv(k)                                                                                       // | || [B.4] LCE_ENV   ||
    if !ok {                                                                                                         // | || [B.4] LCE_MISS  ||
        return "", false                                                                                             // | || [B.4] LCE_RM    ||
    }                                                                                                                // | || [B.4] LCE_EM    ||
    return strings.TrimSpace(raw), true                                                                              // | || [B.4] LCE_OK    ||
}                                                                                                                    // | || [B.4] LCE_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.4] END       ||
// ||   + - [ B.5: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Finds workspace folders, maintains safe build links & blocks fake placeholder keys.    : || [B.5] HUMAN     ||
// ||   : For Intermediate Developers: Keeps alias mutations symlink-only inside `target/.aliases/` and splits secret   : || [B.5] INTERMED  ||
// ||   :   env lookups (`LookupSecretEnv`) from non-secret config lookups (`LookupConfigEnv`) strictly in memory.      : || [B.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep `go_body.pkg` workspace nerve guaranteeing `.env`/`keys.env`   : || [B.5] ENGINE    ||
// ||   :   are never parsed from disk and placeholder tokens never leak across Track 7 toolchain subprocesses.         : || [B.5] ENGINE+   ||
// ||   : @body_contract class=go_body.pkg | archetype=operational | cgo=false | zero_deps=true | no_leak=true          : || [B.5] CONTRACT  ||
// ||   : @body_contract+ audience=tri | schema_tier=standard | subsections=4                                           : || [B.5] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.5] FLOOR     ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Workspace DAR Bench     | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | A.1 Always | A.2 Never | A.3 Assert | A.4 Emerge+DAR | A.5 Proof | A.6 WHY             || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Workspace Cell Bench (class=go_audit.pkg | A.0->A.1..A.6) | Z=0 BENCH ]---------------------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Always Pass  : `VerifyWorkspaceCalipers()` checks Rev 5, trit/bit ladder & MIN..MAX bounds.  | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] Never Fail   : `WorkspaceBoundsProbe()` rejects out-of-corridor values cleanly to ROLLBACK.  | || [A.0] ITEM_2    ||
// || | - [A.3] [ASSERT]   Assertions   : `PreflightWorkspace()` proves track parser, alias & env-secret guards.        | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   Triad & DAR  : `WorkspaceTriadGate()` + `DAR_MAP 1..4` recovery coordinates.                 | || [A.0] ITEM_4    ||
// || | - [A.5] [PROOF]    Proof Sheet  : Synthesized VALID / SOUND proof record handed across Audit --> Closing.       | || [A.0] ITEM_5    ||
// || | - [A.6] [WHY]      Contract     : Tri-Audience WHY & `@audit_contract` (`class=go_audit.pkg`, `no_leak=true`).  | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (O.3..O.4 Caliper Verification) | Z=0 ALWAYS_PASS ]-------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Checks Rev 5, bit/trit symmetry, and MIN..IDEAL..MAX buffer corridor constants.                     | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures workspace pins cannot drift out of sync with sibling `presets` and `runner` packages.       | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluates pure arithmetic invariants inside `VerifyWorkspaceCalipers()` with zero I/O.              | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Immutable Geometry & Corridor Caliper Check (`VerifyWorkspaceCalipers`) ]-------------------------- | || [A.1.1] CALIPER ||
// VerifyWorkspaceCalipers checks immutable O.3..O.4 revision, bit/trit symmetry, and bounds.                        // | || [A.1] DOC_CAL   ||
func VerifyWorkspaceCalipers() bool {                                                                                // | || [A.1] FN_CAL    ||
    return WorkspaceInterfaceRev == 5 &&                                                                             // | || [A.1] REV_PIN   ||
        (WorkspaceWordMinBits/2) == WorkspaceTritMinLanes &&                                                         // | || [A.1] LAD_MIN   ||
        (WorkspaceTritMaxLanes*2) == WorkspaceWordMaxBits &&                                                         // | || [A.1] LAD_MAX   ||
        WorkspaceFallbackMinCap > 0 &&                                                                               // | || [A.1] ENV_NZ    ||
        WorkspaceFallbackMinCap <= WorkspaceIdealCap &&                                                              // | || [A.1] ENV_MID   ||
        WorkspaceIdealCap <= WorkspaceMaxCap &&                                                                      // | || [A.1] ENV_HI    ||
        WorkspaceBufferCap >= WorkspaceFallbackMinCap &&                                                             // | || [A.1] CORR_MIN  ||
        WorkspaceBufferCap <= WorkspaceMaxCap                                                                      // ==| || [A.1] CORR_PIN  ||
}                                                                                                                    // | || [A.1] CAL_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Corridor Bounds Trap) | Z=0 NEVER_FAIL ]----------------------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Verifies caller capacity lies inside `[WorkspaceFallbackMinCap ..= WorkspaceMaxCap]`.               | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Rejects out-of-corridor values cleanly with `StatusRollback` before workspace discovery runs.       | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Evaluates pure range bounds inside `WorkspaceBoundsProbe()`.                                        | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Corridor Bounds Trap Verification (`WorkspaceBoundsProbe`) ]--------------------------------------- | || [A.2.1] BOUNDS  ||
// WorkspaceBoundsProbe checks capVal against [WorkspaceFallbackMinCap ..= WorkspaceMaxCap].                         // | || [A.2] DOC_BP    ||
func WorkspaceBoundsProbe(capVal uint32) StatusCode {                                                                // | || [A.2] FN_BP     ||
    if capVal < WorkspaceFallbackMinCap || capVal > WorkspaceMaxCap {                                                // | || [A.2] CORR_CHK  ||
        return StatusRollback                                                                                        // | || [A.2] CORR_ERR  ||
    }                                                                                                                // | || [A.2] CORR_END  ||
    return StatusProceed                                                                                             // | || [A.2] CORR_OK   ||
}                                                                                                                    // | || [A.2] BP_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Live Assertions (Track Parser, Alias & Secret-Guard Preflight) | Z=0 ASSERT ]-----+ || [A.3] ASSERT    ||
// || | DOC: WHAT - Validates calipers, track-dir parsing, alias sanitization & process-env secret guards in memory.    | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Traps any traversal bypass or placeholder/secret-key leak before `omni` inspects disk paths.        | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Runs pure in-memory positive and negative assertions inside `PreflightWorkspace()`.                 | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Composite Non-Destructive Preflight Assertion (`PreflightWorkspace`) ]----------------------------- | ||[A.3.1] PREFLIGHT||
// PreflightWorkspace validates calipers, track-name parsing, aliases & secret guards in memory.                     // | || [A.3] DOC_PF    ||
func PreflightWorkspace() error {                                                                                    // | || [A.3] FN_PF     ||
    if !VerifyWorkspaceCalipers() {                                                                                  // | || [A.3] CAL_CHK   ||
        return errors.New("workspace preflight failed: static caliper bounds drifted")                               // | || [A.3] CAL_ERR   ||
    }                                                                                                                // | || [A.3] CAL_END   ||
    td, ok := parseTrackDirName("<TRACK 0> : {Silicon, Boot & Hardware Probes}", "/tmp/ws")                          // | || [A.3] PAR_OK    ||
    if !ok || td.ID != "t0" || td.Alias != "track0" {                                                                // | || [A.3] CHK_PAR   ||
        return errors.New("workspace preflight failed: track dir parser drifted")                                    // | || [A.3] ERR_PAR   ||
    }                                                                                                                // | || [A.3] END_PAR   ||
    if ValidateAliasName("track0") != nil || ValidateAliasName("bad:0") == nil ||                                    // | || [A.3] CHK_VAN   ||
        ValidateAliasName("../escape") == nil {                                                                      // | || [A.3] CHK_TRV   ||
        return errors.New("workspace preflight failed: alias sanitizer drifted")                                     // | || [A.3] ERR_VAN   ||
    }                                                                                                                // | || [A.3] END_VAN   ||
    if !IsPlaceholderSecret("") || !IsPlaceholderSecret("<API_KEY>") ||                                              // | || [A.3] CHK_PL1   ||
        !IsPlaceholderSecret("YOUR_TOKEN_HERE") || IsPlaceholderSecret("live_val_987654") {                          // | || [A.3] CHK_PL2   ||
        return errors.New("workspace preflight failed: placeholder secret guard drifted")                            // | || [A.3] ERR_PL    ||
    }                                                                                                                // | || [A.3] END_PL    ||
    if !IsSecretEnvKey("GEMINI_API_KEY") || !IsSecretEnvKey("GITHUB_TOKEN") ||                                       // | || [A.3] CHK_SK1   ||
        IsSecretEnvKey("OMNI_FORCE") {                                                                               // | || [A.3] CHK_SK2   ||
        return errors.New("workspace preflight failed: secret env key classifier drifted")                           // | || [A.3] ERR_SK    ||
    }                                                                                                                // | || [A.3] END_SK    ||
    if _, ok := LookupConfigEnv("GEMINI_API_KEY"); ok {                                                              // | || [A.3] CHK_LCE   ||
        return errors.New("workspace preflight failed: LookupConfigEnv leaked secret key")                           // | || [A.3] ERR_LCE   ||
    }                                                                                                                // | || [A.3] END_LCE   ||
    return nil                                                                                                     // ==| || [A.3] PF_OK     ||
}                                                                                                                    // | || [A.3] PF_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Signal Triad, T4 Interlock & DAR_MAP | Z=0 EMERGENCE ]----------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Runs `WorkspaceTriadGate()` (Catch/Throw/Tripwire +1/0/-1/NULL) & maps `DAR_MAP 1..4` coords.       | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`StatusHalt`) on preflight breach before Block 5 snapshots inspect the filesystem.    | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Evaluates `PreflightWorkspace()` (HALT), corridor bounds (ROLLBACK), MIN cap (AWAIT), else PROCEED. | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Quad-State Signal Triad Gate (`WorkspaceTriadGate`) ]---------------------------------------------- | || [A.4.1] TRIAD_FN||
// WorkspaceTriadGate gates Block 5 execution through preflight tripwires and corridor bounds.                       // | || [A.4] DOC_TG    ||
func WorkspaceTriadGate(capVal uint32) StatusCode {                                                                  // | || [A.4] FN_TG     ||
    if PreflightWorkspace() != nil {                                                                                 // | || [A.4] GATE_WIRE ||
        return StatusHalt                                                                                            // | || [A.4] RET_HALT  ||
    }                                                                                                                // | || [A.4] END_WIRE  ||
    if WorkspaceBoundsProbe(capVal) != StatusProceed {                                                               // | || [A.4] THROW_CHK ||
        return StatusRollback                                                                                        // | || [A.4] RET_RBK   ||
    }                                                                                                                // | || [A.4] END_THW   ||
    if capVal == WorkspaceFallbackMinCap {                                                                           // | || [A.4] AWAIT_CHK ||
        return StatusAwait                                                                                           // | || [A.4] RET_AWAIT ||
    }                                                                                                                // | || [A.4] END_AW    ||
    return StatusProceed                                                                                           // ==| || [A.4] RET_PRO   ||
}                                                                                                                    // | || [A.4] TG_END    ||
// || | ---[ A.4.2: DAR Fault-Localization Table (DAR_MAP 1..4) ]------------------------------------------------------ | || [A.4.2] DAR_MAP ||
// || | DAR_MAP 1: sec=A.1 -> target=ws_calipers | fix=restore O.3..O.4 Rev 5, bit/trit ladder & corridor pins          | || [A.4.2] DAR_1   ||
// || | DAR_MAP 2: sec=A.2 -> target=ws_bounds | fix=pass capacity inside [WorkspaceFallbackMinCap ..= WorkspaceMaxCap] | || [A.4.2] DAR_2   ||
// || | DAR_MAP 3: sec=A.3 -> target=ws_guards | fix=repair B.1 track parser, B.2 alias guard & B.4 env secret guards   | || [A.4.2] DAR_3   ||
// || | DAR_MAP 4: sec=A.4 -> target=ws_triad | fix=verify WorkspaceTriadGate fails closed on preflight drift           | || [A.4.2] DAR_4   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Proof Sheet Synthesis (Live VALID / SOUND -> AUDIT --> CLOSING) | Z=0 PROOF_SHEET ]------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes `A.1..A.4` workspace verdicts into a unified Block 4 Proof Sheet.                       | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Anchors Block 5 `PROOF_CARD` directly to audited calipers, alias guards & env-secret checks.        | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Records static section states and hands control cleanly across the Audit --> Closing airlock.       | || [A.5] DOC_HOW   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms path discovery, alias safety & secret guards hold with zero stray disk files. : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs `VerifyWorkspaceCalipers()` with in-memory track parser, alias sanitizer & : || [A.6] INTERMED  ||
// ||   :   `IsPlaceholderSecret`/`LookupConfigEnv` assertions under `go_audit.pkg` ahead of Block 5 snapshots.         : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Non-destructive Go QA bench verified under 4-tier `go test -race` and   : || [A.6] ENGINE    ||
// ||   :   locked by `WorkspaceTriadGate()` with 4x4 coverage and explicit `DAR_MAP 1..4` localization pointers.       : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]     : `DiscoverWorkspaceSnapshot()`, `IsWorkspaceReady()` & `WorkspaceStatus()`.                 | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT]  : 4 safe-stop T4 positions (`POS_1..POS_4`) & downstream `runner`/test consumers.            | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]   : `PROOF_CARD` binding + canonical `WorkspaceModuleID` identity constant.                    | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]   : Tri-Audience WHY, `@closing_contract` (`go_closing.pkg`) & 4 witness clauses.              | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS]  : Outward derived 3rd Scripture key (`Jeremiah 50:37`) sealed cleanly inside Sanctuary.      | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] Audited Workspace Snapshot & Readiness Handshake | Z=0 PLAY ]-----------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Publishes `DiscoverWorkspaceSnapshot()`, `IsWorkspaceReady()` & `WorkspaceStatus()`.                | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Gates filesystem discovery behind Block 4 caliper, alias & process-env secret-guard checks.         | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Runs `WorkspaceTriadGate` before `DiscoverRoot`/`DiscoverTracks` and exposes boolean readiness.     | || [C.1] DOC_HOW   ||
// DiscoverWorkspaceSnapshot validates preflight gates before returning workspace root and tracks.                   // | || [C.1] DOC_EX    ||
func DiscoverWorkspaceSnapshot(startDir string) (string, []TrackDir, error) {                                        // | || [C.1] FN_EX     ||
    st := WorkspaceTriadGate(WorkspaceIdealCap)                                                                      // | || [C.1] EX_GATE   ||
    if st != StatusProceed && st != StatusAwait {                                                                    // | || [C.1] CHK_ST    ||
        return "", nil, ErrWorkspaceNotFound                                                                         // | || [C.1] RET_STERR ||
    }                                                                                                                // | || [C.1] END_CHK   ||
    root, err := DiscoverRoot(startDir)                                                                              // | || [C.1] CALL_ROOT ||
    if err != nil {                                                                                                  // | || [C.1] CHK_RERR  ||
        return "", nil, err                                                                                          // | || [C.1] RET_RERR  ||
    }                                                                                                                // | || [C.1] END_RERR  ||
    tracks, err := DiscoverTracks(root)                                                                              // | || [C.1] CALL_TRK  ||
    return root, tracks, err                                                                                         // | || [C.1] RET_SNAP  ||
}                                                                                                                    // | || [C.1] EX_END    ||
// IsWorkspaceReady returns true when PreflightWorkspace() passes without errors.                                    // | || [C.1] DOC_RDY   ||
func IsWorkspaceReady() bool {                                                                                       // | || [C.1] FN_RDY    ||
    return PreflightWorkspace() == nil                                                                               // | || [C.1] RDY_RET   ||
}                                                                                                                    // | || [C.1] RDY_END   ||
// WorkspaceStatus returns "READY" or "UNAVAILABLE" for startup health handshakes.                                   // | || [C.1] DOC_STS   ||
func WorkspaceStatus() string {                                                                                      // | || [C.1] FN_STS    ||
    if IsWorkspaceReady() {                                                                                          // | || [C.1] STS_CHK   ||
        return "READY"                                                                                               // | || [C.1] STS_OK    ||
    }                                                                                                                // | || [C.1] STS_END   ||
    return "UNAVAILABLE"                                                                                             // | || [C.1] STS_BAD   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Quad-State T4 Safe-Stop Positions (+1 / 0 / -1 / NULL) | Z=0 T4_SWITCH ]---------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Defines the 4 T4 exit states and downstream consumers for `workspace.go`.                           | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps root discovery, symlink alias isolation, and process-env secret guards strictly bounded.      | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Maps `+1`, `0`, `-1`, and `NULL` cleanly across `runner` and 4-tier Clean Water Filter suites.      | || [C.2] DOC_HOW   ||
// || | - proceed  : +1:PROCEED  ( Root & Track dirs discovered; aliases safe; process-env secret guards active )       | || [C.2.1] POS_1   ||
// || | - await    : 0:AWAIT     ( Healthy MIN-cap fallback waiting on host tool discovery with zero disk mutation )    | || [C.2.1] POS_2   ||
// || | - rollback : -1:ROLLBACK ( Invalid colon/traversal alias name, placeholder secret, or missing root caught )     | || [C.2.1] POS_3   ||
// || | - halt     : NULL:HALT   ( Static caliper drift, alias containment escape, or secret-guard breach locks shut )  | || [C.2.1] POS_4   ||
// || | - batons   : internal/runner | cmd/omni | tests/{common,functional,unit,integrated}                             | ||[C.2.1] CONSUMERS||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card Binding & Module Identity Seal | Z=0 SEAL ]----------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 `PROOF_SHEET` to `PROOF_CARD` and publishes `WorkspaceModuleID`.                      | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Provides deterministic provenance and module identity for Track 7 audits and tests.                 | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - References `A.5` proof verdict and exports constant dot-separated package ID string.                | || [C.3] DOC_HOW   ||
// || | PROOF_CARD: proof_sheet_ref=A.5 | verdict=+1:PROCEED | validity=VALID | soundness=SOUND | env_only=true | deps=0| || [C.3] CARD      ||
// WorkspaceModuleID publishes the canonical dot-separated workspace package ID.                                     // | || [C.3] DOC_ID    ||
const WorkspaceModuleID string = "omnicode.track7.infra.omni.workspace"                                              // | || [C.3] SEAL_ID   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Tri-Audience WHY, Closing Contract & 4 Witness Clauses | Z=0 COMMIT ]-------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Locks closing commitment contract and all 4 T4 witness statements inside Block 5 Sanctuary.         | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Satisfies `closing.rs` 5/5 `+1:STANDARD` verification and binds outward behavior honestly.          | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Declares closing contract fields (`go_closing.pkg`) and `witness_proceed..witness_halt` clauses.    | || [C.4] DOC_HOW   ||
// ||   + - [ Tri-Audience WHY, @closing_contract & Witness Clauses | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - -+ || [C.4] Z=-1 BOX  ||
// ||   : For Everyday Builders: Exposes safe folder discovery, clean aliases & placeholder-key blocking automatically. : || [C.4] HUMAN     ||
// ||   : For Intermediate Developers: Publishes `DiscoverWorkspaceSnapshot`, `LookupSecretEnv`, `LookupConfigEnv` &    : || [C.4] INTERMED  ||
// ||   :   readiness probes strictly in memory with zero disk `.env` / `keys.env` file parsing.                        : || [C.4] INTERMED+ ||
// ||   : For Systems Programmers & Consumers: Pins `IsWorkspaceReady`, `WorkspaceStatus`, ID & zero-dep guarantees.    : || [C.4] ENGINE    ||
// ||   : @closing_contract class=go_closing.pkg | audience=tri | schema_tier=standard | archetype=go_closing           : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | t4_positions=4 | third_key=true | zero_deps=true   : || [C.4] CONTR_2   ||
// ||   : @closing_contract+ cgo=false | no_leak=true                                                                   : || [C.4] CONTR_3   ||
// ||   : witness_proceed: Workspace root, Track dirs, contained aliases & process-env secret guards verify cleanly.    : || [C.4] WIT_PRO   ||
// ||   : witness_await: MIN-cap standby and read-only host probes report cleanly with zero disk writes.                : || [C.4] WIT_AWT   ||
// ||   : witness_rollback: Traversal aliases, placeholder secrets, or missing workspace roots reject fail-closed.      : || [C.4] WIT_RBK   ||
// ||   : witness_halt: Broken workspace calipers or secret-guard regression lock preflight closed before discovery.    : || [C.4] WIT_HLT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// || +---[ C.5: [WITNESS] Outward 3rd Key Witness (Derived from M.7) | Z=-1 SANCTUARY ]--------------------------------+ || [C.5] THIRD_KEY ||
// || | DOC: WHAT - Carries the ALGO-02 derived 3rd Scripture key anchoring outward stewardship to Block 1 M.7.         | || [C.5] DOC_WHAT  ||
// || | DOC: WHY  - Completes the triadic witness chain (`KJV=0 + WEB=+1 -> 3rd Key`) verified by `omnicheck seal`.     | || [C.5] DOC_WHY   ||
// || | DOC: HOW  - Populated deterministically by `omnicheck seal` from Block 1 M.7 witnesses.                         | || [C.5] DOC_HOW   ||
// ||   + - [ SCRIPTURE:THIRD:KEY | DERIVED FROM BLOCK 1 M.7 WITNESSES ] - - - - - - - - - - - - - - - - - - - - - - - -+ || [C.5] Z=-1 BOX  ||
// ||   : @scripture_third_key Jeremiah 50:37 (open:WEB) [C83.38[-00-+]]                                                : || [C.5] THIRD_REF ||
// ||   :   "A sword is on their horses, and on their chariots, and on all the mixed people                             : || [C.5] THIRD_TXT ||
// ||   :   who are in the midst of her; and they shall become as women: a sword is on her                              : || [C.5] THIRD_TX2 ||
// ||   :   treasures, and they shall be robbed."                                                                       : || [C.5] THIRD_TX3 ||
// ||   :   Triadic origin: [C77.87[0--+-]] + [C22.75[-++0-]] -> [C83.38[-00-+]]                                        : || [C.5] ANCHOR    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.5] END       ||
// +======================================================================================================================+===================+
