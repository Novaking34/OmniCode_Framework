// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 7 Autonomic Conductor Runner     | [Z:+1] METADATA || [Z:+1] METADATA ||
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
// || | @file          <TRACK 7> : {Toolchain, Validation, Ops & Publishing}/infra/omni/internal/runner/runner.go       | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track7.infra.omni.runner                                                                | || [M.2] ID        ||
// || | @group         track7.infra.omni                                                                                | || [M.2] GROUP     ||
// || | @layer         Track 7 Layer 3 - Toolchain Autonomic Nervous System Conductor                                   | || [M.2] LAYER     ||
// || | @archetype     go_pkg | operational | std_only | zero_deps | cgo_disabled | tier_1_working                      | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> <conductor> [ go_runner_core ] | Option A 143+1 LF = 144 B                              | || [M.2] ONTOLOGY  ||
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
// || | @role          Dispatch Status, Alias, Elastic CMake/Ninja, Cargo, Go, Scaffold, Era, Format, Seal & Gate Verbs | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; 5/5 +1:STANDARD Target)                                       | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | Go 1.26.8 stdlib-only | CGO_ENABLED=0 | static_binary                                | || [M.5] PROFILE   ||
// || | @scale         O(P + N) over command pipeline steps and discovered Track 0/7 files                              | || [M.5] SCALE     ||
// || | @format        go_vault_package                                                                                 | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-trit <=> Option A 143+1 LF = 144 B                                 | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=16 | IDEAL=64 | MAX=256                                                     | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain lang:go pkg:runner ninja:cached ram_elastic:true cgo:false zero_deps:true       | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: workspace + presets + concurrency | out: cmd/omni + tests/{common,functional,unit,int,sys}   | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; 80 banner).    | || [M.6] INVAR 1   ||
// || |                2. Injects `CARGO_TARGET_DIR=<wsRoot>/target` and RAM-elastic `--parallel`/`-j` caps cleanly.    | || [M.6] INVAR 2   ||
// || |                3. Reconfigures CMake only on missing cache, `--reconfigure`, or colon-bearing `CMAKE_HOME`.     | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Proverbs 25:13                                                                                 : || [KJV 0] ANCHOR  ||
// ||   :   "As the cold of snow in the time of harvest, so is a faithful messenger to them that send him: for he       : || [KJV 0] TXT     ||
// ||   :   refresheth the soul of his masters." [C70.116[00-++]]                                                       : || [KJV 0] TXT+    ||
// ||   : @scripture_web Proverbs 13:17                                                                                 : || [WEB +1] LIGHT  ||
// ||   :   "A wicked messenger falls into trouble, but a trustworthy envoy gains healing." [C68.240[++++-]]            : || [WEB +1] TXT    ||
// ||   :   Coordinates: [C70.116[00-++]] (Proverbs 25:13) | [C68.240[++++-]] (Proverbs 13:17) dual-witness anchor      : || [M.7] ANCHOR    ||
// ||   : @principle     A faithful runner dispatches exact cached steps with zero path drift or stale rebuilds.        : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:b7d87865dec891c1c2309c29:d2a97d2495abe8a24bf76ce369af07c27f7e11acb8420d55      : || [SEAL] ALGO-02  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Turns multi-line CMake, Cargo, Go, scaffold, Wi-Fi, Era, format, seal & gate tasks   : || [M.8] HUMAN     ||
// ||   :     into short, predictable commands (`omni status`, `omni build t7`, `omni scaffold-audit`, `omni gate t7`). : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Routes 14 Track 7 test rungs (`omnicheck`, `omniscaffold`, 4 Go `-race` suites): || [M.8] INTERMED  ||
// ||   :     5 Track 7 lint rungs, 20 ops/era verbs, `OMNI_FORCE=1`, and passthrough `ExtraArgs` cleanly.              : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Serves as the CPI-SI autonomic nerve across Track 0 and 7,            : || [M.8] ENGINE    ||
// ||   :     eliminating Ninja rebuild loops via colon-free aliases, RAM-elastic pools, and earned slice batons.       : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=go_metadata.pkg | modules=10 | tags=24 | seal=V2 | zero_deps=true | no_leak=true : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard                                                       : || [M.9] CONTR_2   ||
// ||   : Identity, 0-dep Go boundary & ALGO-02 witness locked; yielding Static Hemisphere X to Block 2 Opening.        : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | IMPORTS, PINS & COMMAND TYPES    | [Z:+1] OPENING  || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Imports | O.2 Status | O.3 Pins | O.4 Corridor | O.5 Types | O.6 Gate           || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Core Runner Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]---------------+ || [REQ] O.0 INDEX ||
// || | - [class]  go_opening.pkg : Core `package runner` file parsing flags, caching CMake & dispatching Track 0/7.    | || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] Package & Imports  : Pure Go 1.26 stdlib + internal `presets` & `workspace` packages only.     | || [O.0] ITEM_1    ||
// || | - [O.2]    [REQ] Status & Exits     : Quad-state `StatusCode` (-2..-1..0..+1) & POSIX exit constants (0/1/2).   | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Geometry & Rev     : Immutable Rev 5 & bit/trit ladder constants matching sibling Go files.    | || [O.0] ITEM_3    ||
// || | - [O.4]    Elastic Corridor         : MIN=16 / IDEAL=64 / MAX=256 bounds for Block 4 triad verification.        | || [O.0] ITEM_4    ||
// || | - [O.5..6] Types, Model & Gate      : `Options` (incl. `ExtraArgs`), `Context`, Tri-Audience & Intake Gate.     | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Package Identity & Pure Go Stdlib Imports | Z=0 THRESHOLD ]--------------------------------------------+ || [REQ] O.1 IMPORT||
// || | DOC: WHAT - Declares `package runner` with pure Go stdlib I/O, exec, strconv & internal preset/workspace pkgs.  | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Preserves zero-external-dependency & `CGO_ENABLED=0` static binary guarantees across all commands.  | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Imports only Go standard library packages and sibling internal packages from `infra/omni`.          | || [O.1] DOC_HOW   ||
// Package runner executes cached Track build, test, analyze, format, seal & gate flows.                             // | || [O.1] DOC_PKG   ||
package runner                                                                                                       // | || [O.1] PKG_DECL  ||
import (                                                                                                             // | || [O.1] IMP_OPEN  ||
    "bytes"                                                                                                          // | || [O.1] STD_BYT   ||
    "errors"                                                                                                         // | || [O.1] STD_ERR   ||
    "fmt"                                                                                                            // | || [O.1] STD_FMT   ||
    "io"                                                                                                             // | || [O.1] STD_IO    ||
    "io/fs"                                                                                                          // | || [O.1] STD_FS    ||
    "os"                                                                                                             // | || [O.1] STD_OS    ||
    "os/exec"                                                                                                        // | || [O.1] STD_EXEC  ||
    "path/filepath"                                                                                                  // | || [O.1] STD_PATH  ||
    "sort"                                                                                                           // | || [O.1] STD_SORT  ||
    "strconv"                                                                                                        // | || [O.1] STD_SCV   ||
    "strings"                                                                                                        // | || [O.1] STD_STR   ||
    "time"                                                                                                           // | || [O.1] STD_TIME  ||
    "omnicode/track7/infra/omni/internal/presets"                                                                    // | || [O.1] INT_PRE   ||
    "omnicode/track7/infra/omni/internal/workspace"                                                                  // | || [O.1] INT_WS    ||
)                                                                                                                    // | || [O.1] IMP_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Quad-State Status Sentinels & CLI Exit Constants | Z=0 SENTINELS ]-------------------------------------+ || [O.2] CONSTS    ||
// || | DOC: WHAT - Locks quad-state T4 `StatusCode`, POSIX exit constants (0/1/2) & `ErrUnknownCommand`.               | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Unifies CLI error routing and Block 4 DAR verdicts across `runner.go`, `commands_ext.go` & pools.   | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Declares typed int8 status sentinels, integer exit codes & exported sentinel error value.           | || [O.2] DOC_HOW   ||
// StatusCode captures Block 4 DAR verdicts prior to runner command dispatch.                                        // | || [O.2] DOC_SC    ||
type StatusCode int8                                                                                                 // | || [O.2] TYPE_SC   ||
const (                                                                                                              // | || [O.2] CONST_B   ||
    StatusHalt     StatusCode = -2                                                                                   // | || [O.2] HALT      ||
    StatusRollback StatusCode = -1                                                                                   // | || [O.2] ROLLBACK  ||
    StatusAwait    StatusCode = 0                                                                                    // | || [O.2] AWAIT     ||
    StatusProceed  StatusCode = 1                                                                                    // | || [O.2] PROCEED   ||
    ExitProceed    int        = 0                                                                                    // | || [O.2] EX_OK     ||
    ExitRollback   int        = 1                                                                                    // | || [O.2] EX_RBK    ||
    ExitUsage      int        = 2                                                                                    // | || [O.2] EX_USE    ||
)                                                                                                                    // | || [O.2] CONST_E   ||
var ErrUnknownCommand = errors.New("unknown omni subcommand")                                                        // | || [O.2] ERR_CMD   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Option A Geometry & ABI Revision Pins | Z=0 PINS ]-------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Pins Rev 5 ABI revision and 16..64-bit <=> 8..32-trit width ladder constants.                       | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives Block 4 `VerifyRunnerCalipers()` exact compile-time anchors for drift detection.              | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Declares exported uint32 constants matching sibling `commands_ext.go` & `concurrency.go` pins.      | || [O.3] DOC_HOW   ||
const (                                                                                                              // | || [O.3] PINS_B    ||
    RunnerInterfaceRev uint32 = 5                                                                                    // | || [O.3] REV5      ||
    RunnerWordMinBits  uint32 = 16                                                                                   // | || [O.3] BITS_MIN  ||
    RunnerWordMaxBits  uint32 = 64                                                                                   // | || [O.3] BITS_MAX  ||
    RunnerTritMinLanes uint32 = 8                                                                                    // | || [O.3] TRIT_MIN  ||
    RunnerTritMaxLanes uint32 = 32                                                                                   // | || [O.3] TRIT_MAX  ||
)                                                                                                                    // | || [O.3] PINS_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Elastic Fallback Corridor (MIN / IDEAL / MAX) | Z=0 ENVELOPE ]-----------------------------------------+ || [O.4] ENVELOPE  ||
// || | DOC: WHAT - Declares MIN=16, IDEAL=64, MAX=256 & buffer capacity corridor constants for Block 4 triad checks.   | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps runner audit corridor bounds uniform across every Track 7 `infra/omni` package file.          | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Sets immutable corridor pins read directly by Block 4 `RunnerBoundsProbe()` & `RunnerTriadGate()`.  | || [O.4] DOC_HOW   ||
const (                                                                                                              // | || [O.4] ENV_B     ||
    RunnerFallbackMinCap uint32 = 16                                                                                 // | || [O.4] MIN=16    ||
    RunnerIdealCap       uint32 = 64                                                                                 // | || [O.4] IDEAL=64  ||
    RunnerMaxCap         uint32 = 256                                                                                // | || [O.4] MAX=256   ||
    RunnerBufferCap      uint32 = 64                                                                                 // | || [O.4] BUF=64    ||
)                                                                                                                    // | || [O.4] ENV_E     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// || +---[ O.5: Parsed Options, Context & Tri-Audience Projection | Z=0 TYPES ]----------------------------------------+ || [O.5] TYPES     ||
// || | DOC: WHAT - Defines CLI `Options` (incl. `Jobs` & `ExtraArgs`) and discovered runtime `Context` struct.         | || [O.5] DOC_WHAT  ||
// || | DOC: WHY  - Keeps CLI flag state and discovered workspace handles strictly typed ahead of Block 3 dispatch.     | || [O.5] DOC_WHY   ||
// || | DOC: HOW  - Exports `Options` and `Context` structs populated by `ParseArgs()` and `openContext()`.             | || [O.5] DOC_HOW   ||
// Options configures CLI execution flags parsed across `omni` invocations.                                          // | || [O.5] DOC_OPT   ||
type Options struct {                                                                                                // | || [O.5] TYPE_OPT  ||
    Command     string                                                                                               // | || [O.5] OPT_CMD   ||
    Target      string                                                                                               // | || [O.5] OPT_TGT   ||
    SubArg      string                                                                                               // | || [O.5] OPT_SUB   ||
    ExtraArgs   []string                                                                                             // | || [O.5] OPT_EXT   ||
    Preset      string                                                                                               // | || [O.5] OPT_PRE   ||
    Label       string                                                                                               // | || [O.5] OPT_LBL   ||
    StartDir    string                                                                                               // | || [O.5] OPT_DIR   ||
    Jobs        int                                                                                                  // | || [O.5] OPT_JOBS  ||
    DryRun      bool                                                                                                 // | || [O.5] OPT_DRY   ||
    Verbose     bool                                                                                                 // | || [O.5] OPT_VRB   ||
    Reconfigure bool                                                                                                 // | || [O.5] OPT_REC   ||
    WriteFmt    bool                                                                                                 // | || [O.5] OPT_WRT   ||
    Release     bool                                                                                                 // | || [O.5] OPT_REL   ||
    NoTools     bool                                                                                                 // | || [O.5] OPT_NOTL  ||
    Force       bool                                                                                                 // | || [O.5] OPT_FRC   ||
}                                                                                                                    // | || [O.5] OPT_END   ||
// Context bundles discovered workspace state, manifest, stdout/stderr, and CLI options.                             // | || [O.5] DOC_CTX   ||
type Context struct {                                                                                                // | || [O.5] TYPE_CTX  ||
    Root     string                                                                                                  // | || [O.5] CTX_ROOT  ||
    Manifest presets.Manifest                                                                                        // | || [O.5] CTX_MAN   ||
    Tracks   map[string]workspace.TrackDir                                                                           // | || [O.5] CTX_TRKS  ||
    Opts     Options                                                                                                 // | || [O.5] CTX_OPTS  ||
    Out      io.Writer                                                                                               // | || [O.5] CTX_OUT   ||
    ErrOut   io.Writer                                                                                               // | || [O.5] CTX_ERR   ||
}                                                                                                                    // | || [O.5] CTX_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.5] END       ||
// ||   + - [ O.5b: Tri-Audience Mental Model | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Sets pure stdlib imports, exit codes, and CLI flags upfront before any tool runs.      : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Locks `Options` (incl. passthrough `ExtraArgs` & `Force`), `Context`, and POSIX  : || [O.5] INTERMED  ||
// ||   :   exit constants cleanly inside Block 2 ahead of Block 3 parsing, Track 0/7 builds, and Block 5 dispatch.     : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Isolates Static Hemisphere X contracts ahead of Block 3 orchestration.  : || [O.5] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=go_opening.pkg | archetype=operational | wx_safe=true | zero_deps=true | cgo=false      : || [O.6] POSTURE   ||
// ||   : @intake_posture+ python=false | width_ceiling=143 | record_bytes=144 | no_leak=true | audience=tri            : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ schema_tier=standard                                                                         : || [O.6] POSTURE2  ||
// ||   : Equilibrium Confirmed: All runner option flags, exit codes, and pure stdlib imports locked at t = 0.          : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Subcommand Engine & Cache Controller     | [Z:+1] BODY     || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org | [B.1] Args & Context | [B.2] Cache & Exec | [B.3] Commands | [B.4] WHY & Contract         || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart & Structural Flow (class=go_body.pkg | B.0 -> B.1..B.4) | Z=0 NAVIGATION MAP ]------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   Args & Context : `ParseArgs()` (incl. `ExtraArgs` & `OMNI_FORCE`), `openContext`, targets.   | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Cache & Exec   : `NeedsCMakeConfigure()`, elastic `runCMakeBuild()`, `runCmd()` helpers.     | || [B.0] ITEM_2    ||
// || | - [B.3] <Triangle> Subcommands    : `status`, `alias`, `env`, `build`, 14-rung `test`, 5-rung `lint`, `gate`.   | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   WHY & Contract : Zero-rebuild cache discipline & `@body_contract` yielding cleanly to Audit. | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Argument Parsing, Help Text & Context Resolution | Z=0 PARSE ]--------------------------------+ || [B.1] ARGS      ||
// || | DOC: WHAT - Prints usage help, parses POSIX CLI flags (incl. `-j`/`--jobs`) & discovers workspace/presets.      | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Rejects malformed flags or non-positive job counts before touching any filesystem or build tool.    | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Scans `args` deterministically in `ParseArgs()` and resolves Track dirs + manifest in `openContext`.| || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Help Printer, Positive-Job Validator & POSIX Argument Parser ]------------------------------------- | || [B.1.1] PARSE   ||
func writeHelp(out io.Writer) {                                                                                      // | || [B.1] FN_HLP    ||
    _, _ = fmt.Fprintln(out, "omni -- Track 7 Autonomic Toolchain Conductor (0-dep Go 1.26)")                        // | || [B.1] HLP_1     ||
    _, _ = fmt.Fprintln(out, "Usage: omni [flags] <command> [target]")                                               // | || [B.1] HLP_2     ||
    _, _ = fmt.Fprintln(out, "Commands:")                                                                            // | || [B.1] HLP_3     ||
    _, _ = fmt.Fprintln(out, "  status                Show workspace, tools, aliases & cache")                       // | || [B.1] HLP_4     ||
    _, _ = fmt.Fprintln(out, "  alias [list|sync|clean] Inspect, sync, or clean target/.aliases/")                   // | || [B.1] HLP_5     ||
    _, _ = fmt.Fprintln(out, "  env                   Print resolved paths & toolchain env")                         // | || [B.1] HLP_6     ||
    _, _ = fmt.Fprintln(out, "  build [t0|t7|all]     Build Track via cached CMake/Cargo/Go")                        // | || [B.1] HLP_7     ||
    _, _ = fmt.Fprintln(out, "  test [t0|t7|all]      Run CTest, Cargo & Go -race suites")                           // | || [B.1] HLP_8     ||
    _, _ = fmt.Fprintln(out, "  lint [t0|t7|all]      Run Clippy -D warnings, go vet & audit")                       // | || [B.1] HLP_9     ||
    _, _ = fmt.Fprintln(out, "  fmt [t0|t7|all]       Check or repair Option A 143-col formatting")                  // | || [B.1] HLP_10    ||
    _, _ = fmt.Fprintln(out, "  seal [t0|t7|all]      Verify ALGO-02 V2 seals across files")                         // | || [B.1] HLP_11    ||
    _, _ = fmt.Fprintln(out, "  track [t0|t7|all]     Run full omnicheck track directory audit")                     // | || [B.1] HLP_12    ||
    _, _ = fmt.Fprintln(out, "  playtest [t0]         Run Track 0 track0_playtest live harness")                     // | || [B.1] HLP_13    ||
    _, _ = fmt.Fprintln(out, "  watchman              Run Track 0 track0_watchman sentinel")                         // | || [B.1] HLP_13A   ||
    _, _ = fmt.Fprintln(out, "  bare-metal            Check Track 0 no_std bare_metal target")                       // | || [B.1] HLP_13B   ||
    _, _ = fmt.Fprintln(out, "  ctest [label]         Build & run Track 0 CTest (optional label)")                   // | || [B.1] HLP_13C   ||
    _, _ = fmt.Fprintln(out, "  ctest-t7 [label]      Build & run Track 7 10-probe CTest matrix")                    // | || [B.1] HLP_13C2  ||
    _, _ = fmt.Fprintln(out, "  cmake [audit|gcc|clang|release|t7-*] Audit 10-Floor House/preset")                   // | || [B.1] HLP_13D   ||
    _, _ = fmt.Fprintln(out, "  bios [audit|sync]     Audit CPI-SI BIOS or sync ![.agents] mirror")                  // | || [B.1] HLP_13E   ||
    _, _ = fmt.Fprintln(out, "  links [check|sync|test] Manage static .links/ GitHub atlas")                         // | || [B.1] HLP_13E2  ||
    _, _ = fmt.Fprintln(out, "  bridge [status|sync|pull|outbox|test] Drive WAL bridge ops")                         // | || [B.1] HLP_13E3  ||
    _, _ = fmt.Fprintln(out, "  pdf [audit|export]    Verify or export NotebookLM PDF packs")                        // | || [B.1] HLP_13E4  ||
    _, _ = fmt.Fprintln(out, "  mode-b                Run isolated Mode B Rust test check")                          // | || [B.1] HLP_13E5  ||
    _, _ = fmt.Fprintln(out, "  cloud [status|audit|calibrate] Run agy_cloud_setup.sh ops")                          // | || [B.1] HLP_13E6  ||
    _, _ = fmt.Fprintln(out, "  airlock-pickup [status|pickup|tunnel|install-systemd] Pickup ops")                   // | || [B.1] HLP_13E7  ||
    _, _ = fmt.Fprintln(out, "  tui [status|self-audit] Inspect CPI-SI TUI workbench posture")                       // | || [B.1] HLP_13E8  ||
    _, _ = fmt.Fprintln(out, "  scaffold [args...]    Invoke Track 7 omniscaffold stamper")                          // | || [B.1] HLP_13E9  ||
    _, _ = fmt.Fprintln(out, "  scaffold-list [fam]   List 43 omniscaffold profiles & families")                     // | || [B.1] HLP_13EA  ||
    _, _ = fmt.Fprintln(out, "  scaffold-audit        Run omniscaffold self-audit & rust audit")                     // | || [B.1] HLP_13EB  ||
    _, _ = fmt.Fprintln(out, "  scaffold-test         Run omniscaffold Cargo 4-stage test suite")                    // | || [B.1] HLP_13EC  ||
    _, _ = fmt.Fprintln(out, "  systemd-audit         Audit Track 7 infra/systemd units")                            // | || [B.1] HLP_13ED  ||
    _, _ = fmt.Fprintln(out, "  yaml-audit            Audit .github/workflows YAML files")                           // | || [B.1] HLP_13EE  ||
    _, _ = fmt.Fprintln(out, "  modelfile-audit       Audit .[open-source-era]/modelfiles/*")                        // | || [B.1] HLP_13EF  ||
    _, _ = fmt.Fprintln(out, "  wifi-status           Show NetworkManager 4-tier Wi-Fi status")                      // | || [B.1] HLP_13EG  ||
    _, _ = fmt.Fprintln(out, "  wifi-guard [sub]      Run cpi_si_wifi_guard.sh (status|check|dry)")                  // | || [B.1] HLP_13EH  ||
    _, _ = fmt.Fprintln(out, "  era-status            Show Open-Source-Era substrate status")                        // | || [B.1] HLP_13EI  ||
    _, _ = fmt.Fprintln(out, "  era-doctor            Run Open-Source-Era doctor readiness check")                   // | || [B.1] HLP_13EJ  ||
    _, _ = fmt.Fprintln(out, "  era-tui [args...]     Launch or inspect Open-Source-Era TUI")                        // | || [B.1] HLP_13EK  ||
    _, _ = fmt.Fprintln(out, "  analyze [t0]          Run baton-staged gcc -fanalyzer + clang-tidy")                 // | || [B.1] HLP_13F   ||
    _, _ = fmt.Fprintln(out, "  verify [auto|t0|t7]   Run DAG-smart baton-gated full verification")                  // | || [B.1] HLP_13G   ||
    _, _ = fmt.Fprintln(out, "  baton [status|clean]  Inspect or clear test_batons receipts")                        // | || [B.1] HLP_13H   ||
    _, _ = fmt.Fprintln(out, "  gate [t0|t7|all]      Run full build+test+lint+track+fmt+seal")                      // | || [B.1] HLP_14    ||
    _, _ = fmt.Fprintln(out, "Flags: --dry-run --release -v --preset <n> --reconfigure --write")                     // | || [B.1] HLP_15    ||
    _, _ = fmt.Fprintln(out, "       --no-tools -f|--force|--cold -L|--label <lbl> -j|--jobs <n>")                   // | || [B.1] HLP_16    ||
}                                                                                                                    // | || [B.1] HLP_END   ||
func parsePositiveJobs(raw string) (int, error) {                                                                    // | || [B.1] FN_PJ     ||
    v, err := strconv.Atoi(strings.TrimSpace(raw))                                                                   // | || [B.1] PJ_ATOI   ||
    if err != nil || v < 1 {                                                                                         // | || [B.1] PJ_CHK    ||
        return 0, fmt.Errorf("--jobs requires an integer >= 1, got %q", raw)                                         // | || [B.1] PJ_ERR    ||
    }                                                                                                                // | || [B.1] PJ_END    ||
    return v, nil                                                                                                    // | || [B.1] PJ_OK     ||
}                                                                                                                    // | || [B.1] END_PJ    ||
                                                                                                                     // | || [B.1] SP_B1A    ||
