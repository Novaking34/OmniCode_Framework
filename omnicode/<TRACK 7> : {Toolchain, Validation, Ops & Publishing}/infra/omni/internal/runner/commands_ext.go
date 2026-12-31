// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 7 Extended Command Handlers      | [Z:+1] METADATA || [Z:+1] METADATA ||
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
// || | @file          <TRACK 7> : {Toolchain, Validation, Ops & Publishing}/infra/omni/internal/runner/commands_ext.go | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track7.infra.omni.runner.commands_ext                                                   | || [M.2] ID        ||
// || | @group         track7.infra.omni                                                                                | || [M.2] GROUP     ||
// || | @layer         Track 7 Layer 3 - Toolchain Autonomic Nervous System Conductor                                   | || [M.2] LAYER     ||
// || | @archetype     go_pkg | operational | std_only | zero_deps | cgo_disabled | tier_1_working                      | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> <conductor> [ go_runner_commands_ext ] | Option A 143+1 LF = 144 B                      | || [M.2] ONTOLOGY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.3] LIFECYCLE ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-12                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-31                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 7 Autonomic Toolchain Conductor (`omni`)                                          | || [M.4] SYSTEM    ||
// || | @role          Implement `ctest`, `watchman`, `bare-metal`, `cmake` & `bios` Subcommands in 0-Dep Go 1.26       | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; 5/5 +1:STANDARD Target)                                       | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | Go 1.26.8 stdlib-only | CGO_ENABLED=0 | static_binary                                | || [M.5] PROFILE   ||
// || | @scale         O(P + F) over 6 CMake presets, 14 10-Floor CMake House files & BIOS mirror files                 | || [M.5] SCALE     ||
// || | @format        go_vault_package                                                                                 | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-trit <=> Option A 143+1 LF = 144 B                                 | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=16 | IDEAL=64 | MAX=256                                                     | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain lang:go pkg:runner commands:ext cgo:false zero_deps:true                        | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: runner.go + presets + workspace | out: cmd/omni + tests/{unit,functional,integrated,system}  | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; 80 banner).    | || [M.6] INVAR 1   ||
// || |                2. Zero external modules; pure Go stdlib BIOS mirror sync preserving machine-local host cards.   | || [M.6] INVAR 2   ||
// || |                3. Isolated CMake preset build dirs (`cmake_track0{,_clang,_release}`) never dirty each other.   | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Psalms 119:138                                                                                 : || [KJV 0] ANCHOR  ||
// ||   :   "Thy testimonies that thou hast commanded are righteous and very faithful." [C65.241[++++0]]                : || [KJV 0] TXT     ||
// ||   : @scripture_web 2 Chronicles 2:9                                                                               : || [WEB +1] LIGHT  ||
// ||   :   "even to prepare me timber in abundance; for the house which I am about to build shall be great and         : || [WEB +1] TXT    ||
// ||   :   wonderful." [C46.44[-00++]]                                                                                 : || [WEB +1] TXT+   ||
// ||   :   Coordinates: [C65.241[++++0]] (Psalms 119:138) | [C46.44[-00++]] (2 Chronicles 2:9) dual-witness anchor     : || [M.7] ANCHOR    ||
// ||   : @principle     Faithful command extensions prepare CTest, Watchman, CMake, and BIOS cleanly from one bench.   : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:696e8318a39360832b4a3cf9:e68cf3eab099e42c332cdd9c7a8fdd2cb20df4502e28f085      : || [SEAL] ALGO-02  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Adds short commands (`omni ctest`, `omni watchman`, `omni bare-metal`, `omni cmake`, : || [M.8] HUMAN     ||
// ||   :     `omni bios`) so Makefile and terminal workflows never need long shell pipelines.                          : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Dispatches isolated GCC/Clang/Release CMake presets, 10-Floor CMake House      : || [M.8] INTERMED  ||
// ||   :     audits, `track0_watchman`, `bare_metal` Rust checks & `![.agents]/` BIOS parity with `--dry-run` safety.  : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Keeps `runner.go` lean by isolating extended Track 0 CMake/CTest      : || [M.8] ENGINE    ||
// ||   :     matrix lanes, bare-metal Rust checks, Watchman probes, and stdlib BIOS mirror parity in a sibling file.   : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=go_metadata.pkg | modules=10 | tags=24 | seal=V2 | zero_deps=true | no_leak=true : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard                                                       : || [M.9] CONTR_2   ||
// ||   : Identity, 0-dep Go boundary & ALGO-02 witness locked; yielding Static Hemisphere X to Block 2 Opening.        : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | EXTENDED RUNNER IMPORTS & PINS   | [Z:+1] OPENING  || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Imports | O.2 Preset Pins | O.3 Geometry Pins | O.4 Corridor | O.5..6 Gate      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Extended Runner Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-----------+ || [REQ] O.0 INDEX ||
// || | - [class]  go_opening.pkg : Sibling `package runner` file extending `omni` with 5 operational subcommands.      | || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] Package & Imports  : Pure Go 1.26 stdlib + internal `presets` & `workspace` packages only.     | || [O.0] ITEM_1    ||
// || | - [O.2]    [REQ] CMake & BIOS Pins  : Canonical preset lane names, 10-Floor CMake paths & local skip sentinels. | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Geometry & Rev     : Immutable Rev 5 & bit/trit ladder constants matching `runner.go`.         | || [O.0] ITEM_3    ||
// || | - [O.4]    Elastic Corridor         : MIN=16 / IDEAL=64 / MAX=256 bounds for Block 4 triad verification.        | || [O.0] ITEM_4    ||
// || | - [O.5..6] Tri-Aud & Intake Gate    : Everyday + Intermediate + Senior/CPI-SI model & `@intake_posture` gate.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Package Identity & Pure Go Stdlib Imports | Z=0 THRESHOLD ]--------------------------------------------+ || [REQ] O.1 IMPORT||
// || | DOC: WHAT - Joins `package runner` with pure Go stdlib I/O, path, sort, string & internal preset/workspace pkgs.| || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Preserves zero-external-dependency & `CGO_ENABLED=0` static binary guarantees across all commands.  | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Imports only Go standard library packages and sibling internal packages from `infra/omni`.          | || [O.1] DOC_HOW   ||
package runner                                                                                                       // | || [O.1] PKG_DECL  ||
import (                                                                                                             // | || [O.1] IMP_OPEN  ||
    "bytes"                                                                                                          // | || [O.1] STD_BYT   ||
    "errors"                                                                                                         // | || [O.1] STD_ERR   ||
    "fmt"                                                                                                            // | || [O.1] STD_FMT   ||
    "io/fs"                                                                                                          // | || [O.1] STD_FS    ||
    "os"                                                                                                             // | || [O.1] STD_OS    ||
    "path/filepath"                                                                                                  // | || [O.1] STD_PATH  ||
    "sort"                                                                                                           // | || [O.1] STD_SORT  ||
    "strconv"                                                                                                        // | || [O.1] STD_SCV   ||
    "strings"                                                                                                        // | || [O.1] STD_STR   ||
    "time"                                                                                                           // | || [O.1] STD_TIME  ||
    "omnicode/track7/infra/omni/internal/presets"                                                                    // | || [O.1] INT_PRE   ||
    "omnicode/track7/infra/omni/internal/workspace"                                                                  // | || [O.1] INT_WS    ||
)                                                                                                                    // | || [O.1] IMP_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Canonical CMake Preset Lane Names & BIOS Mirror Constants | Z=0 SENTINELS ]----------------------------+ || [O.2] CONSTS    ||
// || | DOC: WHAT - Locks the 6 Track 0/7 CMake preset identifiers and `![.agents]` BIOS mirror folder constant.        | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates scattered string literals across `cmdCMake` and `cmdBios` so audits stay deterministic.  | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Defines immutable `const` lane IDs and read-only path lists consumed directly by Block 3 handlers.  | || [O.2] DOC_HOW   ||
const (                                                                                                              // | || [O.2] C_BEG     ||
    presetTrack0GCC     string = "track0-gcc-ninja"                                                                  // | || [O.2] PR_GCC    ||
    presetTrack0Clang   string = "track0-clang-ninja"                                                                // | || [O.2] PR_CLG    ||
    presetTrack0Release string = "track0-gcc-ninja-release"                                                          // | || [O.2] PR_REL    ||
    presetTrack7GCC     string = "track7-gcc-ninja"                                                                  // | || [O.2] PR7_GCC   ||
    presetTrack7Clang   string = "track7-clang-ninja"                                                                // | || [O.2] PR7_CLG   ||
    presetTrack7Release string = "track7-gcc-ninja-release"                                                          // | || [O.2] PR7_REL   ||
    biosMirrorDirName   string = "![.agents]"                                                                        // | || [O.2] BIOS_MIR  ||
)                                                                                                                    // | || [O.2] C_END     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Option A Geometry & CMake House Count Pins | Z=0 PINS ]--------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Pins Rev 5, 10-Floor CMake House file count, 6 preset lanes & bit/trit symmetry bounds.             | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives Block 4 `VerifyCommandsExtCalipers()` exact compile-time anchors for drift detection.         | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Declares exported uint32 constants matching `runner.go` Rev 5 geometry invariants.                  | || [O.3] DOC_HOW   ||
const (                                                                                                              // | || [O.3] P_BEG     ||
    ExtInterfaceRev    uint32 = 5                                                                                    // | || [O.3] REV5      ||
    ExtCMakeHouseFiles uint32 = 10                                                                                   // | || [O.3] HOUSE_10  ||
    ExtPresetLanes     uint32 = 6                                                                                    // | || [O.3] LANES_6   ||
    ExtWordMinBits     uint32 = 16                                                                                   // | || [O.3] BIT_MIN   ||
    ExtTritMinLanes    uint32 = 8                                                                                    // | || [O.3] TRT_MIN   ||
)                                                                                                                    // | || [O.3] P_END     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Elastic Fallback Corridor (MIN / IDEAL / MAX) | Z=0 ENVELOPE ]-----------------------------------------+ || [O.4] ENVELOPE  ||
// || | DOC: WHAT - Declares MIN=16, IDEAL=64 & MAX=256 capacity corridor constants for Block 4 triad bounds checks.    | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps sibling package audit bounds uniform with `runner.go`, `presets.go` & `workspace.go`.         | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Sets immutable corridor pins read directly by Block 4 `CommandsExtTriadGate()`.                     | || [O.4] DOC_HOW   ||
const (                                                                                                              // | || [O.4] E_BEG     ||
    ExtFallbackMinCap uint32 = 16                                                                                    // | || [O.4] MIN=16    ||
    ExtIdealCap       uint32 = 64                                                                                    // | || [O.4] IDEAL=64  ||
    ExtMaxCap         uint32 = 256                                                                                   // | || [O.4] MAX=256   ||
)                                                                                                                    // | || [O.4] E_END     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Sets up the fixed preset names and safety bounds upfront before extended commands run. : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Pins all 6 GCC/Clang/Release CMake presets, 10-Floor CMake House file counts,    : || [O.5] INTERMED  ||
// ||   :   and `![.agents]` BIOS mirror constants cleanly inside Block 2 before Block 3 handlers launch tools.         : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Locks 0-dep stdlib imports, 10-Floor CMake House file quota, and BIOS   : || [O.5] ENGINE    ||
// ||   :   mirror skip boundaries in Static Hemisphere X before any subprocess or filesystem walk executes in Block 3. : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=go_opening.pkg | archetype=operational | zero_deps=true | cgo=false | wx_safe=true      : || [O.6] POSTURE   ||
// ||   : @intake_posture+ python=false | width_ceiling=143 | record_bytes=144 | no_leak=true | audience=tri            : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ schema_tier=standard                                                                         : || [O.6] POSTURE2  ||
// ||   : Equilibrium Confirmed: Preset names, 10-Floor CMake roster & stdlib imports locked cleanly ahead of Block 3.  : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Extended Track 0 & BIOS Handlers         | [Z:+1] BODY     || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org | [B.1] CTest, Watchman & Bare-Metal | [B.2] CMake House & BIOS Mirror | [B.3] WHY/Gate     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart & Extended Command Flow (class=go_pkg | B.0->B.1..B.3) | Z=0 NAVIGATION MAP ]-------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   Track 0 Runners : `cmdCTest()`, `cmdWatchman()`, `cmdBareMetal()` over colon-free Track 0.   | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> CMake & BIOS    : `cmdCMake()` (audit/gcc/clang/release) & `cmdBios()` (audit + 0-dep sync). | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   WHY & Contract  : Isolation & zero-drift parity guarantees yielding cleanly to Block 4.      | || [B.0] ITEM_3    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Track 0 CTest, Watchman & Bare-Metal Command Handlers | Z=0 TRACK0_CMDS ]---------------------+ || [B.1] T0_CMDS   ||
// || | DOC: WHAT - Runs labeled Track 0 CTest suites, `track0_watchman`, and `no_std` `bare_metal` Cargo checks.       | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Replaces long shell invocations with deterministic, alias-routed Go subcommands honoring `--dry-run`| || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Resolves Track 0 via `presets.ResolveTrack`, ensures Ninja cache warmth, then invokes CTest/Cargo.  | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Track 0 Pair Lookup & CTest Subcommand (`cmdCTest`) ]---------------------------------------------- | || [B.1.1] CTEST   ||
func (c *Context) track0Pair() (presets.TrackSpec, workspace.TrackDir, error) {                                      // | || [B.1.1] FN_T0P  ||
    ts, ok := presets.ResolveTrack(c.Manifest, "t0")                                                                 // | || [B.1.1] RES_T0  ||
    td, hasDir := c.Tracks["t0"]                                                                                     // | || [B.1.1] GET_TD  ||
    if !ok || !hasDir {                                                                                              // | || [B.1.1] CHK_T0  ||
        return presets.TrackSpec{}, workspace.TrackDir{}, errors.New("track 0 unavailable")                          // | || [B.1.1] ERR_T0  ||
    }                                                                                                                // | || [B.1.1] END_T0  ||
    return ts, td, nil                                                                                               // | || [B.1.1] RET_T0  ||
}                                                                                                                    // | || [B.1.1] END_T0P ||
func (c *Context) cmdCTest() error {                                                                                 // | || [B.1.1] FN_CT   ||
    ts, td, err := c.track0Pair()                                                                                    // | || [B.1.1] GET_P   ||
    if err != nil {                                                                                                  // | || [B.1.1] CHK_P   ||
        return err                                                                                                   // | || [B.1.1] RET_P   ||
    }                                                                                                                // | || [B.1.1] END_P   ||
    if err := c.runCMakeBuild(ts, td); err != nil {                                                                  // | || [B.1.1] DO_BLD  ||
        return err                                                                                                   // | || [B.1.1] RET_BLD ||
    }                                                                                                                // | || [B.1.1] END_BLD ||
    lbl := strings.TrimSpace(c.Opts.Label)                                                                           // | || [B.1.1] LBL_OPT ||
    if lbl == "" && c.Opts.SubArg != "" && c.Opts.SubArg != "list" && c.Opts.SubArg != "all" {                       // | || [B.1.1] CHK_SUB ||
        lbl = c.Opts.SubArg                                                                                          // | || [B.1.1] LBL_SUB ||
    }                                                                                                                // | || [B.1.1] END_SUB ||
    return c.runTrack0CTestBatons(ts, td, lbl)                                                                       // | || [B.1.1] RUN_CT  ||
}                                                                                                                    // | || [B.1.1] END_CT  ||
// || | ---[ B.1.2: Track 0 Watchman & Bare-Metal Subcommands (`cmdWatchman`, `cmdBareMetal`) ]------------------------ | || [B.1.2] WTCH_BM ||
func (c *Context) cmdWatchman() error {                                                                              // | || [B.1.2] FN_WTCH ||
    ts, td, err := c.track0Pair()                                                                                    // | || [B.1.2] GET_WP  ||
    if err != nil {                                                                                                  // | || [B.1.2] CHK_WP  ||
        return err                                                                                                   // | || [B.1.2] RET_WP  ||
    }                                                                                                                // | || [B.1.2] END_WP  ||
    manifest := filepath.Join(td.AbsPath, ts.CargoManifest)                                                          // | || [B.1.2] W_MAN   ||
    args := []string{"run", "--manifest-path", manifest, "--bin", "track0_watchman"}                                 // | || [B.1.2] W_ARGS  ||
    if c.Opts.Release {                                                                                              // | || [B.1.2] W_REL   ||
        args = append(args, "--release")                                                                             // | || [B.1.2] W_AREL  ||
    }                                                                                                                // | || [B.1.2] W_EREL  ||
    return c.runCmd(td.AbsPath, nil, "cargo", args...)                                                               // | || [B.1.2] RUN_W   ||
}                                                                                                                    // | || [B.1.2] END_W   ||
func (c *Context) cmdBareMetal() error {                                                                             // | || [B.1.2] FN_BM   ||
    ts, td, err := c.track0Pair()                                                                                    // | || [B.1.2] GET_BP  ||
    if err != nil {                                                                                                  // | || [B.1.2] CHK_BP  ||
        return err                                                                                                   // | || [B.1.2] RET_BP  ||
    }                                                                                                                // | || [B.1.2] END_BP  ||
    var ldg *BatonLedger                                                                                             // | || [B.1.2] BM_LDG  ||
    var dig string                                                                                                   // | || [B.1.2] BM_DIG  ||
    if !c.Opts.DryRun {                                                                                              // | || [B.1.2] CHK_BMB ||
        ldg = LoadBatonLedger(c.Root)                                                                                // | || [B.1.2] LD_BML  ||
        if d, dErr := TrackInputDigest(c.Root, "t0", td, "semantic", ""); dErr == nil {                              // | || [B.1.2] DIG_BM  ||
            dig = d                                                                                                  // | || [B.1.2] SET_BD  ||
            if hit, reu, lim := ldg.CheckAndTouch("t0:bare_metal", dig, c.Opts.Force); hit {                         // | || [B.1.2] HIT_BM  ||
                _ = ldg.Save()                                                                                       // | || [B.1.2] SAV_BM  ||
                _, _ = fmt.Fprintf(c.Out,                                                                            // | || [B.1.2] PRT_BM  ||
                    "OMNI [bare-metal t0] [BATON +1:PROCEED] (reuses=%d/%d)\n", reu, lim)                            // | || [B.1.2] PRT_BM2 ||
                return nil                                                                                           // | || [B.1.2] RET_BM  ||
            }                                                                                                        // | || [B.1.2] END_HBM ||
        }                                                                                                            // | || [B.1.2] END_DBM ||
    }                                                                                                                // | || [B.1.2] END_CBM ||
    t0 := time.Now()                                                                                                 // | || [B.1.2] T_BM    ||
    manifest := filepath.Join(td.AbsPath, ts.CargoManifest)                                                          // | || [B.1.2] B_MAN   ||
    if err := c.runCmd(td.AbsPath, nil, "cargo", "check", "--manifest-path", manifest,                               // | || [B.1.2] RUN_BM1 ||
        "--no-default-features", "--features", "bare_metal"); err != nil {                                           // | || [B.1.2] RUN_BM2 ||
        return err                                                                                                   // | || [B.1.2] ERR_BM  ||
    }                                                                                                                // | || [B.1.2] END_RBM ||
    if ldg != nil && dig != "" {                                                                                     // | || [B.1.2] MNT_BM  ||
        ldg.Mint("t0:bare_metal", dig, "semantic", time.Since(t0).Milliseconds())                                    // | || [B.1.2] DO_MBM  ||
        _ = ldg.Save()                                                                                               // | || [B.1.2] SV_MBM  ||
    }                                                                                                                // | || [B.1.2] END_MBM ||
    return nil                                                                                                       // | || [B.1.2] OK_BM   ||
}                                                                                                                    // | || [B.1.2] END_BM  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> CMake House Auditor, Isolated Preset Lanes & BIOS Mirror Sync | Z=0 CMAKE_BIOS ]------------+ || [B.2] CMK_BIOS  ||
// || | DOC: WHAT - Audits the 10-Floor CMake House, runs isolated Track 0/7 CMake+CTest, & audits/syncs BIOS.          | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps primary `target/cmake_track{0,7}` warm across sweeps & enforces 0-drift BIOS parity.          | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Uses `presets.toml` isolated `build_dir` entries & pure stdlib file copy/verify for `![.agents]/`.  | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: CMake House Audit & Isolated Preset Runners (`cmdCMake`, `runCMakePresetAndTest`) ]---------------- | || [B.2.1] CMAKE   ||
func (c *Context) cmakeHouseFiles(t0Dir, t7Dir string) ([]string, string, string, []string) {                        // | || [B.2.1] FN_CHF  ||
    cmkFiles := []string{                                                                                            // | || [B.2.1] SL_CMK  ||
        filepath.Join(c.Root, "cmake", "toolchain.cmake"),                                                           // | || [B.2.1] F0_TC   ||
        filepath.Join(c.Root, "cmake", "probe_factory.cmake"),                                                       // | || [B.2.1] F1_PF   ||
        filepath.Join(c.Root, "cmake", "registry_reader.cmake"),                                                     // | || [B.2.1] F2_RR   ||
        filepath.Join(c.Root, "cmake", "track_0", "headers.cmake"),                                                  // | || [B.2.1] F3_HD   ||
        filepath.Join(c.Root, "cmake", "track_0", "config_seam.cmake"),                                              // | || [B.2.1] F4_CS   ||
        filepath.Join(c.Root, "cmake", "track_0", "asm_probes.cmake"),                                               // | || [B.2.1] F5_AP   ||
        filepath.Join(c.Root, "cmake", "track_0", "probe_matrix.cmake"),                                             // | || [B.2.1] F6_PM   ||
        filepath.Join(t0Dir, "CMakeLists.txt"),                                                                      // | || [B.2.1] F7_RT   ||
        filepath.Join(c.Root, "cmake", "track_7", "polyglot_probes.cmake"),                                          // | || [B.2.1] F8_T7P  ||
        filepath.Join(t7Dir, "CMakeLists.txt"),                                                                      // | || [B.2.1] F9_T7R  ||
    }                                                                                                                // | || [B.2.1] SL_END  ||
    regFile := filepath.Join(c.Root, "cmake", "registry.toml")                                                       // | || [B.2.1] REG_F   ||
    regFrame := filepath.Join(c.Root, "cmake", "registry.frame")                                                     // | || [B.2.1] FRM_F   ||
    slateFiles := []string{                                                                                          // | || [B.2.1] SLT_0   ||
        filepath.Join(t0Dir, "cmake.slate"),                                                                         // | || [B.2.1] SLT_T0  ||
        filepath.Join(t7Dir, "cmake.slate"),                                                                         // | || [B.2.1] SLT_T7  ||
    }                                                                                                                // | || [B.2.1] SLT_E   ||
    return cmkFiles, regFile, regFrame, slateFiles                                                                   // | || [B.2.1] RET_CHF ||
}                                                                                                                    // | || [B.2.1] END_CHF ||
func (c *Context) auditCMakeHouse() error {                                                                          // | || [B.2.1] FN_AUD  ||
    _, td0, err := c.track0Pair()                                                                                    // | || [B.2.1] GET_TD  ||
    if err != nil {                                                                                                  // | || [B.2.1] CHK_TD  ||
        return err                                                                                                   // | || [B.2.1] RET_TD  ||
    }                                                                                                                // | || [B.2.1] END_TD  ||
    td7, hasT7 := c.Tracks["t7"]                                                                                     // | || [B.2.1] GET_T7  ||
    if !hasT7 {                                                                                                      // | || [B.2.1] CHK_T7  ||
        return errors.New("track 7 unavailable for 10-Floor CMake House audit")                                      // | || [B.2.1] ERR_T7  ||
    }                                                                                                                // | || [B.2.1] END_T7  ||
    cmkFiles, regFile, regFrame, slateFiles := c.cmakeHouseFiles(td0.AbsPath, td7.AbsPath)                           // | || [B.2.1] GET_FLS ||
    allFourteen := append(append([]string{}, cmkFiles...), regFile, regFrame)                                        // | || [B.2.1] ALL_14A ||
    allFourteen = append(allFourteen, slateFiles...)                                                                 // | || [B.2.1] ALL_14B ||
    oc := c.omnicheckPath()                                                                                          // | || [B.2.1] OC_BIN  ||
    fmtArgs := append([]string{"fmt", "--check"}, allFourteen...)                                                    // | || [B.2.1] FMT_A   ||
    if err := c.runCmd(c.Root, nil, oc, fmtArgs...); err != nil {                                                    // | || [B.2.1] RUN_FMT ||
        return err                                                                                                   // | || [B.2.1] ERR_FMT ||
    }                                                                                                                // | || [B.2.1] END_FMT ||
    sealArgs := append([]string{"seal", "--verify"}, allFourteen...)                                                 // | || [B.2.1] SL_A    ||
    if err := c.runCmd(c.Root, nil, oc, sealArgs...); err != nil {                                                   // | || [B.2.1] RUN_SL  ||
        return err                                                                                                   // | || [B.2.1] ERR_SL  ||
    }                                                                                                                // | || [B.2.1] END_SL  ||
    cmkArgs := append([]string{"cmake"}, cmkFiles...)                                                                // | || [B.2.1] CMK_A   ||
    if err := c.runCmd(c.Root, nil, oc, cmkArgs...); err != nil {                                                    // | || [B.2.1] RUN_CMK ||
        return err                                                                                                   // | || [B.2.1] ERR_CMK ||
    }                                                                                                                // | || [B.2.1] END_CMK ||
    if err := c.runCmd(c.Root, nil, oc, "toml", regFile); err != nil {                                               // | || [B.2.1] RUN_TML ||
        return err                                                                                                   // | || [B.2.1] ERR_TML ||
    }                                                                                                                // | || [B.2.1] END_TML ||
    if err := c.runCmd(c.Root, nil, oc, "frame", regFrame); err != nil {                                             // | || [B.2.1] RUN_FRM ||
        return err                                                                                                   // | || [B.2.1] ERR_FRM ||
    }                                                                                                                // | || [B.2.1] END_FRM ||
    sltArgs := append([]string{"slate"}, slateFiles...)                                                              // | || [B.2.1] SLT_A   ||
    return c.runCmd(c.Root, nil, oc, sltArgs...)                                                                     // | || [B.2.1] RUN_SLT ||
}                                                                                                                    // | || [B.2.1] END_AUD ||
func (c *Context) runCMakePresetAndTest(presetName string) error {                                                   // | || [B.2.1] FN_PRST ||
    cp, ok := presets.ResolveCMakePreset(c.Manifest, presetName)                                                     // | || [B.2.1] RES_CP  ||
    if !ok {                                                                                                         // | || [B.2.1] CHK_CP  ||
        return fmt.Errorf("cmake preset %q not found", presetName)                                                   // | || [B.2.1] ERR_CP  ||
    }                                                                                                                // | || [B.2.1] END_CP  ||
    td, hasDir := c.Tracks[cp.Track]                                                                                 // | || [B.2.1] GET_PTD ||
    if !hasDir {                                                                                                     // | || [B.2.1] CHK_PTD ||
        return fmt.Errorf("track %q unavailable for preset %q", cp.Track, presetName)                                // | || [B.2.1] RET_PTD ||
    }                                                                                                                // | || [B.2.1] END_PTD ||
    srcDir := td.AbsPath                                                                                             // | || [B.2.1] SRC_D   ||
    if cp.UseAlias {                                                                                                 // | || [B.2.1] IF_ALS  ||
        alDir, alErr := c.ensureTrackAlias(td)                                                                       // | || [B.2.1] ENS_AL  ||
        if alErr != nil {                                                                                            // | || [B.2.1] CHK_AL  ||
            return alErr                                                                                             // | || [B.2.1] RET_AL  ||
        }                                                                                                            // | || [B.2.1] END_AL  ||
        srcDir = alDir                                                                                               // | || [B.2.1] SET_AL  ||
    }                                                                                                                // | || [B.2.1] END_ALS ||
    buildDir := filepath.Join(c.Root, cp.BuildDir)                                                                   // | || [B.2.1] BLD_D   ||
    if NeedsCMakeConfigureWithType(buildDir, srcDir, cp.BuildType, c.Opts.Reconfigure) {                             // | || [B.2.1] CHK_NCC ||
        targetRoot := filepath.Join(c.Root, c.Manifest.Workspace.TargetDir)                                          // | || [B.2.1] TGT_RT  ||
        if !c.Opts.DryRun && isSubpathOf(targetRoot, buildDir) {                                                     // | || [B.2.1] SAFE_RM ||
            if rmErr := os.RemoveAll(buildDir); rmErr != nil {                                                       // | || [B.2.1] DO_RM   ||
                return rmErr                                                                                         // | || [B.2.1] RET_RM  ||
            }                                                                                                        // | || [B.2.1] END_RM  ||
        }                                                                                                            // | || [B.2.1] END_SRM ||
        cfgArgs := []string{                                                                                         // | || [B.2.1] CFG_0   ||
            "-S", srcDir, "-B", buildDir, "-G", cp.Generator,                                                        // | || [B.2.1] CFG_1   ||
            "-DCMAKE_C_COMPILER=" + cp.CCompiler,                                                                    // | || [B.2.1] CFG_2   ||
            "-DCMAKE_CXX_COMPILER=" + cp.CXXCompiler,                                                                // | || [B.2.1] CFG_3   ||
            "-DCMAKE_BUILD_TYPE=" + cp.BuildType,                                                                    // | || [B.2.1] CFG_4   ||
        }                                                                                                            // | || [B.2.1] CFG_5   ||
        if cfgErr := c.runCmd(c.Root, nil, "cmake", cfgArgs...); cfgErr != nil {                                     // | || [B.2.1] CFG_6   ||
            return cfgErr                                                                                            // | || [B.2.1] RET_CFG ||
        }                                                                                                            // | || [B.2.1] END_CFG ||
    }                                                                                                                // | || [B.2.1] END_NCC ||
    h := ProbeHostHeadroom(c.Opts.Jobs)                                                                              // | || [B.2.1] PRB_H   ||
    if err := c.runCmd(c.Root, nil, "cmake", "--build", buildDir,                                                    // | || [B.2.1] DO_BLD  ||
        "--parallel", strconv.Itoa(h.BuildJobs)); err != nil {                                                       // | || [B.2.1] DO_BLD2 ||
        return err                                                                                                   // | || [B.2.1] RET_BLD ||
    }                                                                                                                // | || [B.2.1] END_BLD ||
    ctArgs := []string{                                                                                              // | || [B.2.1] CT_ARG  ||
        "--test-dir", buildDir, "-j", strconv.Itoa(h.CTestJobs), "--output-on-failure",                              // | || [B.2.1] CT_ARG2 ||
    }                                                                                                                // | || [B.2.1] CT_ARGE ||
    if lbl := strings.TrimSpace(c.Opts.Label); lbl != "" {                                                           // | || [B.2.1] CHK_LB  ||
        ctArgs = append(ctArgs, "-L", lbl)                                                                           // | || [B.2.1] ADD_LB  ||
    }                                                                                                                // | || [B.2.1] END_LB  ||
    return c.runCmd(c.Root, nil, "ctest", ctArgs...)                                                                 // | || [B.2.1] RUN_CT  ||
}                                                                                                                    // | || [B.2.1] END_PRST||
func (c *Context) cmdCMake() error {                                                                                 // | || [B.2.1] FN_CMK  ||
    switch c.Opts.SubArg {                                                                                           // | || [B.2.1] SW_CMK  ||
    case "", "list", "audit":                                                                                        // | || [B.2.1] C_AUD   ||
        return c.auditCMakeHouse()                                                                                   // | || [B.2.1] D_AUD   ||
    case "gcc":                                                                                                      // | || [B.2.1] C_GCC   ||
        return c.runCMakePresetAndTest(presetTrack0GCC)                                                              // | || [B.2.1] D_GCC   ||
    case "clang":                                                                                                    // | || [B.2.1] C_CLG   ||
        return c.runCMakePresetAndTest(presetTrack0Clang)                                                            // | || [B.2.1] D_CLG   ||
    case "release":                                                                                                  // | || [B.2.1] C_REL   ||
        return c.runCMakePresetAndTest(presetTrack0Release)                                                          // | || [B.2.1] D_REL   ||
    case "t7-gcc":                                                                                                   // | || [B.2.1] C_7GCC  ||
        return c.runCMakePresetAndTest(presetTrack7GCC)                                                              // | || [B.2.1] D_7GCC  ||
    case "t7-clang":                                                                                                 // | || [B.2.1] C_7CLG  ||
        return c.runCMakePresetAndTest(presetTrack7Clang)                                                            // | || [B.2.1] D_7CLG  ||
    case "t7-release":                                                                                               // | || [B.2.1] C_7REL  ||
        return c.runCMakePresetAndTest(presetTrack7Release)                                                          // | || [B.2.1] D_7REL  ||
    default:                                                                                                         // | || [B.2.1] C_DEF   ||
        return fmt.Errorf("unknown cmake subcommand %q (expected audit, gcc, clang, release, t7-*)",                 // | || [B.2.1] ERR_CM1 ||
            c.Opts.SubArg)                                                                                           // | || [B.2.1] ERR_CM2 ||
    }                                                                                                                // | || [B.2.1] END_SW  ||
}                                                                                                                    // | || [B.2.1] END_CMK ||
// || | ---[ B.2.2: CPI-SI BIOS Audit & Zero-Dep Mirror Sync (`cmdBios`, `syncBiosMirror`) ]--------------------------- | || [B.2.2] BIOS    ||
func isBiosSkippedPath(relSlash string, isDir bool) bool {                                                           // | || [B.2.2] FN_SKP  ||
    base := filepath.Base(relSlash)                                                                                  // | || [B.2.2] SKP_B   ||
    if isDir && (base == ".git" || base == ".cache" || base == "target") {                                           // | || [B.2.2] SKP_DIR ||
        return true                                                                                                  // | || [B.2.2] RET_SD  ||
    }                                                                                                                // | || [B.2.2] END_SD  ||
    if strings.HasPrefix(relSlash, "host/local_system_card") {                                                       // | || [B.2.2] SKP_LC  ||
        return true                                                                                                  // | || [B.2.2] RET_LC  ||
    }                                                                                                                // | || [B.2.2] END_LC  ||
    if strings.HasPrefix(relSlash, "host/system_card") && strings.Contains(base, ".local.") {                        // | || [B.2.2] SKP_SC  ||
        return true                                                                                                  // | || [B.2.2] RET_SC  ||
    }                                                                                                                // | || [B.2.2] END_SC  ||
    if strings.HasPrefix(relSlash, "scratchpads/active/") &&                                                         // | || [B.2.2] SKP_SP1 ||
        strings.Contains(base, "_host_system_updates") && strings.HasSuffix(base, ".md") {                           // | || [B.2.2] SKP_SP2 ||
        return true                                                                                                  // | || [B.2.2] RET_SP  ||
    }                                                                                                                // | || [B.2.2] END_SP  ||
    return false                                                                                                     // | || [B.2.2] RET_OK  ||
}                                                                                                                    // | || [B.2.2] END_SKP ||
func collectBiosFiles(rootDir string) (map[string]fs.FileMode, error) {                                              // | || [B.2.2] FN_COL  ||
    out := make(map[string]fs.FileMode)                                                                              // | || [B.2.2] MK_OUT  ||
    err := filepath.WalkDir(rootDir, func(p string, d fs.DirEntry, wErr error) error {                               // | || [B.2.2] WLK_RT  ||
        if wErr != nil {                                                                                             // | || [B.2.2] CHK_WE  ||
            return wErr                                                                                              // | || [B.2.2] RET_WE  ||
        }                                                                                                            // | || [B.2.2] END_WE  ||
        rel, rErr := filepath.Rel(rootDir, p)                                                                        // | || [B.2.2] DO_REL  ||
        if rErr != nil || rel == "." {                                                                               // | || [B.2.2] CHK_DOT ||
            return rErr                                                                                              // | || [B.2.2] RET_DOT ||
        }                                                                                                            // | || [B.2.2] END_DOT ||
        relSlash := filepath.ToSlash(rel)                                                                            // | || [B.2.2] TO_SL   ||
        if isBiosSkippedPath(relSlash, d.IsDir()) {                                                                  // | || [B.2.2] IF_SKP  ||
            if d.IsDir() {                                                                                           // | || [B.2.2] IS_DIR  ||
                return filepath.SkipDir                                                                              // | || [B.2.2] SKP_D   ||
            }                                                                                                        // | || [B.2.2] END_ID  ||
            return nil                                                                                               // | || [B.2.2] SKP_F   ||
        }                                                                                                            // | || [B.2.2] END_SKP ||
        if d.IsDir() {                                                                                               // | || [B.2.2] CONT_D  ||
            return nil                                                                                               // | || [B.2.2] RET_D   ||
        }                                                                                                            // | || [B.2.2] END_CD  ||
        info, iErr := d.Info()                                                                                       // | || [B.2.2] GET_INF ||
        if iErr != nil {                                                                                             // | || [B.2.2] CHK_INF ||
            return iErr                                                                                              // | || [B.2.2] RET_INF ||
        }                                                                                                            // | || [B.2.2] END_INF ||
        out[relSlash] = info.Mode().Perm()                                                                           // | || [B.2.2] REC_M   ||
        return nil                                                                                                   // | || [B.2.2] WLK_OK  ||
    })                                                                                                               // | || [B.2.2] END_WLK ||
    return out, err                                                                                                  // | || [B.2.2] RET_COL ||
}                                                                                                                    // | || [B.2.2] END_COL ||
func syncBiosMirror(srcRoot, dstRoot string) (int, int, error) {                                                     // | || [B.2.2] FN_SYN  ||
    srcFiles, err := collectBiosFiles(srcRoot)                                                                       // | || [B.2.2] COL_SRC ||
    if err != nil {                                                                                                  // | || [B.2.2] CHK_SRC ||
        return 0, 0, err                                                                                             // | || [B.2.2] RET_SRC ||
    }                                                                                                                // | || [B.2.2] END_SRC ||
    if err := os.MkdirAll(dstRoot, 0o755); err != nil {                                                              // | || [B.2.2] MK_DST  ||
        return 0, 0, err                                                                                             // | || [B.2.2] RET_MKD ||
    }                                                                                                                // | || [B.2.2] END_MKD ||
    dstFiles, err := collectBiosFiles(dstRoot)                                                                       // | || [B.2.2] COL_DST ||
    if err != nil {                                                                                                  // | || [B.2.2] CHK_DST ||
        return 0, 0, err                                                                                             // | || [B.2.2] RET_DST ||
    }                                                                                                                // | || [B.2.2] END_DST ||
    keys := make([]string, 0, len(srcFiles))                                                                         // | || [B.2.2] MK_KEYS ||
    for k := range srcFiles {                                                                                        // | || [B.2.2] LP_KEYS ||
        keys = append(keys, k)                                                                                       // | || [B.2.2] ADD_KEY ||
    }                                                                                                                // | || [B.2.2] END_LPK ||
    sort.Strings(keys)                                                                                               // | || [B.2.2] SRT_K   ||
    copied := 0                                                                                                      // | || [B.2.2] CPY_0   ||
    for _, rel := range keys {                                                                                       // | || [B.2.2] LP_CPY  ||
        srcP := filepath.Join(srcRoot, filepath.FromSlash(rel))                                                      // | || [B.2.2] SRC_P   ||
        dstP := filepath.Join(dstRoot, filepath.FromSlash(rel))                                                      // | || [B.2.2] DST_P   ||
        srcRaw, rErr := os.ReadFile(srcP)                                                                            // | || [B.2.2] RD_S    ||
        if rErr != nil {                                                                                             // | || [B.2.2] CHK_RS  ||
            return 0, 0, rErr                                                                                        // | || [B.2.2] RET_RS  ||
        }                                                                                                            // | || [B.2.2] END_RS  ||
        dstRaw, dErr := os.ReadFile(dstP)                                                                            // | || [B.2.2] RD_D    ||
        if dErr != nil || !bytes.Equal(srcRaw, dstRaw) {                                                             // | || [B.2.2] CMP_SD  ||
            if mkErr := os.MkdirAll(filepath.Dir(dstP), 0o755); mkErr != nil {                                       // | || [B.2.2] MK_PAR  ||
                return 0, 0, mkErr                                                                                   // | || [B.2.2] RET_PAR ||
            }                                                                                                        // | || [B.2.2] END_PAR ||
            if wErr := os.WriteFile(dstP, srcRaw, srcFiles[rel]); wErr != nil {                                      // | || [B.2.2] WR_D    ||
                return 0, 0, wErr                                                                                    // | || [B.2.2] RET_WD  ||
            }                                                                                                        // | || [B.2.2] END_WD  ||
            copied++                                                                                                 // | || [B.2.2] INC_CPY ||
        }                                                                                                            // | || [B.2.2] END_CMP ||
    }                                                                                                                // | || [B.2.2] END_LPC ||
    for rel := range dstFiles {                                                                                      // | || [B.2.2] LP_PRN  ||
        if _, keep := srcFiles[rel]; !keep {                                                                         // | || [B.2.2] CHK_KP  ||
            if rmErr := os.Remove(filepath.Join(dstRoot, filepath.FromSlash(rel))); rmErr != nil {                   // | || [B.2.2] RM_STL  ||
                return 0, 0, rmErr                                                                                   // | || [B.2.2] RET_RMS ||
            }                                                                                                        // | || [B.2.2] END_RMS ||
        }                                                                                                            // | || [B.2.2] END_KP  ||
    }                                                                                                                // | || [B.2.2] END_LPP ||
    for _, rel := range keys {                                                                                       // | || [B.2.2] LP_VFY  ||
        sRaw, sErr := os.ReadFile(filepath.Join(srcRoot, filepath.FromSlash(rel)))                                   // | || [B.2.2] V_RD_S  ||
        dRaw, dErr := os.ReadFile(filepath.Join(dstRoot, filepath.FromSlash(rel)))                                   // | || [B.2.2] V_RD_D  ||
        if sErr != nil || dErr != nil || !bytes.Equal(sRaw, dRaw) {                                                  // | || [B.2.2] V_CMP   ||
            return len(keys), copied, fmt.Errorf("bios mirror parity drift at %s", rel)                              // | || [B.2.2] V_ERR   ||
        }                                                                                                            // | || [B.2.2] END_VC  ||
    }                                                                                                                // | || [B.2.2] END_LPV ||
    return len(keys), copied, nil                                                                                    // | || [B.2.2] RET_SYN ||
}                                                                                                                    // | || [B.2.2] END_SYN ||
func (c *Context) cmdBios() error {                                                                                  // | || [B.2.2] FN_BIOS ||
    runSh := filepath.Join(c.Root, ".agents", "tools", "cpi-si", "runners", "run.sh")                                // | || [B.2.2] RUN_SH  ||
    switch c.Opts.SubArg {                                                                                           // | || [B.2.2] SW_BIOS ||
    case "", "list", "audit":                                                                                        // | || [B.2.2] B_AUD   ||
        return c.runCmd(c.Root, nil, "bash", runSh, "audit")                                                         // | || [B.2.2] RUN_BA  ||
    case "sync":                                                                                                     // | || [B.2.2] B_SYN   ||
        if err := c.runCmd(c.Root, nil, "bash", runSh, "audit"); err != nil {                                        // | || [B.2.2] SYN_AUD ||
            return err                                                                                               // | || [B.2.2] ERR_BA  ||
        }                                                                                                            // | || [B.2.2] END_BA  ||
        srcRoot := filepath.Join(c.Root, ".agents")                                                                  // | || [B.2.2] SRC_AG  ||
        dstRoot := filepath.Join(filepath.Dir(c.Root), biosMirrorDirName)                                            // | || [B.2.2] DST_AG  ||
        if c.Opts.DryRun {                                                                                           // | || [B.2.2] IF_DRY  ||
            _, _ = fmt.Fprintf(c.Out,                                                                                // | || [B.2.2] PRT_D1  ||
                "[DRY-RUN] sync %s -> %s (verify 0 drift)\n", srcRoot, dstRoot)                                      // | || [B.2.2] PRT_D2  ||
            return nil                                                                                               // | || [B.2.2] RET_DRY ||
        }                                                                                                            // | || [B.2.2] END_DRY ||
        total, copied, err := syncBiosMirror(srcRoot, dstRoot)                                                       // | || [B.2.2] DO_SYN  ||
        if err != nil {                                                                                              // | || [B.2.2] CHK_SYN ||
            return err                                                                                               // | || [B.2.2] RET_SYE ||
        }                                                                                                            // | || [B.2.2] END_SYN ||
        _, _ = fmt.Fprintf(c.Out,                                                                                    // | || [B.2.2] PRT_OK1 ||
            "OMNI [bios sync] files=%d copied=%d drift=0 VERDICT: +1:PROCEED\n", total, copied)                      // | || [B.2.2] PRT_OK2 ||
        return nil                                                                                                   // | || [B.2.2] SYN_OK  ||
    default:                                                                                                         // | || [B.2.2] B_DEF   ||
        return fmt.Errorf("unknown bios subcommand %q (expected audit, sync)", c.Opts.SubArg)                        // | || [B.2.2] ERR_BD  ||
    }                                                                                                                // | || [B.2.2] END_SWB ||
}                                                                                                                    // | || [B.2.2] END_BIOS||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// ||   + - [ B.3: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.3] Z=-1 BOX  ||
// ||   : For Everyday Builders: Turns CTest labels, Watchman, bare-metal Rust, multi-compiler CMake, and BIOS mirror   : || [B.3] HUMAN     ||
// ||   :   syncing into short, repeatable `omni` commands backed by zero third-party scripts or dependencies.          : || [B.3] HUMAN+    ||
// ||   : For Intermediate Developers: Preserves `target/cmake_track{0,7}` warmth across 6 isolated GCC/Clang/Release   : || [B.3] INTERMED  ||
// ||   :   presets, audits all 10 CMake House files + twins via `omnicheck`, and enforces byte-for-byte BIOS parity.   : || [B.3] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep `go_body.pkg` extended runner conduits (`CGO_ENABLED=0`)       : || [B.3] ENGINE    ||
// ||   :   enforcing machine-local BIOS skip filters and deterministic `--dry-run` plans ahead of Block 4 QA.          : || [B.3] ENGINE+   ||
// ||   : @body_contract class=go_body.pkg | archetype=operational | cgo=false | zero_deps=true | commands=5            : || [B.3] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=4                            : || [B.3] CONTRACT+ ||
// ||   : Extended command handlers sealed inside 143+1 cols; yielding cleanly to Block 4 Cell-Level DAR Bench.         : || [B.3] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.3] FLOOR     ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Extended Runner Bench  | [Z:+1] AUDIT    || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | A.1 Always | A.2 Never | A.3 Assert | A.4 Emerge+DAR | A.5 Proof | A.6 WHY             || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Extended Runner Cell Bench (class=go_audit.pkg | A.0->A.1..A.6) | Z=0 BENCH ]---------------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Always Pass  : `VerifyCommandsExtCalipers()` locks Rev 5, 10-Floor CMake count & corridor.   | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] Never Fail   : `ProbeBiosSkipFilter()` proves machine-local host cards never leak on sync.   | || [A.0] ITEM_2    ||
// || | - [A.3] [ASSERT]   Assertions   : `PreflightCommandsExt()` locks calipers, skip guards & 6 preset identifiers.  | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   Triad & DAR  : `CommandsExtTriadGate()` + `DAR_MAP 1..4` recovery coordinates.               | || [A.0] ITEM_4    ||
// || | - [A.5] [PROOF]    Proof Sheet  : Synthesized VALID / SOUND proof record handed across Audit --> Closing.       | || [A.0] ITEM_5    ||
// || | - [A.6] [WHY]      Contract     : Tri-Audience WHY & `@audit_contract` (`class=go_audit.pkg`, `no_leak=true`).  | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (O.3..O.4 Caliper Verification) | Z=0 ALWAYS_PASS ]-------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Checks Rev 5, 10 CMake House files, 6 preset lanes, bit/trit ladder & MIN..MAX bounds.              | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures static pins cannot drift out of sync with Track 0 CMake House or `runner.go`.               | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluates pure arithmetic invariants inside `VerifyCommandsExtCalipers()` with zero I/O.            | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Immutable Geometry & Corridor Caliper Check (`VerifyCommandsExtCalipers`) ]------------------------ | || [A.1.1] CALIPER ||
// VerifyCommandsExtCalipers checks immutable Rev 5, CMake House count, and corridor bounds.                         // | || [A.1.1] DOC_CAL ||
func VerifyCommandsExtCalipers() bool {                                                                              // | || [A.1.1] FN_CAL  ||
    return ExtInterfaceRev == 5 &&                                                                                   // | || [A.1.1] REV_PIN ||
        ExtCMakeHouseFiles == 10 &&                                                                                  // | || [A.1.1] HSE_PIN ||
        ExtPresetLanes == 6 &&                                                                                       // | || [A.1.1] LNE_PIN ||
        (ExtWordMinBits/2) == ExtTritMinLanes &&                                                                     // | || [A.1.1] LAD_PIN ||
        ExtFallbackMinCap > 0 &&                                                                                     // | || [A.1.1] MIN_NZ  ||
        ExtFallbackMinCap <= ExtIdealCap &&                                                                          // | || [A.1.1] MID_PIN ||
        ExtIdealCap <= ExtMaxCap                                                                                   // ==| || [A.1.1] MAX_PIN ||
}                                                                                                                    // | || [A.1.1] CAL_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Adversarial BIOS Skip Guard Probe) | Z=0 NEVER_FAIL ]---------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Probes `isBiosSkippedPath` against machine-local host cards, caches, and tracked BIOS files.        | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees workstation-local files are never synced while canonical plans/skills always mirror.     | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Runs pure in-memory negative & positive path tests inside `ProbeBiosSkipFilter()`.                  | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Adversarial Machine-Local Skip Filter Verification (`ProbeBiosSkipFilter`) ]----------------------- | || [A.2.1] SKIP_PRB||
// ProbeBiosSkipFilter validates local-file exclusions and canonical BIOS path retention.                            // | || [A.2.1] DOC_PRB ||
func ProbeBiosSkipFilter() error {                                                                                   // | || [A.2.1] FN_PRB  ||
    if !isBiosSkippedPath("host/local_system_card.md", false) ||                                                     // | || [A.2.1] CHK_LC  ||
        !isBiosSkippedPath("host/system_card.local.toml", false) ||                                                  // | || [A.2.1] CHK_SC  ||
        !isBiosSkippedPath("scratchpads/active/2026_host_system_updates.md", false) ||                               // | || [A.2.1] CHK_SP  ||
        !isBiosSkippedPath(".cache", true) {                                                                         // | || [A.2.1] CHK_CH  ||
        return errors.New("commands_ext validation failed: local BIOS exclusion leaked")                             // | || [A.2.1] ERR_LK  ||
    }                                                                                                                // | || [A.2.1] END_LK  ||
    if isBiosSkippedPath("README.md", false) ||                                                                      // | || [A.2.1] CHK_RD  ||
        isBiosSkippedPath("plans/active/stage2_track0_headers_wave.md", false) {                                     // | || [A.2.1] CHK_PL  ||
        return errors.New("commands_ext validation failed: tracked BIOS file skipped")                               // | || [A.2.1] ERR_SK  ||
    }                                                                                                                // | || [A.2.1] END_SK  ||
    return nil                                                                                                     // ==| || [A.2.1] PRB_OK  ||
}                                                                                                                    // | || [A.2.1] END_PRB ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Live Assertions (Preflight & Preset Name Invariants) | Z=0 ASSERTIONS ]-----------+ || [A.3] ASSERT    ||
// || | DOC: WHAT - Asserts calipers, BIOS skip filter, and all 3 CMake preset lane strings remain non-empty & distinct.| || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Traps any corrupted preset constant or broken skip guard before any subprocess launches.            | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Composes `VerifyCommandsExtCalipers()` + `ProbeBiosSkipFilter()` in `PreflightCommandsExt()`.       | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Composite Non-Destructive Preflight Assertion (`PreflightCommandsExt`) ]--------------------------- | ||[A.3.1] PREFLIGHT||
// PreflightCommandsExt runs non-destructive caliper, skip-filter, and preset assertions.                            // | || [A.3.1] DOC_PF  ||
func PreflightCommandsExt() error {                                                                                  // | || [A.3.1] FN_PF   ||
    if !VerifyCommandsExtCalipers() {                                                                                // | || [A.3.1] CHK_CAL ||
        return errors.New("commands_ext preflight failed: static calipers drifted")                                  // | || [A.3.1] ERR_CAL ||
    }                                                                                                                // | || [A.3.1] END_CAL ||
    if err := ProbeBiosSkipFilter(); err != nil {                                                                    // | || [A.3.1] CHK_SKP ||
        return err                                                                                                   // | || [A.3.1] ERR_SKP ||
    }                                                                                                                // | || [A.3.1] END_SKP ||
    if presetTrack0GCC == "" || presetTrack0Clang == "" || presetTrack0Release == "" ||                              // | || [A.3.1] CHK_PR1 ||
        presetTrack7GCC == "" || presetTrack7Clang == "" || presetTrack7Release == "" ||                             // | || [A.3.1] CHK_PR2 ||
        presetTrack0GCC == presetTrack0Clang || presetTrack0GCC == presetTrack7GCC {                                 // | || [A.3.1] CHK_PR3 ||
        return errors.New("commands_ext preflight failed: CMake preset lane pins drifted")                           // | || [A.3.1] ERR_PR  ||
    }                                                                                                                // | || [A.3.1] END_PR  ||
    return nil                                                                                                     // ==| || [A.3.1] PF_OK   ||
}                                                                                                                    // | || [A.3.1] END_PF  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Signal Triad, T4 Interlock & DAR_MAP | Z=0 EMERGENCE ]----------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Exposes `CommandsExtTriadGate()` routing +1 / 0 / -1 / NULL and maps `DAR_MAP 1..4` fault coords.   | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Gives callers and Block 5 readiness probes one unified quad-state gate with zero side effects.      | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Checks `PreflightCommandsExt()` (HALT), corridor bounds (ROLLBACK), MIN cap (AWAIT), else PROCEED.  | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Quad-State Signal Triad Gate (`CommandsExtTriadGate`) ]-------------------------------------------- | || [A.4.1] TRIAD_FN||
// CommandsExtTriadGate enforces Catch (+1/0), Throw (-1), and Tripwire (NULL) T4 routing.                           // | || [A.4.1] DOC_TG  ||
func CommandsExtTriadGate(capVal uint32) StatusCode {                                                                // | || [A.4.1] FN_TG   ||
    if PreflightCommandsExt() != nil {                                                                               // | || [A.4.1] GATE_W  ||
        return StatusHalt                                                                                            // | || [A.4.1] RET_HLT ||
    }                                                                                                                // | || [A.4.1] END_W   ||
    if capVal < ExtFallbackMinCap || capVal > ExtMaxCap {                                                            // | || [A.4.1] CHK_BND ||
        return StatusRollback                                                                                        // | || [A.4.1] RET_RBK ||
    }                                                                                                                // | || [A.4.1] END_BND ||
    if capVal == ExtFallbackMinCap {                                                                                 // | || [A.4.1] CHK_AW  ||
        return StatusAwait                                                                                           // | || [A.4.1] RET_AW  ||
    }                                                                                                                // | || [A.4.1] END_AW  ||
    return StatusProceed                                                                                           // ==| || [A.4.1] RET_PR  ||
}                                                                                                                    // | || [A.4.1] END_TG  ||
// || | ---[ A.4.2: DAR Fault-Localization Table (DAR_MAP 1..4) ]------------------------------------------------------ | || [A.4.2] DAR_MAP ||
// || | DAR_MAP 1: sec=A.1 -> target=ext_calipers | fix=restore O.3..O.4 Rev 5, 10-Floor CMake & 6 preset lane pins     | || [A.4.2] DAR_1   ||
// || | DAR_MAP 2: sec=A.2 -> target=bios_skip | fix=repair B.2.2 local host-card & cache exclusion rules               | || [A.4.2] DAR_2   ||
// || | DAR_MAP 3: sec=A.3 -> target=preset_lanes | fix=restore O.2 distinct Track 0/7 gcc/clang/release preset names   | || [A.4.2] DAR_3   ||
// || | DAR_MAP 4: sec=A.4 -> target=triad_bounds | fix=pass capacity inside [ExtFallbackMinCap ..= ExtMaxCap]          | || [A.4.2] DAR_4   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Proof Sheet Synthesis (Live VALID / SOUND -> AUDIT --> CLOSING) | Z=0 PROOF_SHEET ]------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes `A.1..A.4` verification/validation verdicts into a unified Block 4 Proof Sheet.         | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Anchors Block 5 `PROOF_CARD` directly to audited in-memory calipers, skip filters & unit `-race`.   | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Records static section states and hands control cleanly across the Audit --> Closing airlock.       | || [A.5] DOC_HOW   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms CMake preset names and BIOS local-file shields stay intact before running.    : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs 10-Floor CMake and 6-lane calipers with `ProbeBiosSkipFilter()` under      : || [A.6] INTERMED  ||
// ||   :   `go_audit.pkg` so machine-local host cards never leak across BIOS mirror syncs.                             : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Non-destructive Go QA bench verified under 4-tier `go test -race` and   : || [A.6] ENGINE    ||
// ||   :   locked by `CommandsExtTriadGate()` with 4x4 coverage and explicit `DAR_MAP 1..4` localization pointers.     : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=go_audit.pkg | archetype=go_qa_bench | verify=calipers | validate=go_test_race          : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ four_sections=true | self_audit=true | signal_triad=true | t4_tripwires=true | dar_cell=true : || [A.6] CONTR_2   ||
// ||   : @audit_contract+ non_destructive=true | no_leak=true | audience=tri | schema_tier=standard                    : || [A.6] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING        | [Z:+1] CLOSE    || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | C.1 Readiness | C.2 Safe-Stop | C.3 Proof Card | C.4 Commit | C.5 Witness & 3rd Key    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX & Output Map (C.0 -> C.1..C.5 | AUDIT --> CLOSING) | Z=0 PORT ]--------------------------+ || [C.0] INDEX     ||
// || | - [C.1] [PLAY]     : Readiness probes `IsCommandsExtReady()` & `CommandsExtStatus()` ("READY"/"UNAVAILABLE").   | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT]  : 4 safe-stop T4 positions (`POS_1..POS_4`) & downstream Track 7 / Makefile consumers.       | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]   : `PROOF_CARD` binding + canonical `CommandsExtModuleID` identity constant.                  | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]   : Dual-Audience WHY, `@closing_contract` & 4 witness clauses (`proceed..halt`).              | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS]  : Outward derived 3rd Scripture key (`PENDING` until ALGO-02 mint).                          | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] Epilogue Readiness Probe & Status Handshake | Z=0 PLAY ]----------------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Publishes `IsCommandsExtReady()` and `CommandsExtStatus()` gated directly by Block 4 preflight.     | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Lets unit suites and startup diagnostics confirm extended runner invariants without side effects.   | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Calls `PreflightCommandsExt()` cleanly and returns boolean readiness or canonical status string.    | || [C.1] DOC_HOW   ||
// IsCommandsExtReady returns true when PreflightCommandsExt clears all invariants.                                  // | || [C.1] DOC_RDY   ||
func IsCommandsExtReady() bool {                                                                                     // | || [C.1] FN_RDY    ||
    return PreflightCommandsExt() == nil                                                                             // | || [C.1] RET_RDY   ||
}                                                                                                                    // | || [C.1] END_RDY   ||
// CommandsExtStatus returns "READY" or "UNAVAILABLE" for startup health handshakes.                                 // | || [C.1] DOC_STS   ||
func CommandsExtStatus() string {                                                                                    // | || [C.1] FN_STS    ||
    if IsCommandsExtReady() {                                                                                        // | || [C.1] IF_RDY    ||
        return "READY"                                                                                               // | || [C.1] RET_OK    ||
    }                                                                                                                // | || [C.1] END_IF    ||
    return "UNAVAILABLE"                                                                                             // | || [C.1] RET_BAD   ||
}                                                                                                                    // | || [C.1] END_STS   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Quad-State T4 Safe-Stop Positions (+1 / 0 / -1 / NULL) | Z=0 T4_SWITCH ]---------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Defines the 4 T4 exit states and downstream consumers for `commands_ext.go`.                        | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Prevents ambiguous error states across CTest, CMake House audits, Watchman, and BIOS mirror sync.   | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Maps `+1`, `0`, `-1`, and `NULL` cleanly to `ExitProceed`, `ExitRollback`, and `ExitUsage`.         | || [C.2] DOC_HOW   ||
// || | - proceed  : +1:PROCEED  ( CTest, Watchman, bare-metal, CMake House, or BIOS sync verified with 0 drift )       | || [C.2.1] POS_1   ||
// || | - await    : 0:AWAIT     ( `--dry-run` plan emitted cleanly or MIN-cap fallback standby with zero mutation )    | || [C.2.1] POS_2   ||
// || | - rollback : -1:ROLLBACK ( Failing CTest/Cargo/CMake/BIOS audit or unknown subcommand exits cleanly code 1 )    | || [C.2.1] POS_3   ||
// || | - halt     : NULL:HALT   ( Static caliper or skip-filter tripwire locks dispatch closed before execution )      | || [C.2.1] POS_4   ||
// || | - batons   : runner.go | cmd/omni/main.go | tests/unit/omni_test.go | omnicode/Makefile | root Makefile         | ||[C.2.1] CONSUMERS||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card Binding & Module Identity Seal | Z=0 SEAL ]----------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 `PROOF_SHEET` to `PROOF_CARD` and publishes `CommandsExtModuleID`.                    | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Provides deterministic provenance and module identity for Track 7 unit tests and audits.            | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - References `A.5` proof verdict and exports constant dot-separated module ID string.                 | || [C.3] DOC_HOW   ||
// || | PROOF_CARD: proof_sheet_ref=A.5 | verdict=+1:PROCEED | validity=VALID | soundness=SOUND | commands=5 | deps=0   | || [C.3] CARD      ||
// CommandsExtModuleID publishes the canonical dot-separated module identity.                                        // | || [C.3] DOC_ID    ||
const CommandsExtModuleID string = "omnicode.track7.infra.omni.runner.commands_ext"                                  // | || [C.3] SEAL_ID   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Tri-Audience WHY, Closing Contract & 4 Witness Clauses | Z=0 COMMIT ]-------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Locks closing commitment contract and all 4 T4 witness statements inside Block 5 Sanctuary.         | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Satisfies `closing.rs` 5/5 `+1:STANDARD` verification and binds outward behavior honestly.          | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Declares closing contract fields (`go_closing.pkg`) and `witness_proceed..witness_halt` clauses.    | || [C.4] DOC_HOW   ||
// ||   + - [ Tri-Audience WHY, @closing_contract & Witness Clauses | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - -+ || [C.4] Z=-1 BOX  ||
// ||   : For Everyday Builders: Keeps all extended Track 0 and BIOS workbench commands predictable and easy to run.    : || [C.4] HUMAN     ||
// ||   : For Intermediate Developers: Preserves isolated GCC/Clang/Release CMake presets & 0-drift BIOS mirror parity. : || [C.4] INTERMED  ||
// ||   : For Systems Programmers & Consumers: Publishes `IsCommandsExtReady`, `CommandsExtStatus` & 5 `Context` verbs. : || [C.4] ENGINE    ||
// ||   : @closing_contract class=go_closing.pkg | audience=tri | schema_tier=standard | archetype=go_closing           : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | t4_positions=4 | third_key=true | zero_deps=true   : || [C.4] CONTR_2   ||
// ||   : @closing_contract+ cgo=false | no_leak=true                                                                   : || [C.4] CONTR_3   ||
// ||   : witness_proceed: All 5 extended commands execute cleanly with isolated preset dirs and 0-drift BIOS parity.   : || [C.4] WIT_PRO   ||
// ||   : witness_await: Dry-run and MIN-cap fallback rest cleanly without mutating build trees or BIOS mirrors.        : || [C.4] WIT_AWT   ||
// ||   : witness_rollback: Failing CTest, Cargo, CMake audit, or unknown subcommand aborts cleanly with exit code 1.   : || [C.4] WIT_RBK   ||
// ||   : witness_halt: Broken calipers or BIOS exclusion leak trip the preflight gate closed before any exec runs.     : || [C.4] WIT_HLT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// || +---[ C.5: [WITNESS] Outward 3rd Key Witness (Derived from M.7) | Z=-1 SANCTUARY ]--------------------------------+ || [C.5] THIRD_KEY ||
// || | DOC: WHAT - Carries the ALGO-02 derived 3rd Scripture key anchoring outward stewardship to Block 1 M.7.         | || [C.5] DOC_WHAT  ||
// || | DOC: WHY  - Completes the triadic witness chain (`KJV=0 + WEB=+1 -> 3rd Key`) verified by `omnicheck seal`.     | || [C.5] DOC_WHY   ||
// || | DOC: HOW  - Populated deterministically by `omnicheck seal --mint --open` from Psalms 119:138 + 2 Chron 2:9.    | || [C.5] DOC_HOW   ||
// ||   + - [ SCRIPTURE:THIRD:KEY | DERIVED FROM BLOCK 1 M.7 WITNESSES ] - - - - - - - - - - - - - - - - - - - - - - - -+ || [C.5] Z=-1 BOX  ||
// ||   : @scripture_third_key 1 Chronicles 2:5 (open:WEB) [C42.107[0-+++]]                                             : || [C.5] THIRD_REF ||
// ||   :   "The sons of Perez: Hezron, and Hamul."                                                                     : || [C.5] THIRD_TXT ||
// ||   :   Triadic origin: [C65.241[++++0]] + [C46.44[-00++]] -> [C42.107[0-+++]]                                      : || [C.5] ANCHOR    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.5] END       ||
// +======================================================================================================================+===================+
