// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 7 `omni` CLI Entrypoint Binary   | [Z:+1] METADATA || [Z:+1] METADATA ||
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
// || | @file          <TRACK 7> : {Toolchain, Validation, Ops & Publishing}/infra/omni/cmd/omni/main.go                | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track7.infra.omni.cli                                                                   | || [M.2] ID        ||
// || | @group         track7.infra.omni                                                                                | || [M.2] GROUP     ||
// || | @layer         Track 7 Layer 3 - Toolchain CLI Entrypoint Executable                                            | || [M.2] LAYER     ||
// || | @archetype     go_cmd | operational | std_only | zero_deps | cgo_disabled | tier_1_working                      | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> <cli_conductor> [ go_cmd_omni ] | Option A 143+1 LF = 144 B                             | || [M.2] ONTOLOGY  ||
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
// || | @role          Boot Autonomic Conductor CLI Binary Under Sandwich-Effect Block 4 Preflight Gate                 | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; 5/5 +1:STANDARD Target)                                       | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | Go 1.26.8 stdlib-only | CGO_ENABLED=0 | static_binary                                | || [M.5] PROFILE   ||
// || | @scale         O(1) CLI startup wrapper delegating commands into `internal/runner`                              | || [M.5] SCALE     ||
// || | @format        go_cli_conductor                                                                                 | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-trit <=> Option A 143+1 LF = 144 B                                 | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=16 | IDEAL=64 | MAX=256                                                     | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain lang:go binary:omni cgo:false zero_deps:true                                    | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: os.Args + stdin/env | out: target/release/omni -> internal/runner                            | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; 80 banner).    | || [M.6] INVAR 1   ||
// || |                2. Strictly Go stdlib + local internal/runner (`CGO_ENABLED=0` static binary build).             | || [M.6] INVAR 2   ||
// || |                3. `main()` executes Sandwich-Effect Block 4 `PreflightCLI()` before dispatching user args.      | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Genesis 43:19                                                                                  : || [KJV 0] ANCHOR  ||
// ||   :   "And they came near to the steward of Joseph's house, and they communed with him at the door of the house," : || [KJV 0] TXT     ||
// ||   :   [C5.94[0-000]]                                                                                              : || [KJV 0] COORD   ||
// ||   : @scripture_web Genesis 44:1                                                                                   : || [WEB +1] LIGHT  ||
// ||   :   "He commanded the steward of his house, saying, 'Fill the men's sacks with food, as much as they can carry, : || [WEB +1] TXT    ||
// ||   :   and put every man's money in his sack's mouth." [C5.110[00--+]]                                             : || [WEB +1] TXT+   ||
// ||   :   Coordinates: [C5.94[0-000]] (Genesis 43:19) | [C5.110[00--+]] (Genesis 44:1) dual-witness anchor            : || [M.7] ANCHOR    ||
// ||   : @principle     A disciplined gatekeeper verifies readiness at the threshold before issuing commands.          : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:0f8a0e571814a16f46ad0ea8:9642719451ddfaaca167792ecc00c5cd24a5c6266b926767      : || [SEAL] ALGO-02  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Provides the compiled `omni` command (`target/release/omni`) so one short word runs  : || [M.8] HUMAN     ||
// ||   :     builds, tests, formatting, seals, scaffolds, Wi-Fi/Era checks, and Track audits from anywhere.            : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Keeps `cmd/omni` thin and deterministic, gating `os.Args[1:]` through Block 4  : || [M.8] INTERMED  ||
// ||   :     `CLITriadGate` and cascading `runner.PreflightRunner()` before invoking `runner.Execute`.                 : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Zero-external-dep `CGO_ENABLED=0` static binary entrypoint aligned    : || [M.8] ENGINE    ||
// ||   :     1:1 with `go_*.cmd` contracts and returning Quad-State T4 POSIX exit codes (`0`/`1`/`2`).                 : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=go_metadata.cmd | modules=10 | tags=24 | seal=V2 | zero_deps=true | no_leak=true : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard                                                       : || [M.9] CONTR_2   ||
// ||   : Identity, 0-dep CLI entrypoint contract & ALGO-02 witness locked; yielding Static Hemisphere X to Block 2.    : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | PACKAGE IMPORTS, PINS & CONFIG | [Z:+1] THRESHOLD  || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Package/Imports | O.2 Status | O.3 Pins | O.4 Corridor | O.5 Opts | O.6 Gate    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & CLI Conductor Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-------------+ || [REQ] O.0 INDEX ||
// || | - [class]  go_opening.cmd : Zero-dep Go 1.26 CLI entrypoint (`cmd/omni/main.go`) delegating to `runner`.        | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Package & Imports : `package main` + stdlib (`errors`, `fmt`, `os`) + `internal/runner`.   | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Status & Errors   : Quad-state `CLIStatusCode` (-2..+1) and `ErrCLIHalt` sentinel.         | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Geometry & Rev    : Immutable Rev 5 & 16..64-bit <=> 8..32-trit width ladder constants.    | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Elastic Corridor  : MIN=16 / IDEAL=64 / MAX=256 bounds for Block 4 triad verification.     | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     LaunchCfg & Gate  : `LaunchCfg` POD, Tri-Audience model & verified `@intake_posture`.      | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Package Identity & Pure Go Stdlib Imports | Z=0 THRESHOLD ]--------------------------------------------+ || [O.1] IMPORTS   ||
// || | DOC: WHAT - Declares `package main` with pure Go stdlib imports plus internal `runner` conductor package.       | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps the `omni` binary 100% offline-buildable with zero external modules or CGO bridges.           | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Uses 4-space Option A framing (`0` hard tabs) and confines `main()` exclusively to Block 5 C.1.     | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Executable Package Header & Stdlib Imports ([MIN/REQ]) ]------------------------------------------- | || [O.1.1] IMPORTS ||
// Package main launches the Track 7 `omni` autonomic toolchain conductor CLI binary.                                // | || [O.1] DOC_PKG   ||
package main                                                                                                         // | || [O.1] PKG_DECL  ||
import (                                                                                                             // | || [O.1] IMP_OPEN  ||
    "errors"                                                                                                         // | || [O.1] STD_ERR   ||
    "fmt"                                                                                                            // | || [O.1] STD_FMT   ||
    "os"                                                                                                             // | || [O.1] STD_OS    ||
    "omnicode/track7/infra/omni/internal/runner"                                                                     // | || [O.1] INT_RUN   ||
)                                                                                                                    // | || [O.1] IMP_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Quad-State Status Sentinels & Binary Constants | Z=0 SENTINELS ]---------------------------------------+ || [O.2] ERRORS    ||
// || | DOC: WHAT - Locks Quad-State `CLIStatusCode` (-2..-1..0..+1) and `ErrCLIHalt` startup tripwire sentinel.        | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Gives Block 4 `CLITriadGate` explicit verdicts before Block 5 `main()` invokes `runner.Execute`.    | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Defines signed `int8` discriminants matching Track 0/7 T4 semantics across all Go packages.         | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Quad-State CLI Status Enum & Halt Sentinel ([MIN/REQ]) ]------------------------------------------- | || [O.2.1] STATUS  ||
// CLIStatusCode represents Block 4 triad verdicts gating binary execution.                                          // | || [O.2] DOC_SC    ||
type CLIStatusCode int8                                                                                              // | || [O.2] TYPE_SC   ||
const (                                                                                                              // | || [O.2] CONST_B   ||
    CLIStatusHalt     CLIStatusCode = -2                                                                             // | || [O.2] HALT      ||
    CLIStatusRollback CLIStatusCode = -1                                                                             // | || [O.2] ROLLBACK  ||
    CLIStatusAwait    CLIStatusCode = 0                                                                              // | || [O.2] AWAIT     ||
    CLIStatusProceed  CLIStatusCode = 1                                                                              // | || [O.2] PROCEED   ||
)                                                                                                                    // | || [O.2] CONST_E   ||
var ErrCLIHalt = errors.New("omni CLI halted at startup preflight")                                                  // | || [O.2] ERR_HALT  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Option A Geometry & ABI Revision Pins | Z=0 PINS ]-------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Pins Rev 5 ABI revision and 16..64-bit <=> 8..32-trit width ladder constants.                       | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives Block 4 `VerifyCLICalipers()` exact compile-time anchors for drift detection.                 | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Declares exported uint32 constants matching sibling `internal/runner` Rev 5 pins.                   | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ABI Revision & Width Ladder Pins ([MIN/REQ]) ]----------------------------------------------------- | || [O.3.1] PINS    ||
const (                                                                                                              // | || [O.3] PINS_B    ||
    CLIInterfaceRev uint32 = 5                                                                                       // | || [O.3] REV5      ||
    CLIWordMinBits  uint32 = 16                                                                                      // | || [O.3] BITS_MIN  ||
    CLIWordMaxBits  uint32 = 64                                                                                      // | || [O.3] BITS_MAX  ||
    CLITritMinLanes uint32 = 8                                                                                       // | || [O.3] TRIT_MIN  ||
    CLITritMaxLanes uint32 = 32                                                                                      // | || [O.3] TRIT_MAX  ||
)                                                                                                                    // | || [O.3] PINS_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Elastic Fallback Corridor (MIN / IDEAL / MAX) | Z=0 ENVELOPE ]-----------------------------------------+ || [O.4] ENVELOPE  ||
// || | DOC: WHAT - Declares MIN=16, IDEAL=64, MAX=256 & buffer capacity corridor constants for Block 4 triad checks.   | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps CLI startup bounds uniform with every Track 7 `infra/omni` internal package.                  | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Sets immutable corridor constants read directly by `CLIBoundsProbe()` and `CLITriadGate()`.         | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Elastic Capacity Corridor Constants ([STD]) ]------------------------------------------------------ | || [O.4.1] CORRIDOR||
const (                                                                                                              // | || [O.4] ENV_B     ||
    CLIFallbackMinCap uint32 = 16                                                                                    // | || [O.4] MIN=16    ||
    CLIIdealCap       uint32 = 64                                                                                    // | || [O.4] IDEAL=64  ||
    CLIMaxCap         uint32 = 256                                                                                   // | || [O.4] MAX=256   ||
    CLIBufferCap      uint32 = 64                                                                                    // | || [O.4] BUF=64    ||
)                                                                                                                    // | || [O.4] ENV_E     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// || +---[ O.5: Startup Launch Configuration Record | Z=0 TYPES ]------------------------------------------------------+ || [O.5] TYPES     ||
// || | DOC: WHAT - Defines the plain `LaunchCfg` struct pairing caller `os.Args[1:]` with an envelope guard scalar.    | || [O.5] DOC_WHAT  ||
// || | DOC: WHY  - Keeps startup configuration value-typed without mutating global flag state before preflight clears. | || [O.5] DOC_WHY   ||
// || | DOC: HOW  - Populated in Block 5 `main()` and validated cleanly by Block 3 `NormalizeLaunchCfg` / `Validate`.   | || [O.5] DOC_HOW   ||
// || | ---[ O.5.1: LaunchCfg Value Record ([STD]) ]------------------------------------------------------------------- | || [O.5.1] TYPES   ||
// LaunchCfg pairs caller CLI arguments with an envelope guard value.                                                // | || [O.5] DOC_LC    ||
type LaunchCfg struct {                                                                                              // | || [O.5] TYPE_LC   ||
    Cap  uint32                                                                                                      // | || [O.5] LC_CAP    ||
    Args []string                                                                                                    // | || [O.5] LC_ARGS   ||
}                                                                                                                    // | || [O.5] LC_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.5] END       ||
// ||   + - [ O.5b: Tri-Audience Mental Model | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Sets pure stdlib imports, constants, and launch records upfront before code runs.      : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Keeps `package main` thin under `go_opening.cmd`, separating `LaunchCfg` & T4    : || [O.5] INTERMED  ||
// ||   :   sentinels from Block 3 normalization, Block 4 preflight gating, and Block 5 `os.Exit(runner.Execute(...))`. : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Isolates Static Hemisphere X contracts (`CGO_ENABLED=0`, zero external  : || [O.5] ENGINE    ||
// ||   :   deps) ahead of Sandwich-Effect CLI startup verification in Block 4 and Block 5.                             : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=go_opening.cmd | archetype=operational | wx_safe=true | zero_deps=true | cgo=false      : || [O.6] POSTURE   ||
// ||   : @intake_posture+ python=false | width_ceiling=143 | record_bytes=144 | no_leak=true | audience=tri            : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ schema_tier=standard                                                                         : || [O.6] POSTURE2  ||
// ||   : Equilibrium Confirmed: Binary imports, T4 constants, and LaunchCfg locked cleanly upfront at t = 0.           : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | CLI Config Normalizer & Status Adapter    | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org | [B.1] Config Adapter | [B.2] Launch Check | [B.3] Tri-Audience WHY & Body Contract        || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart & Structural Flow (B.0 -> B.1..B.3 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]---------+ || [B.0] ORG CHART ||
// || | - [class] go_body.cmd : Pure startup config normalization & corridor guard (zero `func main()`, zero `os.Exit`).| || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Config Adapter : `NormalizeLaunchCfg()` clamping nil or zero caps safely to `CLIFallbackMin`.| || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Launch Check   : `ValidateLaunchCfg()` ensuring caller launch slice is inside bounds.        | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   WHY & Contract : Tri-Audience CLI wrapper notes + `@body_contract` yielding cleanly to Audit.| || [B.0] ITEM_3    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Launch Config Normalizer | Z=0 NORMALIZER ]---------------------------------------------------+ || [B.1] NORM      ||
// || | DOC: WHAT - Normalizes an optional `*LaunchCfg` safely into `[CLIFallbackMinCap ..= CLIMaxCap]`.                | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents nil pointers or zero capacities from reaching Block 4 preflight or Block 5 `main()`.       | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Pure value normalizer returning a bounded `LaunchCfg` copy without mutating global CLI state.       | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Bounded LaunchCfg Value Normalizer ([MIN/REQ]) ]--------------------------------------------------- | || [B.1.1] NORM_FN ||
// NormalizeLaunchCfg returns valid defaults when raw is nil or out of bounds.                                       // | || [B.1] DOC_NLC   ||
func NormalizeLaunchCfg(raw *LaunchCfg) LaunchCfg {                                                                  // | || [B.1] FN_NLC    ||
    if raw == nil || raw.Cap < CLIFallbackMinCap || raw.Cap > CLIMaxCap {                                            // | || [B.1] CHK_RAW   ||
        return LaunchCfg{Cap: CLIFallbackMinCap}                                                                     // | || [B.1] RET_DEF   ||
    }                                                                                                                // | || [B.1] END_RAW   ||
    return LaunchCfg{Cap: raw.Cap, Args: raw.Args}                                                                   // | || [B.1] RET_NORM  ||
}                                                                                                                    // | || [B.1] NLC_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Startup Envelope Validation | Z=0 VALIDATE ]------------------------------------------------+ || [B.2] VALIDATE  ||
// || | DOC: WHAT - Validates `*LaunchCfg` capacity sits cleanly inside `[CLIFallbackMinCap ..= CLIMaxCap]`.            | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Gives Block 4 `PreflightCLI` and `CLITriadGate` a pure O(1) bounds predicate before dispatch.       | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Returns `CLIStatusProceed` on corridor match or `CLIStatusRollback` on nil or bounds drift.         | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Startup Corridor Guard Predicate ([MIN/REQ]) ]----------------------------------------------------- | || [B.2.1] VAL_FN  ||
// ValidateLaunchCfg verifies cap sits cleanly inside [CLIFallbackMinCap ..= CLIMaxCap].                             // | || [B.2] DOC_VLC   ||
func ValidateLaunchCfg(cfg *LaunchCfg) CLIStatusCode {                                                               // | || [B.2] FN_VLC    ||
    if cfg == nil || cfg.Cap < CLIFallbackMinCap || cfg.Cap > CLIMaxCap {                                            // | || [B.2] CHK_VLC   ||
        return CLIStatusRollback                                                                                     // | || [B.2] RET_VRBK  ||
    }                                                                                                                // | || [B.2] END_VLC   ||
    return CLIStatusProceed                                                                                          // | || [B.2] RET_VOK   ||
}                                                                                                                    // | || [B.2] VLC_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// ||   + - [ B.3: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.3] Z=-1 BOX  ||
// ||   : For Everyday Builders: Keeps the binary executable thin so command behavior stays testable in `runner`.       : || [B.3] HUMAN     ||
// ||   : For Intermediate Developers: Isolates `NormalizeLaunchCfg` and `ValidateLaunchCfg` cleanly in Block 3 while   : || [B.3] INTERMED  ||
// ||   :   deferring all preflight checks to Block 4 and `main()` / `os.Exit` strictly to Block 5 C.1.                 : || [B.3] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep `go_body.cmd` Y-Space boundary (`CGO_ENABLED=0`, `no_leak=true`: || [B.3] ENGINE    ||
// ||   :   and zero test or process-exit leakage) ahead of Sandwich-Effect CLI startup verification.                   : || [B.3] ENGINE+   ||
// ||   : @body_contract class=go_body.cmd | archetype=operational | cgo=false | zero_deps=true | no_leak=true          : || [B.3] CONTRACT  ||
// ||   : @body_contract+ audience=tri | schema_tier=standard | subsections=2                                           : || [B.3] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.3] FLOOR     ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | CLI Startup DAR Bench   | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | A.1 Always | A.2 Never | A.3 Assert | A.4 Emerge+DAR | A.5 Proof | A.6 WHY             || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & CLI Entrypoint DAR Bench (class=go_audit.cmd | A.0->A.1..A.6) | Z=0 BENCH ]-----------------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Always Pass  : `VerifyCLICalipers()` checks Rev 5, trit/bit ladder & MIN..MAX corridor.      | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] Never Fail   : `CLIBoundsProbe()` rejects out-of-corridor values cleanly with ROLLBACK.      | || [A.0] ITEM_2    ||
// || | - [A.3] [ASSERT]   Assertions   : `PreflightCLI()` checks calipers, LaunchCfg fault paths & `PreflightRunner`.  | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   Triad & DAR  : `CLITriadGate()` + `DAR_MAP 1..4` recovery coordinates.                       | || [A.0] ITEM_4    ||
// || | - [A.5] [PROOF]    Proof Sheet  : Synthesized VALID / SOUND proof record handed across Audit --> Closing.       | || [A.0] ITEM_5    ||
// || | - [A.6] [WHY]      Contract     : Tri-Audience WHY & `@audit_contract` (`class=go_audit.cmd`, `no_leak=true`).  | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (O.3..O.4 Caliper Verification) | Z=0 ALWAYS_PASS ]-------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Checks Rev 5, bit/trit symmetry, and MIN..IDEAL..MAX buffer corridor constants.                     | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures CLI binary bounds cannot drift out of sync with sibling `internal/runner`.                  | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluates pure arithmetic invariants inside `VerifyCLICalipers()` with zero I/O.                    | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Immutable Geometry & Corridor Caliper Check (`VerifyCLICalipers`) ]-------------------------------- | || [A.1.1] CALIPER ||
// VerifyCLICalipers returns true iff all immutable O.3..O.4 binary bounds remain consistent.                        // | || [A.1] DOC_CAL   ||
func VerifyCLICalipers() bool {                                                                                      // | || [A.1] FN_CAL    ||
    return CLIInterfaceRev == 5 &&                                                                                   // | || [A.1] REV_PIN   ||
        (CLIWordMinBits/2) == CLITritMinLanes &&                                                                     // | || [A.1] LAD_MIN   ||
        (CLITritMaxLanes*2) == CLIWordMaxBits &&                                                                     // | || [A.1] LAD_MAX   ||
        CLIFallbackMinCap > 0 &&                                                                                     // | || [A.1] ENV_NZ    ||
        CLIFallbackMinCap <= CLIIdealCap &&                                                                          // | || [A.1] ENV_MID   ||
        CLIIdealCap <= CLIMaxCap &&                                                                                  // | || [A.1] ENV_HI    ||
        CLIBufferCap >= CLIFallbackMinCap &&                                                                         // | || [A.1] CORR_MIN  ||
        CLIBufferCap <= CLIMaxCap                                                                                  // ==| || [A.1] CORR_PIN  ||
}                                                                                                                    // | || [A.1] CAL_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Corridor Bounds Trap) | Z=0 NEVER_FAIL ]----------------------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Verifies caller capacity lies inside `[CLIFallbackMinCap ..= CLIMaxCap]` without mutation.          | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Rejects invalid corridor parameters cleanly with `CLIStatusRollback` before `main()` runs.          | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Evaluates pure O(1) range bounds inside `CLIBoundsProbe()`.                                         | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Corridor Bounds Trap Verification (`CLIBoundsProbe`) ]--------------------------------------------- | || [A.2.1] BOUNDS  ||
// CLIBoundsProbe verifies capVal sits inside [CLIFallbackMinCap ..= CLIMaxCap].                                     // | || [A.2] DOC_BP    ||
func CLIBoundsProbe(capVal uint32) CLIStatusCode {                                                                   // | || [A.2] FN_BP     ||
    if capVal < CLIFallbackMinCap || capVal > CLIMaxCap {                                                            // | || [A.2] CORR_CHK  ||
        return CLIStatusRollback                                                                                     // | || [A.2] CORR_ERR  ||
    }                                                                                                                // | || [A.2] CORR_END  ||
    return CLIStatusProceed                                                                                          // | || [A.2] CORR_OK   ||
}                                                                                                                    // | || [A.2] BP_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Live Assertions (Cascaded Startup Preflight) | Z=0 ASSERTIONS ]-------------------+ || [A.3] ASSERT    ||
// || | DOC: WHAT - Checks calipers, LaunchCfg nominal/fault paths & cascades into `runner.PreflightRunner()`.          | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees every sub-package holds before `main()` ever dispatches `os.Args[1:]`.                   | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Composes `VerifyCLICalipers()`, `NormalizeLaunchCfg()` & `runner.PreflightRunner()` in memory.      | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Composite Non-Destructive Startup Preflight (`PreflightCLI`) ]------------------------------------- | ||[A.3.1] PREFLIGHT||
// PreflightCLI checks binary calipers, LaunchCfg fault paths, and `runner.PreflightRunner()`.                       // | || [A.3] DOC_PF    ||
func PreflightCLI() error {                                                                                          // | || [A.3] FN_PF     ||
    if !VerifyCLICalipers() {                                                                                        // | || [A.3] CAL_CHK   ||
        return errors.New("cli preflight failed: static caliper bounds drifted")                                     // | || [A.3] CAL_ERR   ||
    }                                                                                                                // | || [A.3] CAL_END   ||
    norm := NormalizeLaunchCfg(nil)                                                                                  // | || [A.3] CHK_NORM  ||
    over := LaunchCfg{Cap: CLIMaxCap + 1}                                                                            // | || [A.3] CHK_OVER  ||
    if ValidateLaunchCfg(&norm) != CLIStatusProceed ||                                                               // | || [A.3] CHK_VLC   ||
        ValidateLaunchCfg(&over) != CLIStatusRollback {                                                              // | || [A.3] CHK_VLC2  ||
        return errors.New("cli preflight failed: LaunchCfg bounds invariant drifted")                                // | || [A.3] ERR_VLC   ||
    }                                                                                                                // | || [A.3] END_VLC   ||
    return runner.PreflightRunner()                                                                                // ==| || [A.3] PF_RUN    ||
}                                                                                                                    // | || [A.3] PF_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Signal Triad, T4 Interlock & DAR_MAP | Z=0 EMERGENCE ]----------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Runs `CLITriadGate()` (Catch/Throw/Tripwire +1/0/-1/NULL) & maps `DAR_MAP 1..4` coordinates.        | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`CLIStatusHalt`) on preflight breach before Block 5 `main()` invokes `runner.Execute`.| || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Evaluates `PreflightCLI()` (HALT), `ValidateLaunchCfg()` (ROLLBACK), else explicit PROCEED / AWAIT. | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Quad-State Signal Triad Gate (`CLITriadGate`) ]---------------------------------------------------- | || [A.4.1] TRIAD_FN||
// CLITriadGate runs preflight tripwire and bounds checks before main invokes runner.Execute.                        // | || [A.4] DOC_TG    ||
func CLITriadGate(cfg *LaunchCfg) CLIStatusCode {                                                                    // | || [A.4] FN_TG     ||
    if PreflightCLI() != nil {                                                                                       // | || [A.4] GATE_WIRE ||
        return CLIStatusHalt                                                                                         // | || [A.4] RET_HALT  ||
    }                                                                                                                // | || [A.4] END_WIRE  ||
    explicit := cfg != nil && cfg.Cap != 0                                                                           // | || [A.4] CHK_EXP   ||
    norm := NormalizeLaunchCfg(cfg)                                                                                  // | || [A.4] DO_NORM   ||
    if ValidateLaunchCfg(&norm) != CLIStatusProceed {                                                                // | || [A.4] THROW_CHK ||
        return CLIStatusRollback                                                                                     // | || [A.4] RET_RBK   ||
    }                                                                                                                // | || [A.4] END_THW   ||
    if explicit {                                                                                                    // | || [A.4] CATCH_EXP ||
        return CLIStatusProceed                                                                                      // | || [A.4] RET_PRO   ||
    }                                                                                                                // | || [A.4] END_EXP   ||
    return CLIStatusAwait                                                                                          // ==| || [A.4] RET_AW    ||
}                                                                                                                    // | || [A.4] TG_END    ||
// || | ---[ A.4.2: DAR Fault-Localization Table (DAR_MAP 1..4) ]------------------------------------------------------ | || [A.4.2] DAR_MAP ||
// || | DAR_MAP 1: sec=A.1 -> target=cli_calipers | fix=restore O.3..O.4 Rev 5, bit/trit ladder & corridor pins         | || [A.4.2] DAR_1   ||
// || | DAR_MAP 2: sec=A.2 -> target=cli_bounds | fix=pass capacity inside [CLIFallbackMinCap ..= CLIMaxCap]            | || [A.4.2] DAR_2   ||
// || | DAR_MAP 3: sec=A.3 -> target=cli_preflight | fix=repair LaunchCfg normalizer or cascaded runner preflight       | || [A.4.2] DAR_3   ||
// || | DAR_MAP 4: sec=A.4 -> target=cli_triad | fix=verify CLITriadGate fails closed before main() executes            | || [A.4.2] DAR_4   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Proof Sheet Synthesis (Live VALID / SOUND -> AUDIT --> CLOSING) | Z=0 PROOF_SHEET ]------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes `A.1..A.4` CLI startup verdicts into a unified Block 4 Proof Sheet.                     | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Anchors Block 5 `PROOF_CARD` directly to audited calipers, cascaded preflight & Stage-4 E2E tests.  | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Records static section states and hands control cleanly across the Audit --> Closing airlock.       | || [A.5] DOC_HOW   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms the `omni` binary is healthy in milliseconds before running any build work.   : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Cascades `PreflightCLI()` -> `runner.PreflightRunner()` and validates `LaunchCfg`: || [A.6] INTERMED  ||
// ||   :   bounds cleanly under `go_audit.cmd` ahead of Block 5 `main()` and Stage-4 system binary verification.       : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Sandwich-Effect startup gate (`CGO_ENABLED=0`, `no_leak=true`) : || [A.6] ENGINE    ||
// ||   :   with 4x4 DAR coverage and explicit `DAR_MAP 1..4` localization pointers.                                    : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=go_audit.cmd | archetype=go_cmd_qa | verify=calipers | validate=go_test_race            : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ four_sections=true | self_audit=true | signal_triad=true | t4_tripwires=true | dar_cell=true : || [A.6] CONTR_2   ||
// ||   : @audit_contract+ non_destructive=true | no_leak=true | audience=tri | schema_tier=standard                    : || [A.6] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING        | [Z:+1] CLOSE    || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | C.1 Exec+Ready | C.2 Safe-Stop | C.3 Proof Card | C.4 Commit | C.5 Witness & 3rd Key   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX & Output Map (C.0 -> C.1..C.5 | AUDIT --> CLOSING) | Z=0 PORT ]--------------------------+ || [C.0] INDEX     ||
// || | - [C.1] [PLAY]     : `[EXEC] main()`, `IsCLIReady()` & `CLIStatus()` ("READY" / "UNAVAILABLE").                 | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT]  : 4 safe-stop T4 positions (`POS_1..POS_4`) & downstream Track 7 / CLI binary consumers.     | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]   : `PROOF_CARD` binding + canonical `CLIModuleID` identity constant.                          | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]   : Tri-Audience WHY, `@closing_contract` (`go_closing.cmd`) & 4 witness clauses.              | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS]  : Outward derived 3rd Scripture key (`Job 38:28`) sealed cleanly inside Sanctuary.           | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Binary Process Entrypoint & Readiness Handshake | Z=0 PLAY ]-----------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Runs `CLITriadGate` once before dispatching `runner.Execute` and exports `IsCLIReady`/`CLIStatus`.  | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures no binary execution starts when calipers, `LaunchCfg`, or `runner` preflight fail.          | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Exposes `main()` calling `os.Exit` plus non-destructive readiness helpers gated by `PreflightCLI`.  | || [C.1] DOC_HOW   ||
func main() {                                                                                                        // | || [C.1] FN_MAIN   ||
    cfg := LaunchCfg{Cap: CLIIdealCap, Args: os.Args[1:]}                                                            // | || [C.1] MK_CFG    ||
    st := CLITriadGate(&cfg)                                                                                         // | || [C.1] CHK_TRIAD ||
    if st != CLIStatusProceed && st != CLIStatusAwait {                                                              // | || [C.1] HALT_CHK  ||
        _, _ = fmt.Fprintf(os.Stderr, "OMNI [NULL:HALT] %v\n", ErrCLIHalt)                                           // | || [C.1] PRT_HLT   ||
        os.Exit(runner.ExitUsage)                                                                                    // | || [C.1] EX_HLT    ||
    }                                                                                                                // | || [C.1] END_HCHK  ||
    os.Exit(runner.Execute(cfg.Args, os.Stdout, os.Stderr))                                                          // | || [C.1] DO_EXIT   ||
}                                                                                                                    // | || [C.1] MAIN_END  ||
// IsCLIReady returns true when PreflightCLI() passes all startup checks.                                            // | || [C.1] DOC_RDY   ||
func IsCLIReady() bool {                                                                                             // | || [C.1] FN_RDY    ||
    return PreflightCLI() == nil                                                                                     // | || [C.1] RDY_RET   ||
}                                                                                                                    // | || [C.1] RDY_END   ||
// CLIStatus returns "READY" or "UNAVAILABLE" for CLI binary diagnostics.                                            // | || [C.1] DOC_STS   ||
func CLIStatus() string {                                                                                            // | || [C.1] FN_STS    ||
    if IsCLIReady() {                                                                                                // | || [C.1] STS_CHK   ||
        return "READY"                                                                                               // | || [C.1] STS_OK    ||
    }                                                                                                                // | || [C.1] STS_END   ||
    return "UNAVAILABLE"                                                                                             // | || [C.1] STS_BAD   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Quad-State T4 Safe-Stop Positions (+1 / 0 / -1 / NULL) | Z=0 T4_SWITCH ]---------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Defines the 4 T4 exit states and downstream consumers for `cmd/omni/main.go`.                       | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps POSIX exit codes (`0`/`1`/`2`) consistent across Makefiles, scripts & Stage-4 E2E tests.      | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Maps `+1`/`0` to `0`, `-1` to `1`, and `NULL` preflight/usage failures cleanly to `2`.              | || [C.2] DOC_HOW   ||
// || | - proceed  : +1:PROCEED  ( Static CLI binary clears preflight triad and finishes runner subcommand with 0 )     | || [C.2.1] POS_1   ||
// || | - await    : 0:AWAIT     ( Healthy dry-run or MIN-cap standby reporting help / usage safely with code 0 )       | || [C.2.1] POS_2   ||
// || | - rollback : -1:ROLLBACK ( Failing build/test/lint/seal/scaffold/audit gate exits cleanly with code 1 )         | || [C.2.1] POS_3   ||
// || | - halt     : NULL:HALT   ( Failed startup preflight tripwire or invalid flag exits cleanly with code 2 )        | || [C.2.1] POS_4   ||
// || | - batons   : target/release/omni | tests/system/system_test.go | internal/runner | Makefiles                    | ||[C.2.1] CONSUMERS||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card Binding & Module Identity Seal | Z=0 SEAL ]----------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 `PROOF_SHEET` to `PROOF_CARD` and publishes `CLIModuleID`.                            | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Provides deterministic provenance and module identity for Track 7 audits and E2E suites.            | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - References `A.5` proof verdict and exports constant dot-separated binary ID string.                 | || [C.3] DOC_HOW   ||
// || | PROOF_CARD: proof_sheet_ref=A.5 | verdict=+1:PROCEED | validity=VALID | soundness=SOUND | cgo=false | deps=0    | || [C.3] CARD      ||
// CLIModuleID publishes the canonical dot-separated binary identity matching @id.                                   // | || [C.3] DOC_ID    ||
const CLIModuleID string = "omnicode.track7.infra.omni.cli"                                                          // | || [C.3] SEAL_ID   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Tri-Audience WHY, Closing Contract & 4 Witness Clauses | Z=0 COMMIT ]-------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Locks closing commitment contract and all 4 T4 witness statements inside Block 5 Sanctuary.         | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Satisfies `closing.rs` 5/5 `+1:STANDARD` verification and binds outward behavior honestly.          | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Declares closing contract fields (`go_closing.cmd`) and `witness_proceed..witness_halt` clauses.    | || [C.4] DOC_HOW   ||
// ||   + - [ Tri-Audience WHY, @closing_contract & Witness Clauses | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - -+ || [C.4] Z=-1 BOX  ||
// ||   : For Everyday Builders: Launches `omni`, verifies startup checks automatically, and returns clean exit codes.  : || [C.4] HUMAN     ||
// ||   : For Intermediate Developers: Exposes `main()`, `IsCLIReady()`, `CLIStatus()` & `CLIModuleID` with 0 deps.     : || [C.4] INTERMED  ||
// ||   : For Systems Programmers & Consumers: Pins C.1 [EXEC] `main()` gated by `CLITriadGate` -> `runner.Execute`.    : || [C.4] ENGINE    ||
// ||   : @closing_contract class=go_closing.cmd | audience=tri | schema_tier=standard | archetype=go_closing           : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | t4_positions=4 | third_key=true | zero_deps=true   : || [C.4] CONTR_2   ||
// ||   : @closing_contract+ cgo=false | no_leak=true                                                                   : || [C.4] CONTR_3   ||
// ||   : witness_proceed: Static `omni` binary clears `CLITriadGate` and returns POSIX 0 on passing subcommands.       : || [C.4] WIT_PRO   ||
// ||   : witness_await: Dry-run, `--version`, and `help` routes return cleanly without mutating workspace files.       : || [C.4] WIT_AWT   ||
// ||   : witness_rollback: Failing build, test, lint, seal, or audit routes exit cleanly with code 1.                  : || [C.4] WIT_RBK   ||
// ||   : witness_halt: Failed startup preflight tripwire or invalid CLI flags exit cleanly with code 2.                : || [C.4] WIT_HLT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// || +---[ C.5: [WITNESS] Outward 3rd Key Witness (Derived from M.7) | Z=-1 SANCTUARY ]--------------------------------+ || [C.5] THIRD_KEY ||
// || | DOC: WHAT - Carries the ALGO-02 derived 3rd Scripture key anchoring outward stewardship to Block 1 M.7.         | || [C.5] DOC_WHAT  ||
// || | DOC: WHY  - Completes the triadic witness chain (`KJV=0 + WEB=+1 -> 3rd Key`) verified by `omnicheck seal`.     | || [C.5] DOC_WHY   ||
// || | DOC: HOW  - Populated deterministically by `omnicheck seal` from Block 1 M.7 witnesses.                         | || [C.5] DOC_HOW   ||
// ||   + - [ SCRIPTURE:THIRD:KEY | DERIVED FROM BLOCK 1 M.7 WITNESSES ] - - - - - - - - - - - - - - - - - - - - - - - -+ || [C.5] Z=-1 BOX  ||
// ||   : @scripture_third_key Job 38:28 (open:WEB) [C56.216[++---]]                                                    : || [C.5] THIRD_REF ||
// ||   :   "Does the rain have a father? Or who fathers the drops of dew?"                                             : || [C.5] THIRD_TXT ||
// ||   :   Triadic origin: [C5.94[0-000]] + [C5.110[00--+]] -> [C56.216[++---]]                                        : || [C.5] ANCHOR    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.5] END       ||
// +======================================================================================================================+===================+