// ParseArgs validates POSIX flags and subcommand arguments deterministically.                                       // | || [B.1] DOC_PA    ||
func ParseArgs(args []string) (Options, error) {                                                                     // | || [B.1] FN_PA     ||
    opts := Options{Target: "all", SubArg: "list"}                                                                   // | || [B.1] DEF_OPT   ||
    if v, ok := workspace.LookupConfigEnv("OMNI_FORCE"); ok && v == "1" {                                            // | || [B.1] PA_EFRC   ||
        opts.Force = true                                                                                            // | || [B.1] PA_SFRC   ||
    }                                                                                                                // | || [B.1] PA_ENDF   ||
    var pos []string                                                                                                 // | || [B.1] SL_POS    ||
    for i := 0; i < len(args); i++ {                                                                                 // | || [B.1] LP_ARG    ||
        if len(pos) == 1 {                                                                                           // | || [B.1] CHK_PAS   ||
            cmd0 := strings.ToLower(pos[0])                                                                          // | || [B.1] CMD0_LW   ||
            if cmd0 == "scaffold" || cmd0 == "era-tui" {                                                             // | || [B.1] IF_PAS    ||
                opts.ExtraArgs = append([]string{}, args[i:]...)                                                     // | || [B.1] CAP_EXT   ||
                break                                                                                                // | || [B.1] BRK_PAS   ||
            }                                                                                                        // | || [B.1] END_PAS   ||
        }                                                                                                            // | || [B.1] END_CPAS  ||
        a := args[i]                                                                                                 // | || [B.1] CUR_ARG   ||
        switch a {                                                                                                   // | || [B.1] SW_ARG    ||
        case "-h", "--help":                                                                                         // | || [B.1] FL_HLP    ||
            opts.Command = "help"                                                                                    // | || [B.1] SET_HLP   ||
            return opts, nil                                                                                         // | || [B.1] RET_HLP   ||
        case "--version", "-V":                                                                                      // | || [B.1] FL_VER    ||
            opts.Command = "version"                                                                                 // | || [B.1] SET_VER   ||
            return opts, nil                                                                                         // | || [B.1] RET_VER   ||
        case "--dry-run":                                                                                            // | || [B.1] FL_DRY    ||
            opts.DryRun = true                                                                                       // | || [B.1] SET_DRY   ||
        case "-v", "--verbose":                                                                                      // | || [B.1] FL_VRB    ||
            opts.Verbose = true                                                                                      // | || [B.1] SET_VRB   ||
        case "--reconfigure":                                                                                        // | || [B.1] FL_REC    ||
            opts.Reconfigure = true                                                                                  // | || [B.1] SET_REC   ||
        case "--write":                                                                                              // | || [B.1] FL_WRT    ||
            opts.WriteFmt = true                                                                                     // | || [B.1] SET_WRT   ||
        case "--release", "-r", "--opt":                                                                             // | || [B.1] FL_REL    ||
            opts.Release = true                                                                                      // | || [B.1] SET_REL   ||
        case "--no-tools":                                                                                           // | || [B.1] FL_NOTL   ||
            opts.NoTools = true                                                                                      // | || [B.1] SET_NOTL  ||
        case "-f", "--force", "--cold":                                                                              // | || [B.1] FL_FRC    ||
            opts.Force = true                                                                                        // | || [B.1] SET_FRC   ||
        case "-L", "--label":                                                                                        // | || [B.1] FL_LBL    ||
            if i+1 >= len(args) {                                                                                    // | || [B.1] CHK_LV    ||
                return opts, errors.New("--label requires a value")                                                  // | || [B.1] ERR_LV    ||
            }                                                                                                        // | || [B.1] END_LV    ||
            i++                                                                                                      // | || [B.1] INC_LBL   ||
            opts.Label = args[i]                                                                                     // | || [B.1] SET_LBL   ||
        case "-j", "--jobs":                                                                                         // | || [B.1] FL_JOBS   ||
            if i+1 >= len(args) {                                                                                    // | || [B.1] CHK_JV    ||
                return opts, errors.New("--jobs requires a value")                                                   // | || [B.1] ERR_JV    ||
            }                                                                                                        // | || [B.1] END_JV    ||
            i++                                                                                                      // | || [B.1] INC_JB    ||
            jVal, jErr := parsePositiveJobs(args[i])                                                                 // | || [B.1] PRS_JB    ||
            if jErr != nil {                                                                                         // | || [B.1] CHK_JE    ||
                return opts, jErr                                                                                    // | || [B.1] RET_JE    ||
            }                                                                                                        // | || [B.1] END_JE    ||
            opts.Jobs = jVal                                                                                         // | || [B.1] SET_JB    ||
        case "--preset":                                                                                             // | || [B.1] FL_PRE    ||
            if i+1 >= len(args) {                                                                                    // | || [B.1] CHK_PV    ||
                return opts, errors.New("--preset requires a value")                                                 // | || [B.1] ERR_PV    ||
            }                                                                                                        // | || [B.1] END_PV    ||
            i++                                                                                                      // | || [B.1] INC_PRE   ||
            opts.Preset = args[i]                                                                                    // | || [B.1] SET_PRE   ||
        default:                                                                                                     // | || [B.1] ARG_DEF   ||
            if strings.HasPrefix(a, "--preset=") {                                                                   // | || [B.1] EQ_PRE    ||
                opts.Preset = strings.TrimPrefix(a, "--preset=")                                                     // | || [B.1] SET_EQP   ||
                continue                                                                                             // | || [B.1] CONT_EQP  ||
            }                                                                                                        // | || [B.1] END_EQP   ||
            if strings.HasPrefix(a, "--label=") {                                                                    // | || [B.1] EQ_LBL    ||
                opts.Label = strings.TrimPrefix(a, "--label=")                                                       // | || [B.1] SET_EQL   ||
                continue                                                                                             // | || [B.1] CONT_EQL  ||
            }                                                                                                        // | || [B.1] END_EQL   ||
            if strings.HasPrefix(a, "--jobs=") {                                                                     // | || [B.1] EQ_JOB    ||
                jVal, jErr := parsePositiveJobs(strings.TrimPrefix(a, "--jobs="))                                    // | || [B.1] PRS_EQJ   ||
                if jErr != nil {                                                                                     // | || [B.1] CHK_EQJ   ||
                    return opts, jErr                                                                                // | || [B.1] RET_EQJ   ||
                }                                                                                                    // | || [B.1] END_EQJE  ||
                opts.Jobs = jVal                                                                                     // | || [B.1] SET_EQJ   ||
                continue                                                                                             // | || [B.1] CONT_EQJ  ||
            }                                                                                                        // | || [B.1] END_EQJ   ||
            if strings.HasPrefix(a, "-") {                                                                           // | || [B.1] UNK_FLG   ||
                return opts, fmt.Errorf("unknown flag: %s", a)                                                       // | || [B.1] ERR_FLG   ||
            }                                                                                                        // | || [B.1] END_UNK   ||
            pos = append(pos, a)                                                                                     // | || [B.1] ADD_POS   ||
        }                                                                                                            // | || [B.1] END_SWA   ||
    }                                                                                                                // | || [B.1] END_LPA   ||
    if len(pos) == 0 {                                                                                               // | || [B.1] NO_POS    ||
        opts.Command = "help"                                                                                        // | || [B.1] DEF_CMD   ||
        return opts, nil                                                                                             // | || [B.1] RET_NOPOS ||
    }                                                                                                                // | || [B.1] END_NP    ||
    opts.Command = strings.ToLower(pos[0])                                                                           // | || [B.1] SET_CMD   ||
    if len(pos) > 1 {                                                                                                // | || [B.1] HAS_SUB   ||
        opts.Target = strings.ToLower(pos[1])                                                                        // | || [B.1] SET_TGT   ||
        opts.SubArg = strings.ToLower(pos[1])                                                                        // | || [B.1] SET_SUB   ||
    }                                                                                                                // | || [B.1] END_SUB   ||
    if len(pos) > 2 {                                                                                                // | || [B.1] TOO_MANY  ||
        return opts, fmt.Errorf("unexpected extra positional argument: %s", pos[2])                                  // | || [B.1] ERR_POS   ||
    }                                                                                                                // | || [B.1] END_MANY  ||
    return opts, nil                                                                                                 // | || [B.1] PA_OK     ||
}                                                                                                                    // | || [B.1] PA_END    ||
                                                                                                                     // | || [B.1] SP_B1B    ||
func openContext(opts Options, out, errOut io.Writer) (*Context, error) {                                            // | || [B.1] FN_CTX    ||
    root, tracks, err := workspace.DiscoverWorkspaceSnapshot(opts.StartDir)                                          // | || [B.1] SNAP_WS   ||
    if err != nil {                                                                                                  // | || [B.1] CHK_WS    ||
        return nil, err                                                                                              // | || [B.1] RET_WSE   ||
    }                                                                                                                // | || [B.1] END_WS    ||
    presetsPath := ""                                                                                                // | || [B.1] DEF_PP    ||
    tmap := make(map[string]workspace.TrackDir, len(tracks)*2)                                                       // | || [B.1] MK_TMAP   ||
    for _, td := range tracks {                                                                                      // | || [B.1] LP_TD     ||
        tmap[td.ID] = td                                                                                             // | || [B.1] MAP_ID    ||
        tmap[td.Alias] = td                                                                                          // | || [B.1] MAP_AL    ||
        if td.ID == "t7" {                                                                                           // | || [B.1] IF_T7     ||
            presetsPath = filepath.Join(                                                                             // | || [B.1] SET_PP    ||
                td.AbsPath, "infra", "omni", "data", "presets", "presets.toml",                                      // | || [B.1] SET_PP+   ||
            )                                                                                                        // | || [B.1] SET_PPE   ||
        }                                                                                                            // | || [B.1] END_T7    ||
    }                                                                                                                // | || [B.1] END_LPTD  ||
    manifest, err := presets.LoadValidatedManifest(presetsPath)                                                      // | || [B.1] LD_MAN    ||
    if err != nil {                                                                                                  // | || [B.1] CHK_ME    ||
        return nil, err                                                                                              // | || [B.1] RET_ME    ||
    }                                                                                                                // | || [B.1] END_ME    ||
    if v, ok := workspace.LookupConfigEnv("OMNI_FORCE"); ok && v == "1" {                                            // | || [B.1] ENV_FRC   ||
        opts.Force = true                                                                                            // | || [B.1] SET_EFRC  ||
    }                                                                                                                // | || [B.1] END_EFRC  ||
    return &Context{                                                                                                 // | || [B.1] RET_CTX   ||
        Root: root, Manifest: manifest, Tracks: tmap, Opts: opts, Out: out, ErrOut: errOut,                          // | || [B.1] SET_CTX   ||
    }, nil                                                                                                           // | || [B.1] CTX_OK    ||
}                                                                                                                    // | || [B.1] OPEN_END  ||
                                                                                                                     // | || [B.1] SP_B1C    ||
func resolveTargets(target string) ([]string, error) {                                                               // | || [B.1] FN_RTGT   ||
    switch strings.ToLower(strings.TrimSpace(target)) {                                                              // | || [B.1] SW_RTGT   ||
    case "", "all":                                                                                                  // | || [B.1] CASE_ALL  ||
        return []string{"t0", "t7"}, nil                                                                             // | || [B.1] RET_ALL   ||
    case "t0", "track0", "0":                                                                                        // | || [B.1] CASE_T0   ||
        return []string{"t0"}, nil                                                                                   // | || [B.1] RET_T0    ||
    case "t7", "track7", "7":                                                                                        // | || [B.1] CASE_T7   ||
        return []string{"t7"}, nil                                                                                   // | || [B.1] RET_T7    ||
    default:                                                                                                         // | || [B.1] DEF_RTGT  ||
        return nil, fmt.Errorf("unknown track target %q (expected t0, t7, or all)", target)                          // | || [B.1] ERR_RTGT  ||
    }                                                                                                                // | || [B.1] END_SWRT  ||
}                                                                                                                    // | || [B.1] RTGT_END  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Subprocess Execution, Cache Inspection & Elastic CMake Build | Z=0 CACHE ]------------------+ || [B.2] CACHE_EX  ||
// || | DOC: WHAT - Checks CMakeCache warmth, manages colon-free aliases & runs RAM-bounded CMake/Ninja builds.         | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps incremental Ninja builds warm and caps `--parallel` safely above the 3072 MiB host reserve.   | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Parses `CMAKE_HOME_DIRECTORY` + `CMAKE_BUILD_TYPE` and injects `CARGO_TARGET_DIR` into subprocesses.| || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: CMakeCache Warmth Inspector, Alias Guard & Elastic CMake Runner ]---------------------------------- | || [B.2.1] CACHE   ||
func parseCacheKey(cacheText, keyPrefix string) string {                                                             // | || [B.2] FN_PCKEY  ||
    for _, line := range strings.Split(cacheText, "\n") {                                                            // | || [B.2] LP_CL     ||
        line = strings.TrimRight(line, "\r")                                                                         // | || [B.2] TRM_CR    ||
        if strings.HasPrefix(line, keyPrefix) {                                                                      // | || [B.2] HIT_KEY   ||
            return strings.TrimSpace(strings.TrimPrefix(line, keyPrefix))                                            // | || [B.2] RET_VAL   ||
        }                                                                                                            // | || [B.2] END_HK    ||
    }                                                                                                                // | || [B.2] END_LPCL  ||
    return ""                                                                                                        // | || [B.2] MISS_KEY  ||
}                                                                                                                    // | || [B.2] PCK_END   ||
                                                                                                                     // | || [B.2] SP_B2K    ||
func parseCacheHomeDir(cacheText string) string {                                                                    // | || [B.2] FN_PCHD   ||
    return parseCacheKey(cacheText, "CMAKE_HOME_DIRECTORY:INTERNAL=")                                                // | || [B.2] RET_HD    ||
}                                                                                                                    // | || [B.2] PCHD_END  ||
                                                                                                                     // | || [B.2] SP_B2KT   ||
func parseCacheBuildType(cacheText string) string {                                                                  // | || [B.2] FN_PCBT   ||
    return parseCacheKey(cacheText, "CMAKE_BUILD_TYPE:STRING=")                                                      // | || [B.2] RET_BT    ||
}                                                                                                                    // | || [B.2] PCBT_END  ||
                                                                                                                     // | || [B.2] SP_B2A    ||
// NeedsCMakeConfigure reports whether CMake configure is needed for colon-free incremental caching.                 // | || [B.2] DOC_NCC   ||
func NeedsCMakeConfigure(buildDir, aliasPath string, forceReconfigure bool) bool {                                   // | || [B.2] FN_NCC    ||
    return NeedsCMakeConfigureWithType(buildDir, aliasPath, "", forceReconfigure)                                    // | || [B.2] CALL_NCCT ||
}                                                                                                                    // | || [B.2] NCC_END   ||
                                                                                                                     // | || [B.2] SP_B2T    ||
// NeedsCMakeConfigureWithType checks alias path and build type match before cache reuse.                            // | || [B.2] DOC_NCCT  ||
func NeedsCMakeConfigureWithType(buildDir, aliasPath, wantType string,                                               // | || [B.2] FN_NCCT   ||
    forceReconfigure bool) bool {                                                                                    // | || [B.2] FN_NCCT2  ||
    if forceReconfigure {                                                                                            // | || [B.2] CHK_FRC   ||
        return true                                                                                                  // | || [B.2] RET_FRC   ||
    }                                                                                                                // | || [B.2] END_FRC   ||
    raw, err := os.ReadFile(filepath.Join(buildDir, "CMakeCache.txt"))                                               // | || [B.2] RD_CC     ||
    if err != nil {                                                                                                  // | || [B.2] CHK_NOCC  ||
        return true                                                                                                  // | || [B.2] RET_NOCC  ||
    }                                                                                                                // | || [B.2] END_NOCC  ||
    cacheStr := string(raw)                                                                                          // | || [B.2] STR_CC    ||
    home := parseCacheHomeDir(cacheStr)                                                                              // | || [B.2] EXT_HM    ||
    if home == "" || strings.Contains(home, ":") {                                                                   // | || [B.2] CHK_COL   ||
        return true                                                                                                  // | || [B.2] RET_COL   ||
    }                                                                                                                // | || [B.2] END_COL   ||
    if filepath.Clean(home) != filepath.Clean(aliasPath) {                                                           // | || [B.2] CMP_HM    ||
        return true                                                                                                  // | || [B.2] RET_MH    ||
    }                                                                                                                // | || [B.2] END_HM    ||
    if wantType != "" && parseCacheBuildType(cacheStr) != wantType {                                                 // | || [B.2] CHK_BT    ||
        return true                                                                                                  // | || [B.2] RET_BTY   ||
    }                                                                                                                // | || [B.2] END_BT    ||
    return false                                                                                                     // | || [B.2] RET_WRM   ||
}                                                                                                                    // | || [B.2] NCCT_END  ||
                                                                                                                     // | || [B.2] SP_B2B    ||
func isSubpathOf(rootDir, childDir string) bool {                                                                    // | || [B.2] FN_SUBP   ||
    absR, err1 := filepath.Abs(rootDir)                                                                              // | || [B.2] ABS_R     ||
    absC, err2 := filepath.Abs(childDir)                                                                             // | || [B.2] ABS_C     ||
    if err1 != nil || err2 != nil {                                                                                  // | || [B.2] CHK_AE    ||
        return false                                                                                                 // | || [B.2] RET_AE    ||
    }                                                                                                                // | || [B.2] END_AE    ||
    rel, err := filepath.Rel(absR, absC)                                                                             // | || [B.2] DO_REL    ||
    sep := ".." + string(filepath.Separator)                                                                         // | || [B.2] SEP_SUB   ||
    return err == nil && rel != "." && rel != ".." && !strings.HasPrefix(rel, sep)                                   // | || [B.2] RET_SUB   ||
}                                                                                                                    // | || [B.2] SUBP_END  ||
                                                                                                                     // | || [B.2] SP_B2C    ||
func (c *Context) withTargetEnv(extra []string) []string {                                                           // | || [B.2] FN_ENV    ||
    targetDir := filepath.Join(c.Root, c.Manifest.Workspace.TargetDir)                                               // | || [B.2] TGT_PATH  ||
    out := append([]string{}, os.Environ()...)                                                                       // | || [B.2] CPY_ENV   ||
    out = append(out, "CARGO_TARGET_DIR="+targetDir)                                                                 // | || [B.2] SET_CTD   ||
    out = append(out, extra...)                                                                                      // | || [B.2] APP_EXT   ||
    return out                                                                                                       // | || [B.2] RET_ENV   ||
}                                                                                                                    // | || [B.2] ENV_END   ||
                                                                                                                     // | || [B.2] SP_B2D    ||
func (c *Context) runCmd(dir string, extraEnv []string, bin string, args ...string) error {                          // | || [B.2] FN_RUNC   ||
    if c.Opts.DryRun || c.Opts.Verbose {                                                                             // | || [B.2] CHK_LOG   ||
        prefix := "[EXEC]"                                                                                           // | || [B.2] LOG_PRE   ||
        if c.Opts.DryRun {                                                                                           // | || [B.2] IF_DRY    ||
            prefix = "[DRY-RUN]"                                                                                     // | || [B.2] DRY_PRE   ||
        }                                                                                                            // | || [B.2] END_DRY   ||
        _, _ = fmt.Fprintf(c.Out,                                                                                    // | || [B.2] PRT_CMD   ||
            "%s (cd %s && %s %s)\n", prefix, dir, bin, strings.Join(args, " "))                                      // | || [B.2] PRT_CMD2  ||
    }                                                                                                                // | || [B.2] END_LOG   ||
    if c.Opts.DryRun {                                                                                               // | || [B.2] DO_DRY    ||
        return nil                                                                                                   // | || [B.2] RET_DRY   ||
    }                                                                                                                // | || [B.2] END_DDRY  ||
    cmd := exec.Command(bin, args...)                                                                                // | || [B.2] MK_CMD    ||
    cmd.Dir = dir                                                                                                    // | || [B.2] SET_CDIR  ||
    cmd.Env = c.withTargetEnv(extraEnv)                                                                              // | || [B.2] SET_CENV  ||
    cmd.Stdout = c.Out                                                                                               // | || [B.2] SET_COUT  ||
    cmd.Stderr = c.ErrOut                                                                                            // | || [B.2] SET_CERR  ||
    return cmd.Run()                                                                                                 // | || [B.2] RUN_DO    ||
}                                                                                                                    // | || [B.2] RUNC_END  ||
                                                                                                                     // | || [B.2] SP_B2E    ||
func (c *Context) omnicheckPath() string {                                                                           // | || [B.2] FN_OCBIN  ||
    return filepath.Join(c.Root, c.Manifest.Workspace.OmnicheckBin)                                                  // | || [B.2] RET_OCB   ||
}                                                                                                                    // | || [B.2] OCBIN_END ||
                                                                                                                     // | || [B.2] SP_B2F    ||
func (c *Context) selectCMakePreset(ts presets.TrackSpec) (presets.CMakePreset, error) {                             // | || [B.2] FN_SELCP  ||
    name := ts.CMakePreset                                                                                           // | || [B.2] DEF_NAME  ||
    if c.Opts.Preset != "" {                                                                                         // | || [B.2] CHK_OVR   ||
        name = c.Opts.Preset                                                                                         // | || [B.2] OVR_NAME  ||
    } else if c.Opts.Release && name != "" && !strings.HasSuffix(name, "-release") {                                 // | || [B.2] SEL_REL   ||
        name += "-release"                                                                                           // | || [B.2] APP_REL   ||
    }                                                                                                                // | || [B.2] END_OVR   ||
    cp, ok := presets.ResolveCMakePreset(c.Manifest, name)                                                           // | || [B.2] RES_CP    ||
    if !ok {                                                                                                         // | || [B.2] CHK_MISS  ||
        return presets.CMakePreset{}, fmt.Errorf("cmake preset %q not found", name)                                  // | || [B.2] ERR_MISS  ||
    }                                                                                                                // | || [B.2] END_MISS  ||
    return cp, nil                                                                                                   // | || [B.2] SEL_OK    ||
}                                                                                                                    // | || [B.2] SEL_END   ||
                                                                                                                     // | || [B.2] SP_B2G    ||
func (c *Context) ensureTrackAlias(td workspace.TrackDir) (string, error) {                                          // | || [B.2] FN_ETA    ||
    if c.Opts.DryRun {                                                                                               // | || [B.2] DRY_AL    ||
        return filepath.Join(workspace.AliasesRoot(c.Root), td.Alias), nil                                           // | || [B.2] RET_DAL   ||
    }                                                                                                                // | || [B.2] END_DAL   ||
    return workspace.EnsureAlias(c.Root, td.Alias, td.AbsPath)                                                       // | || [B.2] MK_AL     ||
}                                                                                                                    // | || [B.2] ETA_END   ||
                                                                                                                     // | || [B.2] SP_B2H    ||
func (c *Context) runCMakeBuild(ts presets.TrackSpec, td workspace.TrackDir) error {                                 // | || [B.2] FN_CMB    ||
    cp, err := c.selectCMakePreset(ts)                                                                               // | || [B.2] GET_CP    ||
    if err != nil {                                                                                                  // | || [B.2] CHK_CPE   ||
        return err                                                                                                   // | || [B.2] RET_CPE   ||
    }                                                                                                                // | || [B.2] END_CPE   ||
    srcDir := td.AbsPath                                                                                             // | || [B.2] SRC_DEF   ||
    if cp.UseAlias {                                                                                                 // | || [B.2] CHK_UA    ||
        aliasDir, err := c.ensureTrackAlias(td)                                                                      // | || [B.2] GET_AL    ||
        if err != nil {                                                                                              // | || [B.2] CHK_ALE   ||
            return err                                                                                               // | || [B.2] RET_ALE   ||
        }                                                                                                            // | || [B.2] END_ALE   ||
        srcDir = aliasDir                                                                                            // | || [B.2] SRC_AL    ||
    }                                                                                                                // | || [B.2] END_UA    ||
    buildDir := filepath.Join(c.Root, cp.BuildDir)                                                                   // | || [B.2] GET_BDIR  ||
    if NeedsCMakeConfigureWithType(buildDir, srcDir, cp.BuildType, c.Opts.Reconfigure) {                             // | || [B.2] CHK_CFG   ||
        targetRoot := filepath.Join(c.Root, c.Manifest.Workspace.TargetDir)                                          // | || [B.2] TGT_CHK   ||
        if !c.Opts.DryRun && isSubpathOf(targetRoot, buildDir) {                                                     // | || [B.2] SAFE_RM   ||
            if err := os.RemoveAll(buildDir); err != nil {                                                           // | || [B.2] CLN_BD    ||
                return err                                                                                           // | || [B.2] ERR_CLN   ||
            }                                                                                                        // | || [B.2] END_CLN   ||
        }                                                                                                            // | || [B.2] END_SRM   ||
        if err := c.runCmd(                                                                                          // | || [B.2] RUN_CFG   ||
            c.Root, nil, "cmake",                                                                                    // | || [B.2] CFG_B1    ||
            "-S", srcDir, "-B", buildDir, "-G", cp.Generator,                                                        // | || [B.2] CFG_B2    ||
            "-DCMAKE_C_COMPILER="+cp.CCompiler,                                                                      // | || [B.2] CFG_B3    ||
            "-DCMAKE_CXX_COMPILER="+cp.CXXCompiler,                                                                  // | || [B.2] CFG_B4    ||
            "-DCMAKE_BUILD_TYPE="+cp.BuildType,                                                                      // | || [B.2] CFG_B5    ||
        ); err != nil {                                                                                              // | || [B.2] ERR_CFG   ||
            return err                                                                                               // | || [B.2] RET_CFGE  ||
        }                                                                                                            // | || [B.2] END_CFG   ||
    }                                                                                                                // | || [B.2] END_NCC   ||
    h := ProbeHostHeadroom(c.Opts.Jobs)                                                                              // | || [B.2] PRB_H     ||
    return c.runCmd(c.Root, nil, "cmake", "--build", buildDir,                                                       // | || [B.2] RUN_BLD   ||
        "--parallel", strconv.Itoa(h.BuildJobs))                                                                     // | || [B.2] RUN_BLD2  ||
}                                                                                                                    // | || [B.2] CMB_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: <Triangle> Subcommand Implementations (Status, Alias, Build, Test, Fmt, Seal, Gate) | Z=0 COMMANDS ]---+ || [B.3] COMMANDS  ||
// || | DOC: WHAT - Implements `status`, `alias`, `env`, `build`, `test`, `lint`, `fmt`, `seal`, `track` & `gate`.      | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Centralizes Track 0 and Track 7 lifecycle gates under one deterministic, RAM-aware Go conductor.    | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Dispatches cached CMake/CTest (`-j`), Cargo, Go `-race`, Clippy & `omnicheck` cleanly per track.    | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Status/Headroom, Alias, Build, Test, Lint, Format, Seal & Gate Handlers ]-------------------------- | || [B.3.1] CMDS    ||
func (c *Context) cmdStatus() error {                                                                                // | || [B.3] FN_STS    ||
    tools := workspace.ProbeHostTools()                                                                              // | || [B.3] PRB_TLS   ||
    aliases, err := workspace.InspectAliases(c.Root)                                                                 // | || [B.3] INSP_AL   ||
    if err != nil {                                                                                                  // | || [B.3] CHK_IA    ||
        return err                                                                                                   // | || [B.3] RET_IA    ||
    }                                                                                                                // | || [B.3] END_IA    ||
    _, _ = fmt.Fprintf(c.Out, "Workspace : %s\n", c.Root)                                                            // | || [B.3] PRT_WS    ||
    tgtPath := filepath.Join(c.Root, c.Manifest.Workspace.TargetDir)                                                 // | || [B.3] TGT_PTH   ||
    _, _ = fmt.Fprintf(c.Out, "TargetDir : %s\n", tgtPath)                                                           // | || [B.3] PRT_TD    ||
    _, _ = fmt.Fprintf(c.Out, "Tools     : go=%t cargo=%t cmake=%t ninja=%t sccache=%t mold=%t\n",                   // | || [B.3] PRT_TL    ||
        tools.Go != "", tools.Cargo != "", tools.CMake != "",                                                        // | || [B.3] TL_1      ||
        tools.Ninja != "", tools.Sccache != "", tools.Mold != "")                                                    // | || [B.3] TL_2      ||
    _, _ = fmt.Fprintf(c.Out, "Aliases   : %d active inside %s\n",                                                   // | || [B.3] PRT_AL    ||
        len(aliases), workspace.AliasesRoot(c.Root))                                                                 // | || [B.3] AL_CNT    ||
    _, _ = fmt.Fprintf(c.Out, "Headroom  : %s\n", ProbeHostHeadroom(c.Opts.Jobs).FormatSummary())                    // | || [B.3] PRT_HR    ||
    ldg := LoadBatonLedger(c.Root)                                                                                   // | || [B.3] LD_BTN    ||
    bTot, bMax, _ := ldg.Summary()                                                                                   // | || [B.3] SM_BTN    ||
    _, _ = fmt.Fprintf(c.Out, "Batons    : %d ledger (max_reuses=%d/%d) | %d c_probes\n",                            // | || [B.3] PRT_BTN   ||
        bTot, bMax, ldg.MaxReuses, CountCProbeBatons(c.Root))                                                        // | || [B.3] PRT_BTN2  ||
    for _, ts := range c.Manifest.Tracks {                                                                           // | || [B.3] LP_TRK    ||
        td, ok := c.Tracks[ts.ID]                                                                                    // | || [B.3] GET_TD    ||
        if !ok {                                                                                                     // | || [B.3] MISS_TD   ||
            continue                                                                                                 // | || [B.3] CONT_TD   ||
        }                                                                                                            // | || [B.3] END_MTD   ||
        cacheState := c.trackCMakeStatus(ts)                                                                         // | || [B.3] DEF_CS    ||
        _, _ = fmt.Fprintf(c.Out, "  %-4s (%s): %s | cmake=%s\n",                                                    // | || [B.3] PRT_TRK   ||
            ts.ID, ts.Kind, td.DirName, cacheState)                                                                  // | || [B.3] TRK_LINE  ||
    }                                                                                                                // | || [B.3] END_LPTRK ||
    return nil                                                                                                       // | || [B.3] STS_OK    ||
}                                                                                                                    // | || [B.3] STS_END   ||
                                                                                                                     // | || [B.3] SP_B3S    ||
func (c *Context) trackCMakeStatus(ts presets.TrackSpec) string {                                                    // | || [B.3] FN_CMKS   ||
    if ts.CMakePreset == "" {                                                                                        // | || [B.3] NO_CMK    ||
        return "n/a"                                                                                                 // | || [B.3] RET_NA    ||
    }                                                                                                                // | || [B.3] END_NCK   ||
    al := filepath.Join(workspace.AliasesRoot(c.Root), ts.Alias)                                                     // | || [B.3] AL_PTH    ||
    formatOne := func(cp presets.CMakePreset) string {                                                               // | || [B.3] FN_ONE    ||
        bd := filepath.Join(c.Root, cp.BuildDir)                                                                     // | || [B.3] BD_PTH    ||
        if NeedsCMakeConfigureWithType(bd, al, cp.BuildType, false) {                                                // | || [B.3] CHK_WRM   ||
            return cp.BuildType + ":needs-configure"                                                                 // | || [B.3] CS_CLD    ||
        }                                                                                                            // | || [B.3] ELSE_WRM  ||
        return cp.BuildType + ":warm-colon-free (" + cp.BuildDir + ")"                                               // | || [B.3] CS_WRM    ||
    }                                                                                                                // | || [B.3] END_ONE   ||
    var parts []string                                                                                               // | || [B.3] PARTS     ||
    if cp, ok := presets.ResolveCMakePreset(c.Manifest, ts.CMakePreset); ok {                                        // | || [B.3] RES_DBG   ||
        parts = append(parts, formatOne(cp))                                                                         // | || [B.3] ADD_DBG   ||
    }                                                                                                                // | || [B.3] END_DBG   ||
    if rp, ok := presets.ResolveCMakePreset(c.Manifest, ts.CMakePreset+"-release"); ok {                             // | || [B.3] RES_REL   ||
        parts = append(parts, formatOne(rp))                                                                         // | || [B.3] ADD_REL   ||
    }                                                                                                                // | || [B.3] END_REL   ||
    if len(parts) == 0 {                                                                                             // | || [B.3] NO_PRT    ||
        return "n/a"                                                                                                 // | || [B.3] RET_NP    ||
    }                                                                                                                // | || [B.3] END_NP    ||
    return strings.Join(parts, " | ")                                                                                // | || [B.3] RET_JNT   ||
}                                                                                                                    // | || [B.3] CMKS_END  ||
                                                                                                                     // | || [B.3] SP_B3A    ||
func (c *Context) cmdAlias() error {                                                                                 // | || [B.3] FN_ALS    ||
    switch c.Opts.SubArg {                                                                                           // | || [B.3] SW_ALS    ||
    case "", "list":                                                                                                 // | || [B.3] AL_LST    ||
        aliases, err := workspace.InspectAliases(c.Root)                                                             // | || [B.3] DO_INSP   ||
        if err != nil {                                                                                              // | || [B.3] CHK_IE    ||
            return err                                                                                               // | || [B.3] RET_IE    ||
        }                                                                                                            // | || [B.3] END_IE    ||
        _, _ = fmt.Fprintf(c.Out, "Aliases (%s): %d\n", workspace.AliasesRoot(c.Root), len(aliases))                 // | || [B.3] PRT_AC    ||
        for _, al := range aliases {                                                                                 // | || [B.3] LP_AL     ||
            _, _ = fmt.Fprintf(c.Out, "  %s -> %s (valid=%t)\n", al.Alias, al.TargetPath, al.Valid)                  // | || [B.3] PRT_AI    ||
        }                                                                                                            // | || [B.3] END_LPAL  ||
        return nil                                                                                                   // | || [B.3] RET_LST   ||
    case "sync":                                                                                                     // | || [B.3] AL_SYN    ||
        for _, ts := range c.Manifest.Tracks {                                                                       // | || [B.3] LP_SYN    ||
            td, ok := c.Tracks[ts.ID]                                                                                // | || [B.3] GET_STD   ||
            if !ok {                                                                                                 // | || [B.3] MISS_STD  ||
                continue                                                                                             // | || [B.3] CONT_STD  ||
            }                                                                                                        // | || [B.3] END_MSTD  ||
            lp, err := c.ensureTrackAlias(td)                                                                        // | || [B.3] DO_ENS    ||
            if err != nil {                                                                                          // | || [B.3] ERR_ENS   ||
                return err                                                                                           // | || [B.3] RET_ENS   ||
            }                                                                                                        // | || [B.3] END_ENS   ||
            _, _ = fmt.Fprintf(c.Out, "alias synced: %s -> %s\n", lp, td.AbsPath)                                    // | || [B.3] PRT_SYN   ||
        }                                                                                                            // | || [B.3] END_LPSYN ||
        return nil                                                                                                   // | || [B.3] RET_SYN   ||
    case "clean":                                                                                                    // | || [B.3] AL_CLN    ||
        if c.Opts.DryRun {                                                                                           // | || [B.3] DRY_CLN   ||
            alRoot := workspace.AliasesRoot(c.Root)                                                                  // | || [B.3] AL_RT     ||
            _, _ = fmt.Fprintf(c.Out, "[DRY-RUN] clean symlinks inside %s\n", alRoot)                                // | || [B.3] PRT_DC    ||
            return nil                                                                                               // | || [B.3] RET_DC    ||
        }                                                                                                            // | || [B.3] END_DC    ||
        n, err := workspace.CleanAliases(c.Root)                                                                     // | || [B.3] DO_CLN    ||
        if err != nil {                                                                                              // | || [B.3] ERR_CA    ||
            return err                                                                                               // | || [B.3] RET_CA    ||
        }                                                                                                            // | || [B.3] END_CA    ||
        _, _ = fmt.Fprintf(c.Out, "cleaned %d alias symlink(s) from target/.aliases/\n", n)                          // | || [B.3] PRT_CLN   ||
        return nil                                                                                                   // | || [B.3] RET_CLN   ||
    default:                                                                                                         // | || [B.3] AL_DEF    ||
        return fmt.Errorf("unknown alias subcommand %q (expected list, sync, clean)", c.Opts.SubArg)                 // | || [B.3] ERR_ALS   ||
    }                                                                                                                // | || [B.3] END_SWAL  ||
}                                                                                                                    // | || [B.3] ALS_END   ||
                                                                                                                     // | || [B.3] SP_B3B    ||
func (c *Context) cmdEnv() error {                                                                                   // | || [B.3] FN_ENVCMD ||
    tools := workspace.ProbeHostTools()                                                                              // | || [B.3] PRB_T2    ||
    _, _ = fmt.Fprintf(c.Out, "OMNI_WORKSPACE=%s\n", c.Root)                                                         // | || [B.3] E_WS      ||
    ctd := filepath.Join(c.Root, c.Manifest.Workspace.TargetDir)                                                     // | || [B.3] E_CTDP    ||
    _, _ = fmt.Fprintf(c.Out, "CARGO_TARGET_DIR=%s\n", ctd)                                                          // | || [B.3] E_CTD     ||
    _, _ = fmt.Fprintf(c.Out, "OMNI_ALIASES_DIR=%s\n", workspace.AliasesRoot(c.Root))                                // | || [B.3] E_AL      ||
    _, _ = fmt.Fprintf(c.Out, "OMNICHECK_BIN=%s\n", c.omnicheckPath())                                               // | || [B.3] E_OC      ||
    _, _ = fmt.Fprintf(c.Out, "OMNISCAFFOLD_BIN=%s\n", c.omniscaffoldPath())                                         // | || [B.3] E_OS      ||
    _, _ = fmt.Fprintf(c.Out, "GO_BIN=%s\nCARGO_BIN=%s\nCMAKE_BIN=%s\nNINJA_BIN=%s\n",                               // | || [B.3] E_BINS    ||
        tools.Go, tools.Cargo, tools.CMake, tools.Ninja)                                                             // | || [B.3] E_ARGS    ||
    return nil                                                                                                       // | || [B.3] ENV_OK    ||
}                                                                                                                    // | || [B.3] ENVC_END  ||
                                                                                                                     // | || [B.3] SP_B3C    ||
func (c *Context) buildTrack(tid string) error {                                                                     // | || [B.3] FN_BLDT   ||
    ts, ok := presets.ResolveTrack(c.Manifest, tid)                                                                  // | || [B.3] RES_TS    ||
    td, hasDir := c.Tracks[tid]                                                                                      // | || [B.3] GET_TD    ||
    if !ok || !hasDir {                                                                                              // | || [B.3] CHK_TD    ||
        return fmt.Errorf("track %q unavailable", tid)                                                               // | || [B.3] ERR_TD    ||
    }                                                                                                                // | || [B.3] END_TD    ||
    switch tid {                                                                                                     // | || [B.3] SW_BLD    ||
    case "t0":                                                                                                       // | || [B.3] BLD_T0    ||
        if err := c.runCMakeBuild(ts, td); err != nil {                                                              // | || [B.3] DO_CMB    ||
            return err                                                                                               // | || [B.3] ERR_CMB   ||
        }                                                                                                            // | || [B.3] END_CMB   ||
        manifest := filepath.Join(td.AbsPath, ts.CargoManifest)                                                      // | || [B.3] T0_MAN    ||
        args := []string{"build", "--manifest-path", manifest}                                                       // | || [B.3] B_ARGS    ||
        if c.Opts.Release {                                                                                          // | || [B.3] B_IFREL   ||
            args = append(args, "--release")                                                                         // | || [B.3] B_AREL    ||
        }                                                                                                            // | || [B.3] B_ENDR    ||
        return c.runCmd(td.AbsPath, nil, "cargo", args...)                                                           // | || [B.3] T0_CRG    ||
    case "t7":                                                                                                       // | || [B.3] BLD_T7    ||
        if ts.CMakePreset != "" {                                                                                    // | || [B.3] T7_IFCMK  ||
            if err := c.runCMakeBuild(ts, td); err != nil {                                                          // | || [B.3] T7_DOCMK  ||
                return err                                                                                           // | || [B.3] T7_ERCMK  ||
            }                                                                                                        // | || [B.3] T7_ENCMK  ||
        }                                                                                                            // | || [B.3] T7_EDCMK  ||
        manifest := filepath.Join(td.AbsPath, ts.CargoManifest)                                                      // | || [B.3] T7_MAN    ||
        if err := c.runCmd(td.AbsPath, nil, "cargo", "build", "--manifest-path",                                     // | || [B.3] T7_CRG    ||
            manifest, "--release", "--bins"); err != nil {                                                           // | || [B.3] T7_C2     ||
            return err                                                                                               // | || [B.3] ERR_T7C   ||
        }                                                                                                            // | || [B.3] END_T7C   ||
        scfMan := filepath.Join(td.AbsPath, opsRelScaffoldDir, "Cargo.toml")                                         // | || [B.3] T7_SMAN   ||
        if err := c.runCmd(td.AbsPath, nil, "cargo", "build", "--manifest-path",                                     // | || [B.3] T7_SCRG   ||
            scfMan, "--release", "--bins"); err != nil {                                                             // | || [B.3] T7_SC2    ||
            return err                                                                                               // | || [B.3] ERR_T7S   ||
        }                                                                                                            // | || [B.3] END_T7S   ||
        goDir := filepath.Join(td.AbsPath, ts.GoModule)                                                              // | || [B.3] GO_DIR    ||
        dstBin := filepath.Join(c.Root, c.Manifest.Workspace.OmniBin)                                                // | || [B.3] DST_BIN   ||
        tmpBin := dstBin + ".new"                                                                                    // | || [B.3] TMP_BIN   ||
        goEnv := []string{"CGO_ENABLED=0", "GOPROXY=off"}                                                            // | || [B.3] GO_BENV   ||
        if err := c.runCmd(goDir, goEnv, "go", "build",                                                              // | || [B.3] DO_GOB    ||
            "-trimpath", "-o", tmpBin, "./cmd/omni"); err != nil {                                                   // | || [B.3] GOB_ARGS  ||
            return err                                                                                               // | || [B.3] ERR_GOB   ||
        }                                                                                                            // | || [B.3] END_GOB   ||
        if !c.Opts.DryRun {                                                                                          // | || [B.3] REN_BIN   ||
            return os.Rename(tmpBin, dstBin)                                                                         // | || [B.3] DO_REN    ||
        }                                                                                                            // | || [B.3] END_REN   ||
        return nil                                                                                                   // | || [B.3] T7_OK     ||
    default:                                                                                                         // | || [B.3] BLD_DEF   ||
        return fmt.Errorf("unsupported build track %q", tid)                                                         // | || [B.3] ERR_BLD   ||
    }                                                                                                                // | || [B.3] END_SWB   ||
}                                                                                                                    // | || [B.3] BLDT_END  ||
                                                                                                                     // | || [B.3] SP_B3D    ||
func (c *Context) runTrack0CTestBatons(                                                                              // | || [B.3] FN_CTB    ||
    ts presets.TrackSpec, td workspace.TrackDir, explicitLabel string,                                               // | || [B.3] FN_CTB2   ||
) error {                                                                                                            // | || [B.3] FN_CTB3   ||
    cp, err := c.selectCMakePreset(ts)                                                                               // | || [B.3] GET_CP    ||
    if err != nil {                                                                                                  // | || [B.3] ERR_CP    ||
        return err                                                                                                   // | || [B.3] RET_CP    ||
    }                                                                                                                // | || [B.3] END_CP    ||
    buildDir := filepath.Join(c.Root, cp.BuildDir)                                                                   // | || [B.3] BD_DIR    ||
    h := ProbeHostHeadroom(c.Opts.Jobs)                                                                              // | || [B.3] PRB_H     ||
    baseArgs := []string{                                                                                            // | || [B.3] CT_BASE   ||
        "--test-dir", buildDir, "-j", strconv.Itoa(h.CTestJobs), "--output-on-failure",                              // | || [B.3] CT_BASE2  ||
    }                                                                                                                // | || [B.3] CT_BASE3  ||
    lbl := strings.TrimSpace(explicitLabel)                                                                          // | || [B.3] TRM_LB    ||
    if c.Opts.DryRun {                                                                                               // | || [B.3] DRY_CT    ||
        if lbl != "" {                                                                                               // | || [B.3] HAS_DLB   ||
            baseArgs = append(baseArgs, "-L", lbl)                                                                   // | || [B.3] ADD_DLB   ||
        }                                                                                                            // | || [B.3] END_DLB   ||
        return c.runCmd(c.Root, nil, "ctest", baseArgs...)                                                           // | || [B.3] RUN_DCT   ||
    }                                                                                                                // | || [B.3] END_DRY   ||
    dag, dagErr := BuildTrack0DAG(td.AbsPath)                                                                        // | || [B.3] BLD_DAG   ||
    if dagErr != nil {                                                                                               // | || [B.3] CHK_DAG   ||
        return dagErr                                                                                                // | || [B.3] RET_DAG   ||
    }                                                                                                                // | || [B.3] END_DAG   ||
    ldg := LoadBatonLedger(c.Root)                                                                                   // | || [B.3] LD_LDG    ||
    presetSig := cp.Name + "|" + cp.BuildType + "|" + cp.CCompiler                                                   // | || [B.3] PR_SIG    ||
    floors := Track0CTestFloors()                                                                                    // | || [B.3] ALL_FLR   ||
    if lbl != "" {                                                                                                   // | || [B.3] EXP_LBL   ||
        var matched *CTestFloorSpec                                                                                  // | || [B.3] MTC_PTR   ||
        for i := range floors {                                                                                      // | || [B.3] LP_MTC    ||
            if floors[i].Label == lbl {                                                                              // | || [B.3] HIT_MTC   ||
                matched = &floors[i]                                                                                 // | || [B.3] SET_MTC   ||
                break                                                                                                // | || [B.3] BRK_MTC   ||
            }                                                                                                        // | || [B.3] END_MTC   ||
        }                                                                                                            // | || [B.3] END_LPM   ||
        if matched != nil {                                                                                          // | || [B.3] HAS_MTC   ||
            dig, dErr := FloorClosureSemanticDigest(c.Root, dag, *matched, presetSig)                                // | || [B.3] DIG_MTC   ||
            key := "t0:ctest:" + cp.Name + ":" + matched.Label                                                       // | || [B.3] KEY_MTC   ||
            if dErr == nil {                                                                                         // | || [B.3] CHK_MD    ||
                if hit, reu, lim := ldg.CheckAndTouch(key, dig, c.Opts.Force); hit {                                 // | || [B.3] HIT_MB    ||
                    _ = ldg.Save()                                                                                   // | || [B.3] SAV_MB    ||
                    _, _ = fmt.Fprintf(c.Out,                                                                        // | || [B.3] PRT_MB    ||
                        "OMNI [ctest %s] [BATON +1:PROCEED] (reuses=%d/%d)\n", lbl, reu, lim)                        // | || [B.3] PRT_MB2   ||
                    return nil                                                                                       // | || [B.3] RET_MB    ||
                }                                                                                                    // | || [B.3] END_HMB   ||
            }                                                                                                        // | || [B.3] END_CMD   ||
            t0 := time.Now()                                                                                         // | || [B.3] T_MTC     ||
            if err := c.runCmd(c.Root, nil, "ctest", append(baseArgs, "-L", lbl)...); err != nil {                   // | || [B.3] RUN_MTC   ||
                return err                                                                                           // | || [B.3] ERR_MTC   ||
            }                                                                                                        // | || [B.3] END_RMT   ||
            if dErr == nil {                                                                                         // | || [B.3] MNT_MTC   ||
                ldg.Mint(key, dig, "semantic", time.Since(t0).Milliseconds())                                        // | || [B.3] DO_MM     ||
                _ = ldg.Save()                                                                                       // | || [B.3] SV_MM     ||
            }                                                                                                        // | || [B.3] END_MM    ||
            return nil                                                                                               // | || [B.3] OK_MTC    ||
        }                                                                                                            // | || [B.3] END_HM    ||
        return c.runCmd(c.Root, nil, "ctest", append(baseArgs, "-L", lbl)...)                                        // | || [B.3] RUN_LBL   ||
    }                                                                                                                // | || [B.3] END_EXL   ||
    type floorItem struct {                                                                                          // | || [B.3] FLR_TYP   ||
        label string                                                                                                 // | || [B.3] FT_LBL    ||
        key   string                                                                                                 // | || [B.3] FT_KEY    ||
        dig   string                                                                                                 // | || [B.3] FT_DIG    ||
    }                                                                                                                // | || [B.3] FT_END    ||
    var dirty []floorItem                                                                                            // | || [B.3] SL_DRT    ||
    batonHits := 0                                                                                                   // | || [B.3] HIT_0     ||
    for _, fl := range floors {                                                                                      // | || [B.3] LP_FLR    ||
        dig, dErr := FloorClosureSemanticDigest(c.Root, dag, fl, presetSig)                                          // | || [B.3] DIG_FLR   ||
        key := "t0:ctest:" + cp.Name + ":" + fl.Label                                                                // | || [B.3] KEY_FLR   ||
        if dErr == nil {                                                                                             // | || [B.3] CHK_FD    ||
            if hit, _, _ := ldg.CheckAndTouch(key, dig, c.Opts.Force); hit {                                         // | || [B.3] HIT_FLR   ||
                batonHits++                                                                                          // | || [B.3] INC_BH    ||
                continue                                                                                             // | || [B.3] CNT_FLR   ||
            }                                                                                                        // | || [B.3] END_HFL   ||
        }                                                                                                            // | || [B.3] END_CFD   ||
        dirty = append(dirty, floorItem{label: fl.Label, key: key, dig: dig})                                        // | || [B.3] ADD_DRT   ||
    }                                                                                                                // | || [B.3] END_LPF   ||
    if len(dirty) == 0 {                                                                                             // | || [B.3] ALL_HIT   ||
        _ = ldg.Save()                                                                                               // | || [B.3] SAV_ALL   ||
        _, _ = fmt.Fprintf(c.Out,                                                                                    // | || [B.3] PRT_ALL   ||
            "OMNI [ctest %s] %d/%d floors [BATON +1:PROCEED] (0 dirty)\n",                                           // | || [B.3] PRT_ALL2  ||
            cp.Name, batonHits, len(floors))                                                                         // | || [B.3] PRT_ALL3  ||
        return nil                                                                                                   // | || [B.3] RET_ALL   ||
    }                                                                                                                // | || [B.3] END_ALL   ||
    runArgs := append([]string{}, baseArgs...)                                                                       // | || [B.3] CPY_BA    ||
    if len(dirty) < len(floors) {                                                                                    // | || [B.3] PART_CT   ||
        lbls := make([]string, len(dirty))                                                                           // | || [B.3] MK_LBLS   ||
        for i, d := range dirty {                                                                                    // | || [B.3] LP_DLB    ||
            lbls[i] = d.label                                                                                        // | || [B.3] SET_DLB   ||
        }                                                                                                            // | || [B.3] END_LDL   ||
        regex := "^(" + strings.Join(lbls, "|") + ")$"                                                               // | || [B.3] MK_RGX    ||
        _, _ = fmt.Fprintf(c.Out, "OMNI [ctest %s] dirty=%d/%d baton=%d labels=%s\n",                                // | || [B.3] PRT_PRT   ||
            cp.Name, len(dirty), len(floors), batonHits, strings.Join(lbls, ","))                                    // | || [B.3] PRT_PRT2  ||
        runArgs = append(runArgs, "-L", regex)                                                                       // | || [B.3] ADD_RGX   ||
    }                                                                                                                // | || [B.3] END_PCT   ||
    t0 := time.Now()                                                                                                 // | || [B.3] T_RUN     ||
    if err := c.runCmd(c.Root, nil, "ctest", runArgs...); err != nil {                                               // | || [B.3] RUN_CT    ||
        return err                                                                                                   // | || [B.3] ERR_CT    ||
    }                                                                                                                // | || [B.3] END_RCT   ||
    durMs := time.Since(t0).Milliseconds()                                                                           // | || [B.3] DUR_CT    ||
    for _, d := range dirty {                                                                                        // | || [B.3] LP_MNT    ||
        if d.dig != "" {                                                                                             // | || [B.3] HAS_DIG   ||
            ldg.Mint(d.key, d.dig, "semantic", durMs)                                                                // | || [B.3] DO_MNT    ||
        }                                                                                                            // | || [B.3] END_HDG   ||
    }                                                                                                                // | || [B.3] END_LMN   ||
    _ = ldg.Save()                                                                                                   // | || [B.3] SAV_CT    ||
    return nil                                                                                                       // | || [B.3] OK_CTB    ||
}                                                                                                                    // | || [B.3] END_CTB   ||
                                                                                                                     // | || [B.3] SP_B3D    ||
func (c *Context) testTrack(tid string) error {                                                                      // | || [B.3] FN_TST    ||
    ts, ok := presets.ResolveTrack(c.Manifest, tid)                                                                  // | || [B.3] RES_TS    ||
    td, hasDir := c.Tracks[tid]                                                                                      // | || [B.3] GET_TD    ||
    if !ok || !hasDir {                                                                                              // | || [B.3] CHK_TD    ||
        return fmt.Errorf("track %q unavailable", tid)                                                               // | || [B.3] ERR_TD    ||
    }                                                                                                                // | || [B.3] END_TD    ||
    switch tid {                                                                                                     // | || [B.3] SW_TST    ||
    case "t0":                                                                                                       // | || [B.3] TST_T0    ||
        if err := c.runTrack0CTestBatons(ts, td, ""); err != nil {                                                   // | || [B.3] RUN_CTB   ||
            return err                                                                                               // | || [B.3] ERR_CTB   ||
        }                                                                                                            // | || [B.3] END_CTB2  ||
        relTag := "debug"                                                                                            // | || [B.3] REL_TAG   ||
        if c.Opts.Release {                                                                                          // | || [B.3] IF_RTAG   ||
            relTag = "release"                                                                                       // | || [B.3] SET_RTAG  ||
        }                                                                                                            // | || [B.3] END_RTAG  ||
        var ldg *BatonLedger                                                                                         // | || [B.3] T0_LDG    ||
        var t0Dig string                                                                                             // | || [B.3] T0_DIG    ||
        t0Key := "t0:cargo_test:" + relTag                                                                           // | || [B.3] T0_KEY    ||
        if !c.Opts.DryRun {                                                                                          // | || [B.3] CHK_T0B   ||
            ldg = LoadBatonLedger(c.Root)                                                                            // | || [B.3] LD_T0L    ||
            if d, dErr := TrackInputDigest(c.Root, "t0", td, "semantic", ""); dErr == nil {                          // | || [B.3] DIG_T0    ||
                t0Dig = d                                                                                            // | || [B.3] SET_T0D   ||
                if hit, reu, lim := ldg.CheckAndTouch(t0Key, t0Dig, c.Opts.Force); hit {                             // | || [B.3] HIT_T0B   ||
                    _ = ldg.Save()                                                                                   // | || [B.3] SAV_T0B   ||
                    _, _ = fmt.Fprintf(c.Out,                                                                        // | || [B.3] PRT_T0B   ||
                        "OMNI [test t0:cargo] [BATON +1:PROCEED] (reuses=%d/%d)\n", reu, lim)                        // | || [B.3] PRT_T0B2  ||
                    return nil                                                                                       // | || [B.3] RET_T0B   ||
                }                                                                                                    // | || [B.3] END_HT0B  ||
            }                                                                                                        // | || [B.3] END_DT0   ||
        }                                                                                                            // | || [B.3] END_CT0B  ||
        manifest := filepath.Join(td.AbsPath, ts.CargoManifest)                                                      // | || [B.3] T0_MAN    ||
        var extraEnv []string                                                                                        // | || [B.3] EX_ENV    ||
        if c.Opts.Force {                                                                                            // | || [B.3] IF_FRC    ||
            extraEnv = []string{"OMNI_FORCE_PROBES=1"}                                                               // | || [B.3] SET_FP    ||
        }                                                                                                            // | || [B.3] END_FRC   ||
        runT0Test := func(extra ...string) error {                                                                   // | || [B.3] FN_T0T    ||
            args := []string{"test", "--manifest-path", manifest}                                                    // | || [B.3] T_ARGS    ||
            if c.Opts.Release {                                                                                      // | || [B.3] T_IFREL   ||
                args = append(args, "--release")                                                                     // | || [B.3] T_AREL    ||
            }                                                                                                        // | || [B.3] T_ENDR    ||
            args = append(args, extra...)                                                                            // | || [B.3] T_APP     ||
            return c.runCmd(td.AbsPath, extraEnv, "cargo", args...)                                                  // | || [B.3] T_RUN     ||
        }                                                                                                            // | || [B.3] END_T0T   ||
        t0Start := time.Now()                                                                                        // | || [B.3] T0_STRT   ||
        if err := runT0Test("--", "--test-threads=1"); err != nil {                                                  // | || [B.3] T0_CRG1   ||
            return err                                                                                               // | || [B.3] ERR_C1    ||
        }                                                                                                            // | || [B.3] END_C1    ||
        if err := runT0Test("--no-default-features", "--features", "bare_metal"); err != nil {                       // | || [B.3] T0_BARE   ||
            return err                                                                                               // | || [B.3] ERR_BM    ||
        }                                                                                                            // | || [B.3] END_BM    ||
        if ldg != nil && t0Dig != "" {                                                                               // | || [B.3] MNT_T0    ||
            ldg.Mint(t0Key, t0Dig, "semantic", time.Since(t0Start).Milliseconds())                                   // | || [B.3] DO_MT0    ||
            _ = ldg.Save()                                                                                           // | || [B.3] SV_MT0    ||
        }                                                                                                            // | || [B.3] END_MT0   ||
        return nil                                                                                                   // | || [B.3] OK_T0T    ||
    case "t7":                                                                                                       // | || [B.3] TST_T7    ||
        return c.testTrack7(ts, td)                                                                                  // | || [B.3] CALL_T7   ||
    default:                                                                                                         // | || [B.3] TST_DEF   ||
        return fmt.Errorf("unsupported test track %q", tid)                                                          // | || [B.3] ERR_TST   ||
    }                                                                                                                // | || [B.3] END_SWT   ||
}                                                                                                                    // | || [B.3] TST_END   ||
                                                                                                                     // | || [B.3] SP_T7T    ||
func (c *Context) runTrack7TestRung(                                                                                 // | || [B.3] FN_RT7R   ||
    ts presets.TrackSpec, td workspace.TrackDir, label string,                                                       // | || [B.3] RT7R_ARG  ||
) error {                                                                                                            // | || [B.3] RT7R_RET  ||
    manifest := filepath.Join(td.AbsPath, ts.CargoManifest)                                                          // | || [B.3] T7R_MAN   ||
    goDir := filepath.Join(td.AbsPath, ts.GoModule)                                                                  // | || [B.3] T7R_GO    ||
    switch label {                                                                                                   // | || [B.3] SW_T7R    ||
    case "rust_lib":                                                                                                 // | || [B.3] R_LIB     ||
        return c.runCmd(td.AbsPath, nil, "cargo", "test", "--manifest-path", manifest, "--lib")                      // | || [B.3] RUN_LIB   ||
    case "rust_bins":                                                                                                // | || [B.3] R_BIN     ||
        return c.runCmd(td.AbsPath, nil, "cargo", "test", "--manifest-path", manifest, "--bins")                     // | || [B.3] RUN_BIN   ||
    case "rust_unit":                                                                                                // | || [B.3] R_UNT     ||
        return c.runCmd(td.AbsPath, nil,                                                                             // | || [B.3] RUN_UNT   ||
            "cargo", "test", "--manifest-path", manifest, "--test", "unit_tests")                                    // | || [B.3] RUN_UNT2  ||
    case "rust_functional":                                                                                          // | || [B.3] R_FNC     ||
        return c.runCmd(td.AbsPath, nil,                                                                             // | || [B.3] RUN_FNC   ||
            "cargo", "test", "--manifest-path", manifest, "--test", "functional_tests")                              // | || [B.3] RUN_FNC2  ||
    case "rust_integrated":                                                                                          // | || [B.3] R_INT     ||
        return c.runCmd(td.AbsPath, nil,                                                                             // | || [B.3] RUN_INT   ||
            "cargo", "test", "--manifest-path", manifest, "--test", "integrated_tests")                              // | || [B.3] RUN_INT2  ||
    case "rust_doc":                                                                                                 // | || [B.3] R_DOC     ||
        return c.runCmd(td.AbsPath, nil, "cargo", "test", "--manifest-path", manifest, "--doc")                      // | || [B.3] RUN_DOC   ||
    case "rust_sys_fast":                                                                                            // | || [B.3] R_SYSF    ||
        return c.runCmd(td.AbsPath, nil, "cargo", "test", "--manifest-path", manifest,                               // | || [B.3] RUN_SF1   ||
            "--test", "system_tests", "--", "--skip", "auditors::")                                                  // | || [B.3] RUN_SF2   ||
    case "rust_sys_auditors":                                                                                        // | || [B.3] R_SYSA    ||
        return c.runCmd(td.AbsPath, nil, "cargo", "test", "--manifest-path", manifest,                               // | || [B.3] RUN_SA1   ||
            "--test", "system_tests", "auditors::")                                                                  // | || [B.3] RUN_SA2   ||
    case "rust_scaffold":                                                                                            // | || [B.3] R_SCF     ||
        scfMan := filepath.Join(td.AbsPath, opsRelScaffoldDir, "Cargo.toml")                                         // | || [B.3] SCF_MAN   ||
        return c.runCmd(td.AbsPath, nil, "cargo", "test", "--manifest-path", scfMan)                                 // | || [B.3] RUN_SCF   ||
    case "go_vet":                                                                                                   // | || [B.3] R_GV      ||
        return c.runCmd(goDir, []string{"CGO_ENABLED=0", "GOPROXY=off"}, "go", "vet", "./...")                       // | || [B.3] RUN_GV    ||
    case "go_race":                                                                                                  // | || [B.3] R_GR      ||
        return c.runCmd(goDir, []string{"GOPROXY=off"},                                                              // | || [B.3] RUN_GR    ||
            "go", "test", "-count=1", "-race", "./tests/...")                                                        // | || [B.3] RUN_GR2   ||
    case "go_links_race":                                                                                            // | || [B.3] R_GLK     ||
        lkDir := filepath.Join(td.AbsPath, opsRelLinksDir)                                                           // | || [B.3] LK_DIR    ||
        return c.runCmd(lkDir, []string{"GOPROXY=off"},                                                              // | || [B.3] RUN_GLK   ||
            "go", "test", "-count=1", "-race", "./tests/...")                                                        // | || [B.3] RUN_GLK2  ||
    case "go_bridge_race":                                                                                           // | || [B.3] R_GBR     ||
        brDir := filepath.Join(td.AbsPath, opsRelBridgeDir)                                                          // | || [B.3] BR_DIR    ||
        return c.runCmd(brDir, []string{"GOPROXY=off"},                                                              // | || [B.3] RUN_GBR   ||
            "go", "test", "-count=1", "-race", "./tests/...")                                                        // | || [B.3] RUN_GBR2  ||
    case "go_pdf_race":                                                                                              // | || [B.3] R_GPDF    ||
        pdDir := filepath.Join(td.AbsPath, opsRelPDFDir)                                                             // | || [B.3] PD_DIR    ||
        return c.runCmd(pdDir, []string{"GOPROXY=off"},                                                              // | || [B.3] RUN_GPDF  ||
            "go", "test", "-count=1", "-race", "./tests/...")                                                        // | || [B.3] RUN_GPDF2 ||
    default:                                                                                                         // | || [B.3] R_DEF     ||
        return fmt.Errorf("unsupported Track 7 test rung %q", label)                                                 // | || [B.3] ERR_DEF   ||
    }                                                                                                                // | || [B.3] END_SW7   ||
}                                                                                                                    // | || [B.3] END_RT7R  ||
                                                                                                                     // | || [B.3] SP_T7B    ||
func (c *Context) runTrack7TestRungFiltered(                                                                         // | || [B.3] FN_RT7F   ||
    ts presets.TrackSpec, td workspace.TrackDir, label string, filters []string,                                     // | || [B.3] RT7F_ARG  ||
) error {                                                                                                            // | || [B.3] RT7F_RET  ||
    if len(filters) == 0 {                                                                                           // | || [B.3] CHK_0F    ||
        return c.runTrack7TestRung(ts, td, label)                                                                    // | || [B.3] CALL_ALL  ||
    }                                                                                                                // | || [B.3] END_0F    ||
    manifest := filepath.Join(td.AbsPath, ts.CargoManifest)                                                          // | || [B.3] T7F_MAN   ||
    var args []string                                                                                                // | || [B.3] T7F_ARGS  ||
    switch label {                                                                                                   // | || [B.3] SW_T7F    ||
    case "rust_lib":                                                                                                 // | || [B.3] F_LIB     ||
        args = []string{"test", "--manifest-path", manifest, "--lib", "--"}                                          // | || [B.3] F_LIBA    ||
    case "rust_unit":                                                                                                // | || [B.3] F_UNT     ||
        args = []string{"test", "--manifest-path", manifest, "--test", "unit_tests", "--"}                           // | || [B.3] F_UNTA    ||
    case "rust_functional":                                                                                          // | || [B.3] F_FNC     ||
        args = []string{"test", "--manifest-path", manifest, "--test", "functional_tests", "--"}                     // | || [B.3] F_FNCA    ||
    case "rust_integrated":                                                                                          // | || [B.3] F_INT     ||
        args = []string{"test", "--manifest-path", manifest, "--test", "integrated_tests", "--"}                     // | || [B.3] F_INTA    ||
    default:                                                                                                         // | || [B.3] F_DEF     ||
        return c.runTrack7TestRung(ts, td, label)                                                                    // | || [B.3] F_DEFA    ||
    }                                                                                                                // | || [B.3] END_SWF   ||
    args = append(args, filters...)                                                                                  // | || [B.3] ADD_FLT   ||
    return c.runCmd(td.AbsPath, nil, "cargo", args...)                                                               // | || [B.3] RUN_FLT   ||
}                                                                                                                    // | || [B.3] END_RT7F  ||
                                                                                                                     // | || [B.3] SP_T7B    ||
func (c *Context) testTrack7(ts presets.TrackSpec, td workspace.TrackDir) error {                                    // | || [B.3] FN_TT7    ||
    var ldg *BatonLedger                                                                                             // | || [B.3] T7_LDG    ||
    if !c.Opts.DryRun {                                                                                              // | || [B.3] CHK_DRY   ||
        ldg = LoadBatonLedger(c.Root)                                                                                // | || [B.3] LD_LDG    ||
    }                                                                                                                // | || [B.3] END_DRY   ||
    rungs := Track7TestRungs()                                                                                       // | || [B.3] GET_RNG   ||
    matched, cached, executed := 0, 0, 0                                                                             // | || [B.3] CNT_INI   ||
    for _, r := range rungs {                                                                                        // | || [B.3] LP_RNG    ||
        if c.Opts.Label != "" && !strings.Contains(r.Label, c.Opts.Label) {                                          // | || [B.3] FLT_LBL   ||
            continue                                                                                                 // | || [B.3] SKP_LBL   ||
        }                                                                                                            // | || [B.3] END_LBL   ||
        matched++                                                                                                    // | || [B.3] INC_MTC   ||
        var dig string                                                                                               // | || [B.3] RNG_DIG   ||
        if !c.Opts.DryRun && ldg != nil {                                                                            // | || [B.3] CHK_BTN   ||
            if d, dErr := Track7TestRungDigest(c.Root, c.Tracks, r.Label); dErr == nil {                             // | || [B.3] DO_DIG    ||
                dig = d                                                                                              // | || [B.3] SET_DIG   ||
                if hit, reu, lim := ldg.CheckAndTouch(r.Key, dig, c.Opts.Force); hit {                               // | || [B.3] CHK_HIT   ||
                    _ = ldg.Save()                                                                                   // | || [B.3] SAV_HIT   ||
                    _, _ = fmt.Fprintf(c.Out,                                                                        // | || [B.3] PRT_HIT   ||
                        "OMNI [test t7:%s] [BATON +1:PROCEED] (reuses=%d/%d)\n", r.Label, reu, lim)                  // | || [B.3] PRT_HT2   ||
                    cached++                                                                                         // | || [B.3] INC_CAC   ||
                    continue                                                                                         // | || [B.3] CNT_HIT   ||
                }                                                                                                    // | || [B.3] END_HIT   ||
            }                                                                                                        // | || [B.3] END_DIG   ||
            if c.Opts.Label == "" {                                                                                  // | || [B.3] CHK_SLC   ||
                slices, sErr := Track7RungSlices(c.Root, c.Tracks, r.Label)                                          // | || [B.3] GET_SLC   ||
                if sErr == nil && len(slices) > 0 {                                                                  // | || [B.3] HAS_SLC   ||
                    var dirty []Track7TestSliceSpec                                                                  // | || [B.3] SL_DRT    ||
                    var dirtyFlts []string                                                                           // | || [B.3] SL_FLTS   ||
                    seenFlt := make(map[string]bool)                                                                 // | || [B.3] SL_SEEN   ||
                    for _, sl := range slices {                                                                      // | || [B.3] LP_SLC    ||
                        if hit, _, _ := ldg.CheckAndTouch(sl.Key, sl.Digest, c.Opts.Force); hit {                    // | || [B.3] HIT_SLC   ||
                            continue                                                                                 // | || [B.3] CNT_SLC   ||
                        }                                                                                            // | || [B.3] END_HSL   ||
                        dirty = append(dirty, sl)                                                                    // | || [B.3] ADD_DRT   ||
                        for _, f := range sl.Filters {                                                               // | || [B.3] LP_FLT    ||
                            if !seenFlt[f] {                                                                         // | || [B.3] CHK_SF    ||
                                seenFlt[f] = true                                                                    // | || [B.3] SET_SF    ||
                                dirtyFlts = append(dirtyFlts, f)                                                     // | || [B.3] ADD_DF    ||
                            }                                                                                        // | || [B.3] END_SF    ||
                        }                                                                                            // | || [B.3] END_LF    ||
                    }                                                                                                // | || [B.3] END_LS    ||
                    if len(dirty) == 0 {                                                                             // | || [B.3] ALL_WRM   ||
                        if dig != "" {                                                                               // | || [B.3] MNT_TOP   ||
                            ldg.Mint(r.Key, dig, r.Rail, 0)                                                          // | || [B.3] DO_MTOP   ||
                        }                                                                                            // | || [B.3] END_MT    ||
                        _ = ldg.Save()                                                                               // | || [B.3] SAV_WRM   ||
                        _, _ = fmt.Fprintf(c.Out,                                                                    // | || [B.3] PRT_WRM   ||
                            "OMNI [test t7:%s] [BATON +1:PROCEED] (slices=%d/%d)\n",                                 // | || [B.3] PRT_WR2   ||
                            r.Label, len(slices), len(slices))                                                       // | || [B.3] PRT_WR3   ||
                        cached++                                                                                     // | || [B.3] INC_WRM   ||
                        continue                                                                                     // | || [B.3] CNT_WRM   ||
                    }                                                                                                // | || [B.3] END_WRM   ||
                    rStart := time.Now()                                                                             // | || [B.3] SL_T0     ||
                    if len(dirty) < len(slices) {                                                                    // | || [B.3] PART_SL   ||
                        err := c.runTrack7TestRungFiltered(ts, td, r.Label, dirtyFlts)                               // | || [B.3] DO_PSL    ||
                        if err != nil {                                                                              // | || [B.3] CHK_PSL   ||
                            return err                                                                               // | || [B.3] ERR_PSL   ||
                        }                                                                                            // | || [B.3] END_PSL   ||
                    } else {                                                                                         // | || [B.3] FULL_SL   ||
                        if err := c.runTrack7TestRung(ts, td, r.Label); err != nil {                                 // | || [B.3] DO_FSL    ||
                            return err                                                                               // | || [B.3] ERR_FSL   ||
                        }                                                                                            // | || [B.3] END_FSL   ||
                    }                                                                                                // | || [B.3] END_XSL   ||
                    durMs := time.Since(rStart).Milliseconds()                                                       // | || [B.3] SL_DUR    ||
                    executed++                                                                                       // | || [B.3] INC_EXS   ||
                    for _, sl := range dirty {                                                                       // | || [B.3] LP_MNT    ||
                        ldg.Mint(sl.Key, sl.Digest, sl.Rail, durMs)                                                  // | || [B.3] DO_MSL    ||
                    }                                                                                                // | || [B.3] END_LPM   ||
                    if dig != "" {                                                                                   // | || [B.3] CHK_MDG   ||
                        ldg.Mint(r.Key, dig, r.Rail, durMs)                                                          // | || [B.3] DO_MDG    ||
                    }                                                                                                // | || [B.3] END_MDG   ||
                    _ = ldg.Save()                                                                                   // | || [B.3] SAV_SL    ||
                    if len(dirty) < len(slices) {                                                                    // | || [B.3] PRT_PS0   ||
                        _, _ = fmt.Fprintf(c.Out,                                                                    // | || [B.3] PRT_PS1   ||
                            "OMNI [test t7:%s] [SLICE-BATON +1:PROCEED] (dirty=%d/%d)\n",                            // | || [B.3] PRT_PS2   ||
                            r.Label, len(dirty), len(slices))                                                        // | || [B.3] PRT_PS3   ||
                    }                                                                                                // | || [B.3] END_PS0   ||
                    continue                                                                                         // | || [B.3] CNT_DSL   ||
                }                                                                                                    // | || [B.3] END_HSL2  ||
            }                                                                                                        // | || [B.3] END_CSL   ||
        }                                                                                                            // | || [B.3] END_BTN   ||
        rStart := time.Now()                                                                                         // | || [B.3] RNG_T0    ||
        if err := c.runTrack7TestRung(ts, td, r.Label); err != nil {                                                 // | || [B.3] DO_RNG    ||
            return err                                                                                               // | || [B.3] ERR_RNG   ||
        }                                                                                                            // | || [B.3] END_RNG   ||
        executed++                                                                                                   // | || [B.3] INC_EXE   ||
        if ldg != nil && dig != "" {                                                                                 // | || [B.3] CHK_MNT   ||
            ldg.Mint(r.Key, dig, r.Rail, time.Since(rStart).Milliseconds())                                          // | || [B.3] DO_MNT    ||
            _ = ldg.Save()                                                                                           // | || [B.3] SAV_MNT   ||
        }                                                                                                            // | || [B.3] END_MNT   ||
    }                                                                                                                // | || [B.3] END_LP    ||
    if c.Opts.Label != "" && matched == 0 {                                                                          // | || [B.3] CHK_0M    ||
        return fmt.Errorf("no Track 7 test rung matched label %q", c.Opts.Label)                                     // | || [B.3] ERR_0M    ||
    }                                                                                                                // | || [B.3] END_0M    ||
    _, _ = fmt.Fprintf(c.Out,                                                                                        // | || [B.3] PRT_SUM   ||
        "OMNI [test t7] ladders=2 rungs=%d cached=%d executed=%d VERDICT: +1:PROCEED\n",                             // | || [B.3] PRT_SM2   ||
        matched, cached, executed)                                                                                   // | || [B.3] PRT_SM3   ||
    return nil                                                                                                       // | || [B.3] OK_TT7    ||
}                                                                                                                    // | || [B.3] END_TT7   ||
                                                                                                                     // | || [B.3] SP_L7B    ||
func (c *Context) lintTrack7(ts presets.TrackSpec, td workspace.TrackDir) error {                                    // | || [B.3] FN_LT7    ||
    var ldg *BatonLedger                                                                                             // | || [B.3] LT7_LDG   ||
    if !c.Opts.DryRun {                                                                                              // | || [B.3] CHK_LDR   ||
        ldg = LoadBatonLedger(c.Root)                                                                                // | || [B.3] LD_LLDG   ||
    }                                                                                                                // | || [B.3] END_LDR   ||
    manifest := filepath.Join(td.AbsPath, ts.CargoManifest)                                                          // | || [B.3] L7_MAN    ||
    scfMan := filepath.Join(td.AbsPath, opsRelScaffoldDir, "Cargo.toml")                                             // | || [B.3] L7_SMAN   ||
    goDir := filepath.Join(td.AbsPath, ts.GoModule)                                                                  // | || [B.3] L7_GO     ||
    type lintSpec struct {                                                                                           // | || [B.3] L7_SPEC   ||
        label, key, rail string                                                                                      // | || [B.3] L7_FLD    ||
        run              func() error                                                                                // | || [B.3] L7_RUN    ||
    }                                                                                                                // | || [B.3] L7_SEND   ||
    rungs := []lintSpec{                                                                                             // | || [B.3] L7_RNGS   ||
        {                                                                                                            // | || [B.3] L7_R1B    ||
            label: "rust_clippy", key: "t7:lint:rust_clippy", rail: "semantic",                                      // | || [B.3] L7_R1M    ||
            run: func() error {                                                                                      // | || [B.3] L7_R1F    ||
                return c.runCmd(td.AbsPath, nil, "cargo", "clippy", "--manifest-path",                               // | || [B.3] L7_R1C    ||
                    manifest, "--all-targets", "--", "-D", "warnings")                                               // | || [B.3] L7_R1C2   ||
            },                                                                                                       // | || [B.3] L7_R1E    ||
        },                                                                                                           // | || [B.3] L7_R1X    ||
        {                                                                                                            // | || [B.3] L7_R1SB   ||
            label: "rust_scaffold_clippy", key: "t7:lint:rust_scaffold_clippy", rail: "semantic",                    // | || [B.3] L7_R1SM   ||
            run: func() error {                                                                                      // | || [B.3] L7_R1SF   ||
                return c.runCmd(td.AbsPath, nil, "cargo", "clippy", "--manifest-path",                               // | || [B.3] L7_R1SC   ||
                    scfMan, "--all-targets", "--", "-D", "warnings")                                                 // | || [B.3] L7_R1SC2  ||
            },                                                                                                       // | || [B.3] L7_R1SE   ||
        },                                                                                                           // | || [B.3] L7_R1SX   ||
        {                                                                                                            // | || [B.3] L7_R2B    ||
            label: "go_vet", key: "t7:test:go_vet", rail: "semantic",                                                // | || [B.3] L7_R2M    ||
            run: func() error {                                                                                      // | || [B.3] L7_R2F    ||
                env := []string{"CGO_ENABLED=0", "GOPROXY=off"}                                                      // | || [B.3] L7_R2E0   ||
                return c.runCmd(goDir, env, "go", "vet", "./...")                                                    // | || [B.3] L7_R2C    ||
            },                                                                                                       // | || [B.3] L7_R2E    ||
        },                                                                                                           // | || [B.3] L7_R2X    ||
        {                                                                                                            // | || [B.3] L7_R3B    ||
            label: "self_audit", key: "t7:lint:self_audit", rail: "mixed",                                           // | || [B.3] L7_R3M    ||
            run: func() error { return c.runCmd(c.Root, nil, c.omnicheckPath(), "self-audit") },                     // | || [B.3] L7_R3F    ||
        },                                                                                                           // | || [B.3] L7_R3X    ||
        {                                                                                                            // | || [B.3] L7_R4B    ||
            label: "scaffold_self_audit", key: "t7:lint:scaffold_self_audit", rail: "mixed",                         // | || [B.3] L7_R4M    ||
            run: func() error { return c.runCmd(c.Root, nil, c.omniscaffoldPath(), "self-audit") },                  // | || [B.3] L7_R4F    ||
        },                                                                                                           // | || [B.3] L7_R4X    ||
    }                                                                                                                // | || [B.3] L7_REND   ||
    cached, executed := 0, 0                                                                                         // | || [B.3] L7_CNT    ||
    for _, r := range rungs {                                                                                        // | || [B.3] LP_L7     ||
        var dig string                                                                                               // | || [B.3] L7_DIG    ||
        if !c.Opts.DryRun && ldg != nil {                                                                            // | || [B.3] CHK_L7B   ||
            toolBin := ""                                                                                            // | || [B.3] TB_L7     ||
            if r.label == "self_audit" {                                                                             // | || [B.3] IF_SA     ||
                toolBin = c.omnicheckPath()                                                                          // | || [B.3] SET_TB    ||
            } else if r.label == "scaffold_self_audit" {                                                             // | || [B.3] IF_SSA    ||
                toolBin = c.omniscaffoldPath()                                                                       // | || [B.3] SET_STB   ||
            }                                                                                                        // | || [B.3] END_SA    ||
            if d, dErr := Track7LintRungDigest(c.Root, td, r.label, toolBin); dErr == nil {                          // | || [B.3] DIG_L7    ||
                dig = d                                                                                              // | || [B.3] SET_LD7   ||
                if hit, reu, lim := ldg.CheckAndTouch(r.key, dig, c.Opts.Force); hit {                               // | || [B.3] HIT_L7    ||
                    _ = ldg.Save()                                                                                   // | || [B.3] SAV_L7    ||
                    _, _ = fmt.Fprintf(c.Out,                                                                        // | || [B.3] PRT_L7    ||
                        "OMNI [lint t7:%s] [BATON +1:PROCEED] (reuses=%d/%d)\n", r.label, reu, lim)                  // | || [B.3] PRT_L72   ||
                    cached++                                                                                         // | || [B.3] INC_LC7   ||
                    continue                                                                                         // | || [B.3] CNT_L7    ||
                }                                                                                                    // | || [B.3] END_HL7   ||
            }                                                                                                        // | || [B.3] END_DL7   ||
        }                                                                                                            // | || [B.3] END_CL7   ||
        rStart := time.Now()                                                                                         // | || [B.3] L7_T0     ||
        if err := r.run(); err != nil {                                                                              // | || [B.3] DO_L7     ||
            return err                                                                                               // | || [B.3] ERR_L7    ||
        }                                                                                                            // | || [B.3] END_DL    ||
        executed++                                                                                                   // | || [B.3] INC_LE7   ||
        if ldg != nil && dig != "" {                                                                                 // | || [B.3] MNT_L7    ||
            ldg.Mint(r.key, dig, r.rail, time.Since(rStart).Milliseconds())                                          // | || [B.3] DO_ML7    ||
            _ = ldg.Save()                                                                                           // | || [B.3] SV_ML7    ||
        }                                                                                                            // | || [B.3] END_ML7   ||
    }                                                                                                                // | || [B.3] END_LPL   ||
    _, _ = fmt.Fprintf(c.Out,                                                                                        // | || [B.3] PRT_LS    ||
        "OMNI [lint t7] rungs=5 cached=%d executed=%d VERDICT: +1:PROCEED\n", cached, executed)                      // | || [B.3] PRT_LS2   ||
    return nil                                                                                                       // | || [B.3] OK_LT7    ||
}                                                                                                                    // | || [B.3] END_LT7   ||
                                                                                                                     // | || [B.3] SP_B3E    ||
func (c *Context) lintTrack(tid string) error {                                                                      // | || [B.3] FN_LNT    ||
    ts, ok := presets.ResolveTrack(c.Manifest, tid)                                                                  // | || [B.3] RES_TS    ||
    td, hasDir := c.Tracks[tid]                                                                                      // | || [B.3] GET_TD    ||
    if !ok || !hasDir {                                                                                              // | || [B.3] CHK_TD    ||
        return fmt.Errorf("track %q unavailable", tid)                                                               // | || [B.3] ERR_TD    ||
    }                                                                                                                // | || [B.3] END_TD    ||
    if tid == "t7" {                                                                                                 // | || [B.3] IF_LT7    ||
        return c.lintTrack7(ts, td)                                                                                  // | || [B.3] CALL_LT7  ||
    }                                                                                                                // | || [B.3] END_LT7C  ||
    var ldg *BatonLedger                                                                                             // | || [B.3] LNT_LDG   ||
    var lntDig string                                                                                                // | || [B.3] LNT_DIG   ||
    lntKey := tid + ":lint"                                                                                          // | || [B.3] LNT_KEY   ||
    if !c.Opts.DryRun {                                                                                              // | || [B.3] CHK_LNTB  ||
        ldg = LoadBatonLedger(c.Root)                                                                                // | || [B.3] LD_LNTL   ||
        toolBin := ""                                                                                                // | || [B.3] TB_DEF    ||
        if tid == "t7" {                                                                                             // | || [B.3] TB_T7     ||
            toolBin = c.omnicheckPath()                                                                              // | || [B.3] TB_OC     ||
        }                                                                                                            // | || [B.3] END_TBT   ||
        if d, dErr := TrackInputDigest(c.Root, tid, td, "semantic", toolBin); dErr == nil {                          // | || [B.3] DIG_LNT   ||
            lntDig = d                                                                                               // | || [B.3] SET_LD    ||
            if hit, reu, lim := ldg.CheckAndTouch(lntKey, lntDig, c.Opts.Force); hit {                               // | || [B.3] HIT_LNT   ||
                _ = ldg.Save()                                                                                       // | || [B.3] SAV_LNT   ||
                _, _ = fmt.Fprintf(c.Out,                                                                            // | || [B.3] PRT_LNT   ||
                    "OMNI [lint %s] [BATON +1:PROCEED] (reuses=%d/%d)\n", tid, reu, lim)                             // | || [B.3] PRT_LNT2  ||
                return nil                                                                                           // | || [B.3] RET_LNT   ||
            }                                                                                                        // | || [B.3] END_HLN   ||
        }                                                                                                            // | || [B.3] END_DLN   ||
    }                                                                                                                // | || [B.3] END_CLB   ||
    t0 := time.Now()                                                                                                 // | || [B.3] LNT_T0    ||
    manifest := filepath.Join(td.AbsPath, ts.CargoManifest)                                                          // | || [B.3] MAN_PTH   ||
    if err := c.runCmd(td.AbsPath, nil, "cargo", "clippy", "--manifest-path",                                        // | || [B.3] DO_CLP    ||
        manifest, "--all-targets", "--", "-D", "warnings"); err != nil {                                             // | || [B.3] CLP_ARGS  ||
        return err                                                                                                   // | || [B.3] ERR_CLP   ||
    }                                                                                                                // | || [B.3] END_CLP   ||
    if tid == "t7" {                                                                                                 // | || [B.3] IF_T7     ||
        goDir := filepath.Join(td.AbsPath, ts.GoModule)                                                              // | || [B.3] GO_DIR    ||
        if err := c.runCmd(goDir, nil, "go", "vet", "./..."); err != nil {                                           // | || [B.3] GV_T7     ||
            return err                                                                                               // | || [B.3] ERR_GVT7  ||
        }                                                                                                            // | || [B.3] END_GVT7  ||
        if err := c.runCmd(c.Root, nil, c.omnicheckPath(), "self-audit"); err != nil {                               // | || [B.3] DO_SA     ||
            return err                                                                                               // | || [B.3] ERR_SA    ||
        }                                                                                                            // | || [B.3] END_SA    ||
    }                                                                                                                // | || [B.3] END_T7    ||
    if ldg != nil && lntDig != "" {                                                                                  // | || [B.3] MNT_LNT   ||
        ldg.Mint(lntKey, lntDig, "semantic", time.Since(t0).Milliseconds())                                          // | || [B.3] DO_MLN    ||
        _ = ldg.Save()                                                                                               // | || [B.3] SV_MLN    ||
    }                                                                                                                // | || [B.3] END_MLN   ||
    return nil                                                                                                       // | || [B.3] LNT_OK    ||
}                                                                                                                    // | || [B.3] LNT_END   ||
                                                                                                                     // | || [B.3] SP_B3F    ||
func isSkippedWalkDir(name string) bool {                                                                            // | || [B.3] FN_SKP    ||
    return name == ".git" || name == "target" || name == ".aliases" || name == ".obsidian"                           // | || [B.3] SKP_CHK   ||
}                                                                                                                    // | || [B.3] SKP_END   ||
                                                                                                                     // | || [B.3] SP_B3G    ||
func isOptionACandidate(path string, raw []byte) bool {                                                              // | || [B.3] FN_OPTA   ||
    base := filepath.Base(path)                                                                                      // | || [B.3] BASE_N    ||
    ext := strings.ToLower(filepath.Ext(base))                                                                       // | || [B.3] EXT_N     ||
    supported := base == "CMakeLists.txt" || base == "go.mod" || base == "Makefile" ||                               // | || [B.3] SUP_B     ||
        strings.HasPrefix(base, "Modelfile") ||                                                                      // | || [B.3] SUP_MF    ||
        ext == ".h" || ext == ".c" || ext == ".cpp" || ext == ".hpp" ||                                              // | || [B.3] SUP_E1    ||
        ext == ".go" || ext == ".rs" || ext == ".toml" || ext == ".tablet" ||                                        // | || [B.3] SUP_E2    ||
        ext == ".frame" || ext == ".slate" || ext == ".cmake" ||                                                     // | || [B.3] SUP_E3    ||
        ext == ".sh" || ext == ".omni" || ext == ".tape" ||                                                          // | || [B.3] SUP_E4    ||
        ext == ".service" || ext == ".timer"                                                                         // | || [B.3] SUP_E5    ||
    if !supported {                                                                                                  // | || [B.3] NOT_SUP   ||
        return false                                                                                                 // | || [B.3] RET_NSUP  ||
    }                                                                                                                // | || [B.3] END_NSUP  ||
    return bytes.Contains(raw, []byte("BLOCK 1:")) && bytes.Contains(raw, []byte("+===="))                           // | || [B.3] CHK_HULL  ||
}                                                                                                                    // | || [B.3] OPTA_END  ||
                                                                                                                     // | || [B.3] SP_B3H    ||
func collectFmtFiles(trackDir string) ([]string, error) {                                                            // | || [B.3] FN_CFMT   ||
    var files []string                                                                                               // | || [B.3] SL_FMT    ||
    err := filepath.WalkDir(trackDir, func(p string, d fs.DirEntry, err error) error {                               // | || [B.3] WLK_FMT   ||
        if err != nil {                                                                                              // | || [B.3] CHK_WE    ||
            return err                                                                                               // | || [B.3] RET_WE    ||
        }                                                                                                            // | || [B.3] END_WE    ||
        if d.IsDir() {                                                                                               // | || [B.3] IF_DIR    ||
            if isSkippedWalkDir(d.Name()) || strings.Contains(filepath.ToSlash(p), "/templates/") {                  // | || [B.3] SKP_TPL   ||
                return filepath.SkipDir                                                                              // | || [B.3] DO_SKPD   ||
            }                                                                                                        // | || [B.3] END_SKP   ||
            return nil                                                                                               // | || [B.3] CONT_D    ||
        }                                                                                                            // | || [B.3] END_DIR   ||
        info, statErr := d.Info()                                                                                    // | || [B.3] GET_INF   ||
        if statErr != nil || info.Size() == 0 {                                                                      // | || [B.3] SKP_ZERO  ||
            return nil                                                                                               // | || [B.3] RET_ZRO   ||
        }                                                                                                            // | || [B.3] END_ZERO  ||
        raw, rdErr := os.ReadFile(p)                                                                                 // | || [B.3] RD_RAW    ||
        if rdErr == nil && isOptionACandidate(p, raw) {                                                              // | || [B.3] CHK_OA    ||
            files = append(files, p)                                                                                 // | || [B.3] ADD_OA    ||
        }                                                                                                            // | || [B.3] END_OA    ||
        return nil                                                                                                   // | || [B.3] WALK_OK   ||
    })                                                                                                               // | || [B.3] END_WLK   ||
    sort.Strings(files)                                                                                              // | || [B.3] SRT_FMT   ||
    return files, err                                                                                                // | || [B.3] RET_CFMT  ||
}                                                                                                                    // | || [B.3] CFMT_END  ||
                                                                                                                     // | || [B.3] SP_B3I    ||
func collectSealedFiles(trackDir string) ([]string, error) {                                                         // | || [B.3] FN_CSEAL  ||
    var files []string                                                                                               // | || [B.3] SL_SEAL   ||
    err := filepath.WalkDir(trackDir, func(p string, d fs.DirEntry, err error) error {                               // | || [B.3] WLK_SL    ||
        if err != nil {                                                                                              // | || [B.3] CHK_SWE   ||
            return err                                                                                               // | || [B.3] RET_SWE   ||
        }                                                                                                            // | || [B.3] END_SWE   ||
        slash := filepath.ToSlash(p)                                                                                 // | || [B.3] TO_SL     ||
        if d.IsDir() {                                                                                               // | || [B.3] IF_SDIR   ||
            if isSkippedWalkDir(d.Name()) ||                                                                         // | || [B.3] SKP_SD    ||
                strings.Contains(slash, "/templates") ||                                                             // | || [B.3] SKP_STPL  ||
                strings.Contains(slash, "/validator/ledger") {                                                       // | || [B.3] SKP_SLDG  ||
                return filepath.SkipDir                                                                              // | || [B.3] DO_SSKP   ||
            }                                                                                                        // | || [B.3] END_SSKP  ||
            return nil                                                                                               // | || [B.3] CONT_SD   ||
        }                                                                                                            // | || [B.3] END_SDIR  ||
        info, statErr := d.Info()                                                                                    // | || [B.3] GET_SINF  ||
        if statErr != nil || info.Size() == 0 {                                                                      // | || [B.3] SKP_SZ    ||
            return nil                                                                                               // | || [B.3] RET_SZ    ||
        }                                                                                                            // | || [B.3] END_SZ    ||
        raw, rdErr := os.ReadFile(p)                                                                                 // | || [B.3] RD_SRAW   ||
        hasSeal := rdErr == nil && (bytes.Contains(raw, []byte("@scripture_seal OMNI-SEAL-")) ||                     // | || [B.3] CHK_SEAL1 ||
            bytes.Contains(raw, []byte("\"scripture_seal\": \"OMNI-SEAL-")))                                         // | || [B.3] CHK_SEAL2 ||
        if hasSeal {                                                                                                 // | || [B.3] CHK_SEAL  ||
            if !bytes.Contains(raw, []byte("<24-HEX-HMAC96>")) {                                                     // | || [B.3] NOT_PH    ||
                files = append(files, p)                                                                             // | || [B.3] ADD_SL    ||
            }                                                                                                        // | || [B.3] END_NPH   ||
        }                                                                                                            // | || [B.3] END_CSL   ||
        return nil                                                                                                   // | || [B.3] SWLK_OK   ||
    })                                                                                                               // | || [B.3] END_SWLK  ||
    sort.Strings(files)                                                                                              // | || [B.3] SRT_SL    ||
    return files, err                                                                                                // | || [B.3] RET_CSL   ||
}                                                                                                                    // | || [B.3] CSEAL_END ||
                                                                                                                     // | || [B.3] SP_B3J    ||
func (c *Context) omnicheckStamp() string {                                                                          // | || [B.3] FN_OCST   ||
    if dig, err := RawFileDigest(c.omnicheckPath()); err == nil {                                                    // | || [B.3] ST_OC     ||
        return "oc:" + dig                                                                                           // | || [B.3] FMT_OC    ||
    }                                                                                                                // | || [B.3] END_SOC   ||
    return "oc:absent"                                                                                               // | || [B.3] RET_NOC   ||
}                                                                                                                    // | || [B.3] END_OCST  ||
func (c *Context) runPerFileRawBaton(                                                                                // | || [B.3] FN_PFRB   ||
    verb, tid, trackRoot string, files []string, ocArgsPrefix []string,                                              // | || [B.3] FN_PFRB2  ||
) error {                                                                                                            // | || [B.3] FN_PFRB3  ||
    if c.Opts.DryRun {                                                                                               // | || [B.3] DRY_PF    ||
        args := append(append([]string{}, ocArgsPrefix...), files...)                                                // | || [B.3] DRY_A     ||
        return c.runCmd(c.Root, nil, c.omnicheckPath(), args...)                                                     // | || [B.3] DRY_RUN   ||
    }                                                                                                                // | || [B.3] END_DPF   ||
    ldg := LoadBatonLedger(c.Root)                                                                                   // | || [B.3] LD_PF     ||
    stamp := c.omnicheckStamp()                                                                                      // | || [B.3] ST_PF     ||
    type dirtyFile struct {                                                                                          // | || [B.3] DF_TYP    ||
        path string                                                                                                  // | || [B.3] DF_P      ||
        key  string                                                                                                  // | || [B.3] DF_K      ||
        dig  string                                                                                                  // | || [B.3] DF_D      ||
    }                                                                                                                // | || [B.3] DF_END    ||
    var dirty []dirtyFile                                                                                            // | || [B.3] SL_DRT    ||
    batonHits := 0                                                                                                   // | || [B.3] BH_0      ||
    for _, f := range files {                                                                                        // | || [B.3] LP_PF     ||
        rel, _ := filepath.Rel(trackRoot, f)                                                                         // | || [B.3] REL_PF    ||
        key := verb + ":" + tid + ":" + filepath.ToSlash(rel)                                                        // | || [B.3] KEY_PF    ||
        rawDig, rErr := RawFileDigest(f)                                                                             // | || [B.3] RAW_PF    ||
        dig := ""                                                                                                    // | || [B.3] DIG_0     ||
        if rErr == nil {                                                                                             // | || [B.3] CHK_RD    ||
            dig = RawBytesDigest([]byte(stamp + "|" + rawDig))                                                       // | || [B.3] CMB_DIG   ||
            if hit, _, _ := ldg.CheckAndTouch(key, dig, c.Opts.Force); hit {                                         // | || [B.3] HIT_PF    ||
                batonHits++                                                                                          // | || [B.3] INC_BH    ||
                continue                                                                                             // | || [B.3] CNT_PF    ||
            }                                                                                                        // | || [B.3] END_HPF   ||
        }                                                                                                            // | || [B.3] END_CRD   ||
        dirty = append(dirty, dirtyFile{path: f, key: key, dig: dig})                                                // | || [B.3] ADD_DF    ||
    }                                                                                                                // | || [B.3] END_LPF   ||
    if len(dirty) == 0 {                                                                                             // | || [B.3] ALL_PF    ||
        _ = ldg.Save()                                                                                               // | || [B.3] SAV_PF    ||
        _, _ = fmt.Fprintf(c.Out,                                                                                    // | || [B.3] PRT_PF0   ||
            "OMNI [%s %s] files=%d (live=0 baton=%d) [BATON +1:PROCEED]\n",                                          // | || [B.3] PRT_PF1   ||
            verb, tid, len(files), batonHits)                                                                        // | || [B.3] PRT_PF2   ||
        return nil                                                                                                   // | || [B.3] RET_PF0   ||
    }                                                                                                                // | || [B.3] END_APF   ||
    dirtyPaths := make([]string, len(dirty))                                                                         // | || [B.3] MK_DP     ||
    for i, d := range dirty {                                                                                        // | || [B.3] LP_DP     ||
        dirtyPaths[i] = d.path                                                                                       // | || [B.3] SET_DP    ||
    }                                                                                                                // | || [B.3] END_LDP   ||
    t0 := time.Now()                                                                                                 // | || [B.3] T_PF      ||
    args := append(append([]string{}, ocArgsPrefix...), dirtyPaths...)                                               // | || [B.3] BLD_A     ||
    if err := c.runCmd(c.Root, nil, c.omnicheckPath(), args...); err != nil {                                        // | || [B.3] RUN_PF    ||
        return err                                                                                                   // | || [B.3] ERR_PF    ||
    }                                                                                                                // | || [B.3] END_RPF   ||
    durMs := time.Since(t0).Milliseconds()                                                                           // | || [B.3] DUR_PF    ||
    for _, d := range dirty {                                                                                        // | || [B.3] LP_MPF    ||
        if d.dig != "" {                                                                                             // | || [B.3] CHK_MD    ||
            ldg.Mint(d.key, d.dig, "raw", durMs)                                                                     // | || [B.3] MNT_PF    ||
        }                                                                                                            // | || [B.3] END_MD    ||
    }                                                                                                                // | || [B.3] END_LMP   ||
    _ = ldg.Save()                                                                                                   // | || [B.3] SV_MPF    ||
    _, _ = fmt.Fprintf(c.Out, "OMNI [%s %s] files=%d (live=%d baton=%d) VERDICT: +1:PROCEED\n",                      // | || [B.3] PRT_PF    ||
        verb, tid, len(files), len(dirty), batonHits)                                                                // | || [B.3] PRT_PF2   ||
    return nil                                                                                                       // | || [B.3] OK_PF     ||
}                                                                                                                    // | || [B.3] END_PFRB  ||
func (c *Context) fmtTrack(tid string) error {                                                                       // | || [B.3] FN_FMTT   ||
    td, ok := c.Tracks[tid]                                                                                          // | || [B.3] GET_FTD   ||
    if !ok {                                                                                                         // | || [B.3] CHK_FTD   ||
        return fmt.Errorf("track %q unavailable", tid)                                                               // | || [B.3] ERR_FTD   ||
    }                                                                                                                // | || [B.3] END_FTD   ||
    files, err := collectFmtFiles(td.AbsPath)                                                                        // | || [B.3] COL_FMT   ||
    if err != nil {                                                                                                  // | || [B.3] CHK_CFE   ||
        return err                                                                                                   // | || [B.3] RET_CFE   ||
    }                                                                                                                // | || [B.3] END_CFE   ||
    if len(files) == 0 {                                                                                             // | || [B.3] EMPTY_FM  ||
        return nil                                                                                                   // | || [B.3] RET_EFM   ||
    }                                                                                                                // | || [B.3] END_EFM   ||
    if c.Opts.WriteFmt {                                                                                             // | || [B.3] IF_WRT    ||
        args := append([]string{"fmt", "--write"}, files...)                                                         // | || [B.3] BLD_FARG  ||
        return c.runCmd(c.Root, nil, c.omnicheckPath(), args...)                                                     // | || [B.3] RUN_FMT   ||
    }                                                                                                                // | || [B.3] END_WRT   ||
    return c.runPerFileRawBaton("fmt", tid, td.AbsPath, files, []string{"fmt", "--check"})                           // | || [B.3] RUN_FMTB  ||
}                                                                                                                    // | || [B.3] FMTT_END  ||
                                                                                                                     // | || [B.3] SP_B3K    ||
func (c *Context) sealTrack(tid string) error {                                                                      // | || [B.3] FN_SEALT  ||
    td, ok := c.Tracks[tid]                                                                                          // | || [B.3] GET_STD   ||
    if !ok {                                                                                                         // | || [B.3] CHK_STD   ||
        return fmt.Errorf("track %q unavailable", tid)                                                               // | || [B.3] ERR_STD   ||
    }                                                                                                                // | || [B.3] END_STD   ||
    files, err := collectSealedFiles(td.AbsPath)                                                                     // | || [B.3] COL_SL    ||
    if err != nil {                                                                                                  // | || [B.3] CHK_CSE   ||
        return err                                                                                                   // | || [B.3] RET_CSE   ||
    }                                                                                                                // | || [B.3] END_CSE   ||
    if len(files) == 0 {                                                                                             // | || [B.3] EMPTY_SL  ||
        return nil                                                                                                   // | || [B.3] RET_ESL   ||
    }                                                                                                                // | || [B.3] END_ESL   ||
    return c.runPerFileRawBaton("seal", tid, td.AbsPath, files, []string{"seal", "--verify"})                        // | || [B.3] RUN_SLB   ||
}                                                                                                                    // | || [B.3] SEALT_END ||
                                                                                                                     // | || [B.3] SP_B3L    ||
func (c *Context) trackAudit(tid string) error {                                                                     // | || [B.3] FN_TRKA   ||
    td, ok := c.Tracks[tid]                                                                                          // | || [B.3] GET_TTD   ||
    if !ok {                                                                                                         // | || [B.3] CHK_TTD   ||
        return fmt.Errorf("track %q unavailable", tid)                                                               // | || [B.3] ERR_TTD   ||
    }                                                                                                                // | || [B.3] END_TTD   ||
    args := []string{"track"}                                                                                        // | || [B.3] TRK_A0    ||
    modeTag := "full"                                                                                                // | || [B.3] TRK_MOD   ||
    if c.Opts.NoTools {                                                                                              // | || [B.3] TRK_NT    ||
        args = append(args, "--no-tools")                                                                            // | || [B.3] TRK_NTA   ||
        modeTag = "notools"                                                                                          // | || [B.3] TRK_MNT   ||
    }                                                                                                                // | || [B.3] TRK_NTE   ||
    args = append(args, td.AbsPath)                                                                                  // | || [B.3] TRK_AP    ||
    var ldg *BatonLedger                                                                                             // | || [B.3] TRK_LDG   ||
    var dig string                                                                                                   // | || [B.3] TRK_DIG   ||
    key := tid + ":track:" + modeTag                                                                                 // | || [B.3] TRK_KEY   ||
    if !c.Opts.DryRun {                                                                                              // | || [B.3] CHK_TB    ||
        ldg = LoadBatonLedger(c.Root)                                                                                // | || [B.3] LD_TL     ||
        if d, dErr := TrackInputDigest(c.Root, tid, td, "raw", c.omnicheckPath()); dErr == nil {                     // | || [B.3] DIG_T     ||
            dig = d                                                                                                  // | || [B.3] SET_TD    ||
            if hit, reu, lim := ldg.CheckAndTouch(key, dig, c.Opts.Force); hit {                                     // | || [B.3] HIT_TB    ||
                _ = ldg.Save()                                                                                       // | || [B.3] SAV_TB    ||
                _, _ = fmt.Fprintf(c.Out,                                                                            // | || [B.3] PRT_TB    ||
                    "OMNI [track %s] [BATON +1:PROCEED] (reuses=%d/%d)\n", tid, reu, lim)                            // | || [B.3] PRT_TB2   ||
                return nil                                                                                           // | || [B.3] RET_TB    ||
            }                                                                                                        // | || [B.3] END_HTB   ||
        }                                                                                                            // | || [B.3] END_DT    ||
    }                                                                                                                // | || [B.3] END_CTB   ||
    t0 := time.Now()                                                                                                 // | || [B.3] T_TRK     ||
    if err := c.runCmd(c.Root, nil, c.omnicheckPath(), args...); err != nil {                                        // | || [B.3] RUN_TRK   ||
        return err                                                                                                   // | || [B.3] ERR_TRK   ||
    }                                                                                                                // | || [B.3] END_RTR   ||
    if ldg != nil && dig != "" {                                                                                     // | || [B.3] MNT_TRK   ||
        ldg.Mint(key, dig, "raw", time.Since(t0).Milliseconds())                                                     // | || [B.3] DO_MT     ||
        _ = ldg.Save()                                                                                               // | || [B.3] SV_MT     ||
    }                                                                                                                // | || [B.3] END_MT    ||
    return nil                                                                                                       // | || [B.3] OK_TRK    ||
}                                                                                                                    // | || [B.3] TRKA_END  ||
                                                                                                                     // | || [B.3] SP_B3M    ||
func (c *Context) cmdPlaytest() error {                                                                              // | || [B.3] FN_PLY    ||
    tid := "t0"                                                                                                      // | || [B.3] PLY_DEF   ||
    if c.Opts.Target != "" && c.Opts.Target != "all" {                                                               // | || [B.3] IF_PTGT   ||
        tid = c.Opts.Target                                                                                          // | || [B.3] SET_PTGT  ||
    }                                                                                                                // | || [B.3] END_PTGT  ||
    if tid != "t0" && tid != "track0" && tid != "0" {                                                                // | || [B.3] CHK_PT0   ||
        return fmt.Errorf("playtest currently supports t0, got %q", tid)                                             // | || [B.3] ERR_PT0   ||
    }                                                                                                                // | || [B.3] END_PT0   ||
    ts, ok := presets.ResolveTrack(c.Manifest, "t0")                                                                 // | || [B.3] RES_PT0   ||
    td, hasDir := c.Tracks["t0"]                                                                                     // | || [B.3] GET_PTD   ||
    if !ok || !hasDir {                                                                                              // | || [B.3] CHK_PTO   ||
        return errors.New("track 0 unavailable for playtest")                                                        // | || [B.3] ERR_PTO   ||
    }                                                                                                                // | || [B.3] END_PTO   ||
    relTag := "debug"                                                                                                // | || [B.3] PLY_RTG   ||
    if c.Opts.Release {                                                                                              // | || [B.3] IF_PRTG   ||
        relTag = "release"                                                                                           // | || [B.3] SET_PRTG  ||
    }                                                                                                                // | || [B.3] END_PRTG  ||
    var ldg *BatonLedger                                                                                             // | || [B.3] PLY_LDG   ||
    var dig string                                                                                                   // | || [B.3] PLY_DIG   ||
    key := "t0:playtest:" + relTag                                                                                   // | || [B.3] PLY_KEY   ||
    if !c.Opts.DryRun {                                                                                              // | || [B.3] CHK_PB    ||
        ldg = LoadBatonLedger(c.Root)                                                                                // | || [B.3] LD_PL     ||
        if d, dErr := TrackInputDigest(c.Root, "t0", td, "semantic", ""); dErr == nil {                              // | || [B.3] DIG_P     ||
            dig = d                                                                                                  // | || [B.3] SET_PD    ||
            if hit, reu, lim := ldg.CheckAndTouch(key, dig, c.Opts.Force); hit {                                     // | || [B.3] HIT_PB    ||
                _ = ldg.Save()                                                                                       // | || [B.3] SAV_PB    ||
                _, _ = fmt.Fprintf(c.Out,                                                                            // | || [B.3] PRT_PB    ||
                    "OMNI [playtest t0] [BATON +1:PROCEED] (reuses=%d/%d)\n", reu, lim)                              // | || [B.3] PRT_PB2   ||
                return nil                                                                                           // | || [B.3] RET_PB    ||
            }                                                                                                        // | || [B.3] END_HPB   ||
        }                                                                                                            // | || [B.3] END_DP    ||
    }                                                                                                                // | || [B.3] END_CPB   ||
    manifest := filepath.Join(td.AbsPath, ts.CargoManifest)                                                          // | || [B.3] MAN_PTO   ||
    args := []string{"run", "--manifest-path", manifest, "--bin", "track0_playtest"}                                 // | || [B.3] PLY_ARGS  ||
    if c.Opts.Release {                                                                                              // | || [B.3] PLY_REL   ||
        args = append(args, "--release")                                                                             // | || [B.3] PLY_AREL  ||
    }                                                                                                                // | || [B.3] PLY_EREL  ||
    t0 := time.Now()                                                                                                 // | || [B.3] T_PLY     ||
    if err := c.runCmd(td.AbsPath, nil, "cargo", args...); err != nil {                                              // | || [B.3] RUN_PLY   ||
        return err                                                                                                   // | || [B.3] ERR_PLY   ||
    }                                                                                                                // | || [B.3] END_RPL   ||
    if ldg != nil && dig != "" {                                                                                     // | || [B.3] MNT_PLY   ||
        ldg.Mint(key, dig, "semantic", time.Since(t0).Milliseconds())                                                // | || [B.3] DO_MP     ||
        _ = ldg.Save()                                                                                               // | || [B.3] SV_MP     ||
    }                                                                                                                // | || [B.3] END_MP    ||
    return nil                                                                                                       // | || [B.3] OK_PLY    ||
}                                                                                                                    // | || [B.3] PLY_END   ||
                                                                                                                     // | || [B.3] SP_B3N    ||
func (c *Context) cmdBaton() error {                                                                                 // | || [B.3] FN_BTN    ||
    switch c.Opts.SubArg {                                                                                           // | || [B.3] SW_BTN    ||
    case "", "list", "status":                                                                                       // | || [B.3] B_STS     ||
        ldg := LoadBatonLedger(c.Root)                                                                               // | || [B.3] LD_BL     ||
        tot, maxUsed, kinds := ldg.Summary()                                                                         // | || [B.3] SM_BL     ||
        probes := CountCProbeBatons(c.Root)                                                                          // | || [B.3] CNT_CP    ||
        _, _ = fmt.Fprintf(c.Out, "BatonLedger: %s\n", ldg.Path)                                                     // | || [B.3] PRT_BP    ||
        _, _ = fmt.Fprintf(c.Out,                                                                                    // | || [B.3] PRT_BS1   ||
            "Entries    : %d (raw=%d semantic=%d max_reuses=%d/%d) | c_probes=%d\n",                                 // | || [B.3] PRT_BS2   ||
            tot, kinds["raw"], kinds["semantic"], maxUsed, ldg.MaxReuses, probes)                                    // | || [B.3] PRT_BS3   ||
        return nil                                                                                                   // | || [B.3] RET_BS    ||
    case "clean":                                                                                                    // | || [B.3] B_CLN     ||
        if c.Opts.DryRun {                                                                                           // | || [B.3] DRY_BC    ||
            _, _ = fmt.Fprintf(c.Out, "[DRY-RUN] clean %s\n", filepath.Dir(BatonLedgerPath(c.Root)))                 // | || [B.3] PRT_DBC   ||
            return nil                                                                                               // | || [B.3] RET_DBC   ||
        }                                                                                                            // | || [B.3] END_DBC   ||
        n, err := CleanBatonDir(c.Root)                                                                              // | || [B.3] DO_CLN    ||
        if err != nil {                                                                                              // | || [B.3] CHK_CE    ||
            return err                                                                                               // | || [B.3] RET_CE    ||
        }                                                                                                            // | || [B.3] END_CE    ||
        _, _ = fmt.Fprintf(c.Out, "cleaned %d baton file(s) from target/test_batons/\n", n)                          // | || [B.3] PRT_CLN   ||
        return nil                                                                                                   // | || [B.3] RET_CLN   ||
    default:                                                                                                         // | || [B.3] B_DEF     ||
        return fmt.Errorf("unknown baton subcommand %q (expected status, clean)", c.Opts.SubArg)                     // | || [B.3] ERR_BTN   ||
    }                                                                                                                // | || [B.3] END_SWB   ||
}                                                                                                                    // | || [B.3] BTN_END   ||
func (c *Context) cmdVerify() error {                                                                                // | || [B.3] FN_VFY    ||
    tgt := c.Opts.Target                                                                                             // | || [B.3] V_TGT     ||
    if tgt == "auto" {                                                                                               // | || [B.3] IF_AUTO   ||
        tgt = "all"                                                                                                  // | || [B.3] SET_ALL   ||
    }                                                                                                                // | || [B.3] END_AUTO  ||
    targets, err := resolveTargets(tgt)                                                                              // | || [B.3] RES_VT    ||
    if err != nil {                                                                                                  // | || [B.3] CHK_VTE   ||
        return err                                                                                                   // | || [B.3] RET_VTE   ||
    }                                                                                                                // | || [B.3] END_VTE   ||
    for _, tid := range targets {                                                                                    // | || [B.3] LP_VT     ||
        if err := c.fmtTrack(tid); err != nil {                                                                      // | || [B.3] V_FMT     ||
            return fmt.Errorf("verify %s fmt failed: %w", tid, err)                                                  // | || [B.3] ERR_VF    ||
        }                                                                                                            // | || [B.3] END_VF    ||
        if err := c.sealTrack(tid); err != nil {                                                                     // | || [B.3] V_SEAL    ||
            return fmt.Errorf("verify %s seal failed: %w", tid, err)                                                 // | || [B.3] ERR_VS    ||
        }                                                                                                            // | || [B.3] END_VS    ||
        if err := c.buildTrack(tid); err != nil {                                                                    // | || [B.3] V_BLD     ||
            return fmt.Errorf("verify %s build failed: %w", tid, err)                                                // | || [B.3] ERR_VB    ||
        }                                                                                                            // | || [B.3] END_VB    ||
        if err := c.testTrack(tid); err != nil {                                                                     // | || [B.3] V_TST     ||
            return fmt.Errorf("verify %s test failed: %w", tid, err)                                                 // | || [B.3] ERR_VT    ||
        }                                                                                                            // | || [B.3] END_VT    ||
        if err := c.lintTrack(tid); err != nil {                                                                     // | || [B.3] V_LNT     ||
            return fmt.Errorf("verify %s lint failed: %w", tid, err)                                                 // | || [B.3] ERR_VL    ||
        }                                                                                                            // | || [B.3] END_VL    ||
        prevNoTools := c.Opts.NoTools                                                                                // | || [B.3] SV_NT     ||
        if !c.Opts.Force {                                                                                           // | || [B.3] IF_NF     ||
            c.Opts.NoTools = true                                                                                    // | || [B.3] SET_VNT   ||
        }                                                                                                            // | || [B.3] END_NF    ||
        trErr := c.trackAudit(tid)                                                                                   // | || [B.3] V_TRK     ||
        c.Opts.NoTools = prevNoTools                                                                                 // | || [B.3] RST_NT    ||
        if trErr != nil {                                                                                            // | || [B.3] CHK_VTR   ||
            return fmt.Errorf("verify %s track audit failed: %w", tid, trErr)                                        // | || [B.3] ERR_VTR   ||
        }                                                                                                            // | || [B.3] END_VTR   ||
        if tid == "t0" {                                                                                             // | || [B.3] IF_VT0    ||
            prevTgt := c.Opts.Target                                                                                 // | || [B.3] SV_TG     ||
            c.Opts.Target = "t0"                                                                                     // | || [B.3] SET_TG0   ||
            anErr := c.cmdAnalyze()                                                                                  // | || [B.3] V_AN      ||
            c.Opts.Target = prevTgt                                                                                  // | || [B.3] RST_TG    ||
            if anErr != nil {                                                                                        // | || [B.3] CHK_VAN   ||
                return fmt.Errorf("verify t0 analyze failed: %w", anErr)                                             // | || [B.3] ERR_VAN   ||
            }                                                                                                        // | || [B.3] END_VAN   ||
        }                                                                                                            // | || [B.3] END_VT0   ||
        _, _ = fmt.Fprintf(c.Out, "OMNI [verify %s] VERDICT: +1:PROCEED\n", tid)                                     // | || [B.3] PRT_VOK   ||
    }                                                                                                                // | || [B.3] END_LPVT  ||
    return nil                                                                                                       // | || [B.3] OK_VFY    ||
}                                                                                                                    // | || [B.3] END_VFY   ||
func (c *Context) gateTrack(tid string) error {                                                                      // | || [B.3] FN_GATE   ||
    if err := c.buildTrack(tid); err != nil {                                                                        // | || [B.3] G_BLD     ||
        return fmt.Errorf("gate %s build failed: %w", tid, err)                                                      // | || [B.3] ERR_GBLD  ||
    }                                                                                                                // | || [B.3] END_GBLD  ||
    if err := c.testTrack(tid); err != nil {                                                                         // | || [B.3] G_TST     ||
        return fmt.Errorf("gate %s test failed: %w", tid, err)                                                       // | || [B.3] ERR_GTST  ||
    }                                                                                                                // | || [B.3] END_GTST  ||
    if err := c.lintTrack(tid); err != nil {                                                                         // | || [B.3] G_LNT     ||
        return fmt.Errorf("gate %s lint failed: %w", tid, err)                                                       // | || [B.3] ERR_GLNT  ||
    }                                                                                                                // | || [B.3] END_GLNT  ||
    prevNoTools := c.Opts.NoTools                                                                                    // | || [B.3] G_SVNT    ||
    if !c.Opts.DryRun && !c.Opts.Force {                                                                             // | || [B.3] G_IFNT    ||
        c.Opts.NoTools = true                                                                                        // | || [B.3] G_SETNT   ||
    }                                                                                                                // | || [B.3] G_ENDNT   ||
    trErr := c.trackAudit(tid)                                                                                       // | || [B.3] G_TRK     ||
    c.Opts.NoTools = prevNoTools                                                                                     // | || [B.3] G_RSTNT   ||
    if trErr != nil {                                                                                                // | || [B.3] CHK_GTR   ||
        return fmt.Errorf("gate %s track audit failed: %w", tid, trErr)                                              // | || [B.3] ERR_GTRK  ||
    }                                                                                                                // | || [B.3] END_GTRK  ||
    if err := c.fmtTrack(tid); err != nil {                                                                          // | || [B.3] G_FMT     ||
        return fmt.Errorf("gate %s fmt failed: %w", tid, err)                                                        // | || [B.3] ERR_GFMT  ||
    }                                                                                                                // | || [B.3] END_GFMT  ||
    if err := c.sealTrack(tid); err != nil {                                                                         // | || [B.3] G_SEAL    ||
        return fmt.Errorf("gate %s seal failed: %w", tid, err)                                                       // | || [B.3] ERR_GSL   ||
    }                                                                                                                // | || [B.3] END_GSL   ||
    _, _ = fmt.Fprintf(c.Out, "OMNI [gate %s] VERDICT: +1:PROCEED\n", tid)                                           // | || [B.3] PRT_GOK   ||
    return nil                                                                                                       // | || [B.3] GATE_OK   ||
}                                                                                                                    // | || [B.3] GATE_END  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] Z=-1 BOX  ||
// ||   : For Everyday Builders: Runs every Track's build, test, lint, format, seal, scaffold, Wi-Fi & Era checks.      : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Orchestrates 14 Track 7 test rungs, 5 lint rungs, `omniscaffold` release builds, : || [B.4] INTERMED  ||
// ||   :   colon-free `target/.aliases/` CMake warmth, env-guarded `OMNI_FORCE`, and RAM-elastic `--parallel`/`-j`.    : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep `go_body.pkg` conductor core (`CGO_ENABLED=0`, `GOPROXY=off`)  : || [B.4] ENGINE    ||
// ||   :   isolating subcommand implementations from Block 4 preflight calipers and Block 5 `ExecuteFrom` dispatch.    : || [B.4] ENGINE+   ||
// ||   : @body_contract class=go_body.pkg | archetype=operational | cgo=false | zero_deps=true | no_leak=true          : || [B.4] CONTRACT  ||
// ||   : @body_contract+ audience=tri | schema_tier=standard | subsections=3                                           : || [B.4] CONTRACT+ ||
// ||   : Core runner subcommands sealed inside 143+1 cols; yielding cleanly to Block 4 Cell-Level DAR Bench.           : || [B.4] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Core Runner Bench      | [Z:+1] AUDIT    || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | A.1 Always | A.2 Never | A.3 Assert | A.4 Emerge+DAR | A.5 Proof | A.6 WHY             || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Core Runner Cell Bench (class=go_audit.pkg | A.0->A.1..A.6) | Z=0 BENCH ]-------------------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Always Pass  : `VerifyRunnerCalipers()` checks Rev 5, trit/bit ladder & MIN..MAX bounds.     | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] Never Fail   : `RunnerBoundsProbe()` proves out-of-corridor values fail closed to ROLLBACK.  | || [A.0] ITEM_2    ||
// || | - [A.3] [ASSERT]   Assertions   : `PreflightRunner()` cascades workspace, presets, ext, ops, conc & baton.      | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   Triad & DAR  : `RunnerTriadGate()` + `DAR_MAP 1..4` recovery coordinates.                    | || [A.0] ITEM_4    ||
// || | - [A.5] [PROOF]    Proof Sheet  : Synthesized VALID / SOUND proof record handed across Audit --> Closing.       | || [A.0] ITEM_5    ||
// || | - [A.6] [WHY]      Contract     : Tri-Audience WHY & `@audit_contract` (`class=go_audit.pkg`, `no_leak=true`).  | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (O.3..O.4 Caliper Verification) | Z=0 ALWAYS_PASS ]-------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Checks Rev 5, bit/trit symmetry, and MIN..IDEAL..MAX buffer corridor constants.                     | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures static pins cannot drift out of sync with Track 7 `infra/omni` sibling packages.            | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluates pure arithmetic invariants inside `VerifyRunnerCalipers()` with zero I/O.                 | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Immutable Geometry & Corridor Caliper Check (`VerifyRunnerCalipers`) ]----------------------------- | || [A.1.1] CALIPER ||
// VerifyRunnerCalipers checks immutable O.3..O.4 revision, bit/trit symmetry, and bounds.                           // | || [A.1.1] DOC_CAL ||
func VerifyRunnerCalipers() bool {                                                                                   // | || [A.1.1] FN_CAL  ||
    return RunnerInterfaceRev == 5 &&                                                                                // | || [A.1.1] REV_PIN ||
        (RunnerWordMinBits/2) == RunnerTritMinLanes &&                                                               // | || [A.1.1] LAD_MIN ||
        (RunnerTritMaxLanes*2) == RunnerWordMaxBits &&                                                               // | || [A.1.1] LAD_MAX ||
        RunnerFallbackMinCap > 0 &&                                                                                  // | || [A.1.1] ENV_NZ  ||
        RunnerFallbackMinCap <= RunnerIdealCap &&                                                                    // | || [A.1.1] ENV_MID ||
        RunnerIdealCap <= RunnerMaxCap &&                                                                            // | || [A.1.1] ENV_HI  ||
        RunnerBufferCap >= RunnerFallbackMinCap &&                                                                   // | || [A.1.1] COR_MIN ||
        RunnerBufferCap <= RunnerMaxCap                                                                            // ==| || [A.1.1] COR_PIN ||
}                                                                                                                    // | || [A.1.1] CAL_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Corridor Bounds Trap) | Z=0 NEVER_FAIL ]----------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies caller capacity lies inside `[RunnerFallbackMinCap ..= RunnerMaxCap]` without mutation.    | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Rejects invalid corridor parameters cleanly with `StatusRollback` before any subprocess launches.   | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Evaluates pure range bounds inside `RunnerBoundsProbe()`.                                           | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Corridor Bounds Trap Verification (`RunnerBoundsProbe`) ]------------------------------------------ | || [A.2.1] BOUNDS  ||
// RunnerBoundsProbe verifies caller capacity lies inside [RunnerFallbackMinCap ..= RunnerMaxCap].                   // | || [A.2.1] DOC_BP  ||
func RunnerBoundsProbe(capVal uint32) StatusCode {                                                                   // | || [A.2.1] FN_BP   ||
    if capVal < RunnerFallbackMinCap || capVal > RunnerMaxCap {                                                      // | || [A.2.1] COR_CHK ||
        return StatusRollback                                                                                        // | || [A.2.1] COR_ERR ||
    }                                                                                                                // | || [A.2.1] COR_END ||
    return StatusProceed                                                                                           // ==| || [A.2.1] COR_OK  ||
}                                                                                                                    // | || [A.2.1] BP_END  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Live Assertions (Cascaded Preflight & CLI Parse Probe) | Z=0 ASSERTIONS ]---------+ || [A.3] ASSERT    ||
// || | DOC: WHAT - Cascades workspace, presets, commands_ext & concurrency preflights plus ParseArgs & cache probes.   | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees every sub-package & `-j` / cache parser holds before any CLI subcommand dispatches.      | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Composes all 4 preflight assertions and pure in-memory argument probes inside `PreflightRunner()`.  | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Composite Non-Destructive Preflight Assertion (`PreflightRunner`) ]-------------------------------- | ||[A.3.1] PREFLIGHT||
// PreflightRunner checks workspace, presets, commands_ext, concurrency, CLI flags & cache rules.                    // | || [A.3.1] DOC_PF  ||
func PreflightRunner() error {                                                                                       // | || [A.3.1] FN_PF   ||
    if !VerifyRunnerCalipers() {                                                                                     // | || [A.3.1] CAL_CHK ||
        return errors.New("runner preflight failed: static caliper bounds drifted")                                  // | || [A.3.1] CAL_ERR ||
    }                                                                                                                // | || [A.3.1] CAL_END ||
    if err := workspace.PreflightWorkspace(); err != nil {                                                           // | || [A.3.1] PF_WS   ||
        return err                                                                                                   // | || [A.3.1] ERR_PWS ||
    }                                                                                                                // | || [A.3.1] END_PWS ||
    if err := presets.PreflightPresets(); err != nil {                                                               // | || [A.3.1] PF_PRE  ||
        return err                                                                                                   // | || [A.3.1] ERR_PRE ||
    }                                                                                                                // | || [A.3.1] END_PRE ||
    if err := PreflightCommandsExt(); err != nil {                                                                   // | || [A.3.1] PF_EXT  ||
        return err                                                                                                   // | || [A.3.1] ERR_EXT ||
    }                                                                                                                // | || [A.3.1] END_EXT ||
    if err := PreflightCommandsOps(); err != nil {                                                                   // | || [A.3.1] PF_OPS  ||
        return err                                                                                                   // | || [A.3.1] ERR_OPS ||
    }                                                                                                                // | || [A.3.1] END_OPS ||
    if err := PreflightConcurrency(); err != nil {                                                                   // | || [A.3.1] PF_CNC  ||
        return err                                                                                                   // | || [A.3.1] ERR_CNC ||
    }                                                                                                                // | || [A.3.1] END_CNC ||
    if err := PreflightBaton(); err != nil {                                                                         // | || [A.3.1] PF_BTN  ||
        return err                                                                                                   // | || [A.3.1] ERR_BTN ||
    }                                                                                                                // | || [A.3.1] END_BTN ||
    o, err := ParseArgs([]string{"-j", "2", "--dry-run", "analyze", "t0"})                                           // | || [A.3.1] PA_OK   ||
    if err != nil || !o.DryRun || o.Jobs != 2 || o.Command != "analyze" || o.Target != "t0" {                        // | || [A.3.1] CHK_PA  ||
        return errors.New("runner preflight failed: ParseArgs nominal drifted")                                      // | || [A.3.1] ERR_PA  ||
    }                                                                                                                // | || [A.3.1] END_PA  ||
    ps, pErr := ParseArgs([]string{"--dry-run", "scaffold", "list", "--json"})                                       // | || [A.3.1] PA_SCF  ||
    if pErr != nil || !ps.DryRun || ps.Command != "scaffold" || len(ps.ExtraArgs) != 2 {                             // | || [A.3.1] CHK_PS  ||
        return errors.New("runner preflight failed: scaffold ExtraArgs passthrough drifted")                         // | || [A.3.1] ERR_PS  ||
    }                                                                                                                // | || [A.3.1] END_PS  ||
    if _, err := ParseArgs([]string{"--unknown-flag"}); err == nil {                                                 // | || [A.3.1] CHK_BAD ||
        return errors.New("runner preflight failed: unknown flag escaped")                                           // | || [A.3.1] ERR_BAD ||
    }                                                                                                                // | || [A.3.1] END_BAD ||
    if parseCacheHomeDir("CMAKE_HOME_DIRECTORY:INTERNAL=/tmp/<TRACK 0> : X\n") == "" {                               // | || [A.3.1] CHK_CCH ||
        return errors.New("runner preflight failed: cache parser drifted")                                           // | || [A.3.1] ERR_CCH ||
    }                                                                                                                // | || [A.3.1] END_CCH ||
    return nil                                                                                                     // ==| || [A.3.1] PF_OK   ||
}                                                                                                                    // | || [A.3.1] PF_END  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Signal Triad, T4 Interlock & DAR_MAP | Z=0 EMERGENCE ]----------------------------+ || [A.4] EMERGENCE ||
// || | DOC: WHAT - Exposes `RunnerTriadGate()` routing +1 / 0 / -1 / NULL and maps `DAR_MAP 1..4` fault coordinates.   | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Gives CLI startup and unit suites one unified quad-state gate with zero filesystem side effects.    | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Checks `PreflightRunner()` (HALT), corridor bounds (ROLLBACK), MIN cap (AWAIT), else PROCEED.       | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Quad-State Signal Triad Gate (`RunnerTriadGate`) ]------------------------------------------------- | || [A.4.1] TRIAD_FN||
// RunnerTriadGate enforces Catch (+1/0), Throw (-1), and Tripwire (NULL) T4 routing.                                // | || [A.4.1] DOC_TG  ||
func RunnerTriadGate(capVal uint32) StatusCode {                                                                     // | || [A.4.1] FN_TG   ||
    if PreflightRunner() != nil {                                                                                    // | || [A.4.1] GATE_W  ||
        return StatusHalt                                                                                            // | || [A.4.1] RET_HLT ||
    }                                                                                                                // | || [A.4.1] END_W   ||
    if RunnerBoundsProbe(capVal) != StatusProceed {                                                                  // | || [A.4.1] CHK_BND ||
        return StatusRollback                                                                                        // | || [A.4.1] RET_RBK ||
    }                                                                                                                // | || [A.4.1] END_BND ||
    if capVal == RunnerFallbackMinCap {                                                                              // | || [A.4.1] CHK_AW  ||
        return StatusAwait                                                                                           // | || [A.4.1] RET_AW  ||
    }                                                                                                                // | || [A.4.1] END_AW  ||
    return StatusProceed                                                                                           // ==| || [A.4.1] RET_PR  ||
}                                                                                                                    // | || [A.4.1] TG_END  ||
// || | ---[ A.4.2: DAR Fault-Localization Table (DAR_MAP 1..4) ]------------------------------------------------------ | || [A.4.2] DAR_MAP ||
// || | DAR_MAP 1: sec=A.1 -> target=runner_calipers | fix=restore O.3..O.4 Rev 5, bit/trit ladder & corridor pins      | || [A.4.2] DAR_1   ||
// || | DAR_MAP 2: sec=A.2 -> target=runner_bounds | fix=pass capacity inside [RunnerFallbackMinCap ..= RunnerMaxCap]   | || [A.4.2] DAR_2   ||
// || | DAR_MAP 3: sec=A.3 -> target=preflight_chain | fix=repair workspace, presets, commands_ext or concurrency gate  | || [A.4.2] DAR_3   ||
// || | DAR_MAP 4: sec=A.4 -> target=cli_dispatch | fix=verify ParseArgs (-j/--label) & colon-free CMakeCache rules     | || [A.4.2] DAR_4   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Proof Sheet Synthesis (Live VALID / SOUND -> AUDIT --> CLOSING) | Z=0 PROOF_SHEET ]------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes `A.1..A.4` verification/validation verdicts into a unified Block 4 Proof Sheet.         | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Anchors Block 5 `PROOF_CARD` directly to audited calipers, cascaded preflights & `-race` tests.     | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Records static section states and hands control cleanly across the Audit --> Closing airlock.       | || [A.5] DOC_HOW   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms option flags, RAM headroom & cache guards work before any build tool starts.  : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Cascades Workspace, Presets, CommandsExt, CommandsOps, Concurrency & Baton       : || [A.6] INTERMED  ||
// ||   :   preflights plus `ExtraArgs` passthrough and cache-header probes under `go_audit.pkg` ahead of Block 5.      : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Non-destructive Go QA bench verified under 4-tier `go test -race` and   : || [A.6] ENGINE    ||
// ||   :   locked by `RunnerTriadGate()` with 4x4 coverage and explicit `DAR_MAP 1..4` localization pointers.          : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]     : `Execute()`, `ExecuteFrom()`, `dispatchContext()`, `IsRunnerReady()` & `RunnerStatus()`.   | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT]  : 4 safe-stop T4 positions (`POS_1..POS_4`) & downstream Track 7 / Makefile consumers.       | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]   : `PROOF_CARD` binding + canonical `RunnerModuleID` identity constant.                       | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]   : Dual-Audience WHY, `@closing_contract` & 4 witness clauses (`proceed..halt`).              | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS]  : Outward derived 3rd Scripture key (`Ezekiel 17:9`) sealed cleanly inside Sanctuary.        | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] Audited Runner Command Execution Port & Readiness Probe | Z=0 PLAY ]----------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Dispatches CLI subcommands (incl. `analyze`) after `RunnerTriadGate()` & exports readiness probes.  | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures no workspace tool launches before Block 4 preflight & CLI usage checks pass cleanly.        | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Exposes `Execute()`, `ExecuteFrom()`, `dispatchContext()`, `IsRunnerReady()` & `RunnerStatus()`.    | || [C.1] DOC_HOW   ||
// Execute parses args, verifies Block 4 RunnerTriadGate, and returns the T4 exit code.                              // | || [C.1] DOC_EX    ||
func Execute(args []string, out, errOut io.Writer) int {                                                             // | || [C.1] FN_EX     ||
    return ExecuteFrom("", args, out, errOut)                                                                        // | || [C.1] CALL_EXF  ||
}                                                                                                                    // | || [C.1] EX_END    ||
// ExecuteFrom anchors workspace discovery at startDir before parsing args and running subcommands.                  // | || [C.1] DOC_EXF   ||
func ExecuteFrom(startDir string, args []string, out, errOut io.Writer) int {                                        // | || [C.1] FN_EXF    ||
    if st := RunnerTriadGate(RunnerIdealCap); st != StatusProceed && st != StatusAwait {                             // | || [C.1] EX_GATE   ||
        _, _ = fmt.Fprintln(errOut, "OMNI [NULL:HALT] runner preflight gate failed")                                 // | || [C.1] PRT_HALT  ||
        return ExitUsage                                                                                             // | || [C.1] RET_HALT  ||
    }                                                                                                                // | || [C.1] END_GATE  ||
    opts, err := ParseArgs(args)                                                                                     // | || [C.1] CALL_PA   ||
    if err != nil {                                                                                                  // | || [C.1] CHK_PAE   ||
        _, _ = fmt.Fprintf(errOut, "OMNI [usage error] %v\n", err)                                                   // | || [C.1] PRT_PAE   ||
        return ExitUsage                                                                                             // | || [C.1] RET_PAE   ||
    }                                                                                                                // | || [C.1] END_PAE   ||
    opts.StartDir = startDir                                                                                         // | || [C.1] SET_SD    ||
    if opts.Command == "help" {                                                                                      // | || [C.1] IF_HELP   ||
        writeHelp(out)                                                                                               // | || [C.1] DO_HELP   ||
        return ExitProceed                                                                                           // | || [C.1] RET_HELP  ||
    }                                                                                                                // | || [C.1] END_HLP   ||
    if opts.Command == "version" {                                                                                   // | || [C.1] IF_VER    ||
        _, _ = fmt.Fprintln(out, "omni v0.2.0-dev (Track 7 Zero-Dep Go 1.26 Autonomic Conductor)")                   // | || [C.1] PRT_VER   ||
        return ExitProceed                                                                                           // | || [C.1] RET_VER   ||
    }                                                                                                                // | || [C.1] END_VER   ||
    ctx, err := openContext(opts, out, errOut)                                                                       // | || [C.1] CALL_CTX  ||
    if err != nil {                                                                                                  // | || [C.1] CHK_CTXE  ||
        _, _ = fmt.Fprintf(errOut, "OMNI [-1:ROLLBACK] %v\n", err)                                                   // | || [C.1] PRT_CTXE  ||
        return ExitRollback                                                                                          // | || [C.1] RET_CTXE  ||
    }                                                                                                                // | || [C.1] END_CTXE  ||
    if err := dispatchContext(ctx); err != nil {                                                                     // | || [C.1] CALL_DSP  ||
        _, _ = fmt.Fprintf(errOut, "OMNI [-1:ROLLBACK] %v\n", err)                                                   // | || [C.1] PRT_DSPE  ||
        if errors.Is(err, ErrUnknownCommand) {                                                                       // | || [C.1] CHK_UNK   ||
            return ExitUsage                                                                                         // | || [C.1] RET_UNK   ||
        }                                                                                                            // | || [C.1] END_UNK   ||
        return ExitRollback                                                                                          // | || [C.1] RET_RBK   ||
    }                                                                                                                // | || [C.1] END_DSP   ||
    return ExitProceed                                                                                               // | || [C.1] EXF_OK    ||
}                                                                                                                    // | || [C.1] EXF_END   ||
func dispatchContext(ctx *Context) error {                                                                           // | || [C.1] FN_DSP    ||
    switch ctx.Opts.Command {                                                                                        // | || [C.1] SW_CMD    ||
    case "status":                                                                                                   // | || [C.1] C_STS     ||
        return ctx.cmdStatus()                                                                                       // | || [C.1] D_STS     ||
    case "alias":                                                                                                    // | || [C.1] C_AL      ||
        return ctx.cmdAlias()                                                                                        // | || [C.1] D_AL      ||
    case "env":                                                                                                      // | || [C.1] C_ENV     ||
        return ctx.cmdEnv()                                                                                          // | || [C.1] D_ENV     ||
    case "playtest":                                                                                                 // | || [C.1] C_PLY     ||
        return ctx.cmdPlaytest()                                                                                     // | || [C.1] D_PLY     ||
    case "ctest":                                                                                                    // | || [C.1] C_CTST    ||
        return ctx.cmdCTest()                                                                                        // | || [C.1] D_CTST    ||
    case "ctest-t7":                                                                                                 // | || [C.1] C_CTT7    ||
        return ctx.cmdCTestT7()                                                                                      // | || [C.1] D_CTT7    ||
    case "watchman":                                                                                                 // | || [C.1] C_WTCH    ||
        return ctx.cmdWatchman()                                                                                     // | || [C.1] D_WTCH    ||
    case "bare-metal", "bare_metal":                                                                                 // | || [C.1] C_BARE    ||
        return ctx.cmdBareMetal()                                                                                    // | || [C.1] D_BARE    ||
    case "cmake":                                                                                                    // | || [C.1] C_CMK     ||
        return ctx.cmdCMake()                                                                                        // | || [C.1] D_CMK     ||
    case "bios":                                                                                                     // | || [C.1] C_BIOS    ||
        return ctx.cmdBios()                                                                                         // | || [C.1] D_BIOS    ||
    case "links":                                                                                                    // | || [C.1] C_LNK     ||
        return ctx.cmdLinks()                                                                                        // | || [C.1] D_LNK     ||
    case "bridge":                                                                                                   // | || [C.1] C_BRG     ||
        return ctx.cmdBridge()                                                                                       // | || [C.1] D_BRG     ||
    case "pdf":                                                                                                      // | || [C.1] C_PDF     ||
        return ctx.cmdPDF()                                                                                          // | || [C.1] D_PDF     ||
    case "mode-b":                                                                                                   // | || [C.1] C_MB      ||
        return ctx.cmdModeB()                                                                                        // | || [C.1] D_MB      ||
    case "cloud":                                                                                                    // | || [C.1] C_CLD     ||
        return ctx.cmdCloud()                                                                                        // | || [C.1] D_CLD     ||
    case "airlock-pickup":                                                                                           // | || [C.1] C_PKP     ||
        return ctx.cmdAirlockPickup()                                                                                // | || [C.1] D_PKP     ||
    case "tui":                                                                                                      // | || [C.1] C_TUI     ||
        return ctx.cmdTUI()                                                                                          // | || [C.1] D_TUI     ||
    case "scaffold":                                                                                                 // | || [C.1] C_SCF     ||
        return ctx.cmdScaffold()                                                                                     // | || [C.1] D_SCF     ||
    case "scaffold-list":                                                                                            // | || [C.1] C_SCFL    ||
        return ctx.cmdScaffoldList()                                                                                 // | || [C.1] D_SCFL    ||
    case "scaffold-audit":                                                                                           // | || [C.1] C_SCFA    ||
        return ctx.cmdScaffoldAudit()                                                                                // | || [C.1] D_SCFA    ||
    case "scaffold-test":                                                                                            // | || [C.1] C_SCFT    ||
        return ctx.cmdScaffoldTest()                                                                                 // | || [C.1] D_SCFT    ||
    case "systemd-audit":                                                                                            // | || [C.1] C_SYSA    ||
        return ctx.cmdSystemdAudit()                                                                                 // | || [C.1] D_SYSA    ||
    case "yaml-audit":                                                                                               // | || [C.1] C_YMLA    ||
        return ctx.cmdYAMLAudit()                                                                                    // | || [C.1] D_YMLA    ||
    case "modelfile-audit":                                                                                          // | || [C.1] C_MFLA    ||
        return ctx.cmdModelfileAudit()                                                                               // | || [C.1] D_MFLA    ||
    case "wifi-status":                                                                                              // | || [C.1] C_WFS     ||
        return ctx.cmdWifiStatus()                                                                                   // | || [C.1] D_WFS     ||
    case "wifi-guard":                                                                                               // | || [C.1] C_WFG     ||
        return ctx.cmdWifiGuard()                                                                                    // | || [C.1] D_WFG     ||
    case "era-status":                                                                                               // | || [C.1] C_ERS     ||
        return ctx.cmdEraStatus()                                                                                    // | || [C.1] D_ERS     ||
    case "era-doctor":                                                                                               // | || [C.1] C_ERD     ||
        return ctx.cmdEraDoctor()                                                                                    // | || [C.1] D_ERD     ||
    case "era-tui":                                                                                                  // | || [C.1] C_ERT     ||
        return ctx.cmdEraTUI()                                                                                       // | || [C.1] D_ERT     ||
    case "analyze":                                                                                                  // | || [C.1] C_ANLZ    ||
        return ctx.cmdAnalyze()                                                                                      // | || [C.1] D_ANLZ    ||
    case "verify":                                                                                                   // | || [C.1] C_VFY     ||
        return ctx.cmdVerify()                                                                                       // | || [C.1] D_VFY     ||
    case "baton":                                                                                                    // | || [C.1] C_BTN     ||
        return ctx.cmdBaton()                                                                                        // | || [C.1] D_BTN     ||
    case "build", "test", "lint", "fmt", "seal", "track", "gate":                                                    // | || [C.1] C_BATCH   ||
        targets, err := resolveTargets(ctx.Opts.Target)                                                              // | || [C.1] RES_TGTS  ||
        if err != nil {                                                                                              // | || [C.1] CHK_RERR  ||
            return err                                                                                               // | || [C.1] RET_RERR  ||
        }                                                                                                            // | || [C.1] END_RERR  ||
        for _, tid := range targets {                                                                                // | || [C.1] LP_TGTS   ||
            if err := runTrackStep(ctx, tid); err != nil {                                                           // | || [C.1] DO_STEP   ||
                return err                                                                                           // | || [C.1] RET_STEPE ||
            }                                                                                                        // | || [C.1] END_STEP  ||
        }                                                                                                            // | || [C.1] END_LPTG  ||
        return nil                                                                                                   // | || [C.1] BATCH_OK  ||
    default:                                                                                                         // | || [C.1] C_DEF     ||
        return fmt.Errorf("%w: %s", ErrUnknownCommand, ctx.Opts.Command)                                             // | || [C.1] ERR_DEF   ||
    }                                                                                                                // | || [C.1] END_SWC   ||
}                                                                                                                    // | || [C.1] DSP_END   ||
func runTrackStep(ctx *Context, tid string) error {                                                                  // | || [C.1] FN_STEP   ||
    switch ctx.Opts.Command {                                                                                        // | || [C.1] SW_STEP   ||
    case "build":                                                                                                    // | || [C.1] S_BLD     ||
        return ctx.buildTrack(tid)                                                                                   // | || [C.1] DO_BLD    ||
    case "test":                                                                                                     // | || [C.1] S_TST     ||
        return ctx.testTrack(tid)                                                                                    // | || [C.1] DO_TST    ||
    case "lint":                                                                                                     // | || [C.1] S_LNT     ||
        return ctx.lintTrack(tid)                                                                                    // | || [C.1] DO_LNT    ||
    case "fmt":                                                                                                      // | || [C.1] S_FMT     ||
        return ctx.fmtTrack(tid)                                                                                     // | || [C.1] DO_FMT    ||
    case "seal":                                                                                                     // | || [C.1] S_SEAL    ||
        return ctx.sealTrack(tid)                                                                                    // | || [C.1] DO_SEAL   ||
    case "track":                                                                                                    // | || [C.1] S_TRK     ||
        return ctx.trackAudit(tid)                                                                                   // | || [C.1] DO_TRK    ||
    case "gate":                                                                                                     // | || [C.1] S_GATE    ||
        return ctx.gateTrack(tid)                                                                                    // | || [C.1] DO_GATE   ||
    default:                                                                                                         // | || [C.1] S_DEF     ||
        return ErrUnknownCommand                                                                                     // | || [C.1] RET_SDEF  ||
    }                                                                                                                // | || [C.1] END_SWS   ||
}                                                                                                                    // | || [C.1] STEP_END  ||
// IsRunnerReady returns true when PreflightRunner() clears all subsystem invariants.                                // | || [C.1] DOC_RDY   ||
func IsRunnerReady() bool {                                                                                          // | || [C.1] FN_RDY    ||
    return PreflightRunner() == nil                                                                                  // | || [C.1] RDY_RET   ||
}                                                                                                                    // | || [C.1] RDY_END   ||
// RunnerStatus returns "READY" or "UNAVAILABLE" for startup health handshakes.                                      // | || [C.1] DOC_STS   ||
func RunnerStatus() string {                                                                                         // | || [C.1] FN_STS    ||
    if IsRunnerReady() {                                                                                             // | || [C.1] STS_CHK   ||
        return "READY"                                                                                               // | || [C.1] STS_OK    ||
    }                                                                                                                // | || [C.1] STS_END   ||
    return "UNAVAILABLE"                                                                                             // | || [C.1] STS_BAD   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Quad-State T4 Safe-Stop Positions (+1 / 0 / -1 / NULL) | Z=0 T4_SWITCH ]---------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Defines the 4 T4 exit states and downstream consumers for `runner.go`.                              | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps CLI exit codes (0/1/2) predictable across cached builds, scaffold, audits & track gates.      | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Maps `+1`, `0`, `-1`, and `NULL` cleanly to `ExitProceed`, `ExitRollback`, and `ExitUsage`.         | || [C.2] DOC_HOW   ||
// || | - proceed  : +1:PROCEED  ( All subcommand pipelines passed + cached Ninja/Cargo/Go/scaffold & audits green )    | || [C.2.1] POS_1   ||
// || | - await    : 0:AWAIT     ( Healthy dry-run plan or MIN-cap / tight-RAM j=1 fallback without mutating disk )     | || [C.2.1] POS_2   ||
// || | - rollback : -1:ROLLBACK ( Failing build, test, analyze, lint, scaffold, format, seal, or gate exits code 1 )   | || [C.2.1] POS_3   ||
// || | - halt     : NULL:HALT   ( Runner preflight tripwire or invalid CLI flag usage fails fast with exit code 2 )    | || [C.2.1] POS_4   ||
// || | - batons   : cmd/omni/main.go | tests/{common,functional,unit,integrated,system} | Makefiles                    | ||[C.2.1] CONSUMERS||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card Binding & Module Identity Seal | Z=0 SEAL ]----------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 `PROOF_SHEET` to `PROOF_CARD` and publishes `RunnerModuleID`.                         | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Provides deterministic provenance and module identity for Track 7 unit tests and audits.            | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - References `A.5` proof verdict and exports constant dot-separated module ID string.                 | || [C.3] DOC_HOW   ||
// || | PROOF_CARD: proof_sheet_ref=A.5 | verdict=+1:PROCEED | validity=VALID | soundness=SOUND | deps=0                | || [C.3] CARD      ||
// RunnerModuleID publishes the canonical dot-separated runner package identity.                                     // | || [C.3] DOC_ID    ||
const RunnerModuleID string = "omnicode.track7.infra.omni.runner"                                                    // | || [C.3] SEAL_ID   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Tri-Audience WHY, Closing Contract & 4 Witness Clauses | Z=0 COMMIT ]-------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Locks closing commitment contract and all 4 T4 witness statements inside Block 5 Sanctuary.         | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Satisfies `closing.rs` 5/5 `+1:STANDARD` verification and binds outward behavior honestly.          | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Declares closing contract fields (`go_closing.pkg`) and `witness_proceed..witness_halt` clauses.    | || [C.4] DOC_HOW   ||
// ||   + - [ Tri-Audience WHY, @closing_contract & Witness Clauses | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - -+ || [C.4] Z=-1 BOX  ||
// ||   : For Everyday Builders: Exposes checked CLI command dispatch, RAM headroom & readiness cleanly to `cmd/omni`.  : || [C.4] HUMAN     ||
// ||   : For Intermediate Developers: Routes all 32+ Track 0/7, `omniscaffold`, Wi-Fi, Era & audit verbs cleanly.      : || [C.4] INTERMED  ||
// ||   : For Systems Programmers & Consumers: Publishes `Execute`, `IsRunnerReady`, `RunnerStatus` & `RunnerModuleID`. : || [C.4] ENGINE    ||
// ||   : @closing_contract class=go_closing.pkg | audience=tri | schema_tier=standard | archetype=go_closing           : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | t4_positions=4 | third_key=true | zero_deps=true   : || [C.4] CONTR_2   ||
// ||   : @closing_contract+ cgo=false | no_leak=true                                                                   : || [C.4] CONTR_3   ||
// ||   : witness_proceed: All runner commands execute with cached Ninja aliases, elastic jobs & 14 Track 7 test rungs. : || [C.4] WIT_PRO   ||
// ||   : witness_await: Dry-run plans and tight-RAM fallbacks report clearly without mutating workspace files.         : || [C.4] WIT_AWT   ||
// ||   : witness_rollback: Failing subcommands or invalid targets exit cleanly with code 1 and structured diagnostics. : || [C.4] WIT_RBK   ||
// ||   : witness_halt: Broken preflight invariants or malformed CLI flags lock execution closed with exit code 2.      : || [C.4] WIT_HLT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// || +---[ C.5: [WITNESS] Outward 3rd Key Witness (Derived from M.7) | Z=-1 SANCTUARY ]--------------------------------+ || [C.5] THIRD_KEY ||
// || | DOC: WHAT - Carries the ALGO-02 derived 3rd Scripture key anchoring outward stewardship to Block 1 M.7.         | || [C.5] DOC_WHAT  ||
// || | DOC: WHY  - Completes the triadic witness chain (`KJV=0 + WEB=+1 -> 3rd Key`) verified by `omnicheck seal`.     | || [C.5] DOC_WHY   ||
// || | DOC: HOW  - Populated deterministically by `omnicheck seal` from Proverbs 25:13 + Proverbs 13:17.               | || [C.5] DOC_HOW   ||
// ||   + - [ SCRIPTURE:THIRD:KEY | DERIVED FROM BLOCK 1 M.7 WITNESSES ] - - - - - - - - - - - - - - - - - - - - - - - -+ || [C.5] Z=-1 BOX  ||
// ||   : @scripture_third_key Ezekiel 17:9 (open:WEB) [C85.184[+-+00]]                                                 : || [C.5] THIRD_REF ||
// ||   :   "Say you, Thus says the Lord Yahweh: Shall it prosper? shall he not pull up                                 : || [C.5] THIRD_TXT ||
// ||   :   the roots of it, and cut off the fruit of it, that it may wither; that all its                              : || [C.5] THIRD_TX2 ||
// ||   :   fresh springing leaves may wither? and not by a strong arm or much people can                               : || [C.5] THIRD_TX3 ||
// ||   :   it be raised from the roots of it."                                                                         : || [C.5] THIRD_TX4 ||
// ||   :   Triadic origin: [C70.116[00-++]] + [C69.1[----0]] -> [C85.184[+-+00]]                                       : || [C.5] ANCHOR    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.5] END       ||
// +======================================================================================================================+===================+
