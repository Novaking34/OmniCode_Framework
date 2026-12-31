// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 7 `omni` Stage-4 System Suite    | [Z:+1] METADATA || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [REQ] M.0 INDEX ||
// || | - [M.1..M.3] [MIN/REQ] Identity & Lifecycle : Project, file, @id, @group, @layer, bounded @archetype & dates.   | || [M.0] ITEM_1    ||
// || | - [M.4..M.6] [MIN/REQ] Role, Chassis & Seams: System, role, maturity, 0-dep Go 1.26 Stage-4 system E2E bench.   | || [M.0] ITEM_2    ||
// || | - [M.7]      [MIN/REQ] Triadic V2 Seal      : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96.      | || [M.0] ITEM_3    ||
// || | - [M.8]      [STD]     Tri-Audience Purpose : Everyday Builders + Intermediate Devs + Senior/CPI-SI Agents.     | || [M.0] ITEM_4    ||
// || | - [M.9]      [STD]     @metadata_contract   : Block 1 handoff lock (`METADATA --> OPENING`) & schema tier.      | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | ---[ M.1.1: Project, File, Identity & Lifecycle Coordinates ([MIN/REQ]) ]-------------------------------------- | || [M.1.1] ID_LIFE ||
// || | - - [ Group M.1.1.a: Header Lineage & Bounded Go Identity Ontology ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.1.1.a   ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 7> : {Toolchain, Validation, Ops & Publishing}/infra/omni/tests/system/system_test.go     | || [M.1] FILE      ||
// || | @id            omnicode.track7.infra.omni.tests.system                                                          | || [M.2] ID        ||
// || | @group         track7.infra.omni                                                                                | || [M.2] GROUP     ||
// || | @layer         Track 7 Layer 3 - Clean Water Filter Stage 4 (End-to-End Compiled Binary Suite)                  | || [M.2] LAYER     ||
// || | @archetype     go_pkg | operational | std_only | zero_deps | cgo_disabled | tier_1_working                      | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ go_system_test_suite ] | Option A 143+1 LF = 144 B | Go 1.26                          | || [M.2] ONTOLOGY  ||
// || | - - [ Group M.1.1.b: Version, Coordinate & Provenance ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.b   ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-31                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-31                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Go Seams ([MIN/REQ]) ]-------------------------------------- | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Track 7 Autonomic Toolchain Conductor (`omni`)                                          | || [M.4] SYSTEM    ||
// || | @role          Compile Static `omni` Binary in TempDir and Verify Live CLI Subcommands & T4 POSIX Exit Codes    | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Stage-4 System E2E `-race` Test Suite)            | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Go 1.26 stdlib-only | testing | os/exec | race_clean                                 | || [M.5] PROFILE   ||
// || | @scale         O(1) single temp binary build + deterministic subprocess probes across read-only CLI verbs       | || [M.5] SCALE     ||
// || | @format        go_system_test_suite                                                                             | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-trit <=> Option A 143+1 LF = 144 B                                 | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=16 | IDEAL=64 | MAX=256                                                     | || [EXT] ENVELOPE  ||
// || | @tags          domain:tests class:go_metadata.pkg schema_tier:standard clean_water:system zero_deps:true        | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         in: cmd/omni + tests/common | out: temp `omni` binary E2E checks via `go test -race ./...`       | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; 4-level Sub->Group).     | || [M.6] INVAR 1   ||
// || |                2. Compiles strictly inside `t.TempDir()` with `CGO_ENABLED=0 GOPROXY=off`; 0 repo mutations.    | || [M.6] INVAR 2   ||
// || |                3. Stage 4 of Clean Water Filter verifying live CLI verbs (`0`/`1`/`2` T4 POSIX exit codes).     | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Romans 13:9                                                                                    : || [Z:-1] KJV (0)  ||
// ||   :   "For this, Thou shalt not commit adultery, Thou shalt not kill, Thou shalt not steal, Thou shalt not bear   : || [Z:-1] KJV_TXT  ||
// ||   :   false witness, Thou shalt not covet; and if there be any other commandment, it is briefly comprehended in   : || [Z:-1] KJV_TXT+ ||
// ||   :   this saying, namely, Thou shalt love thy neighbour as thyself." [C116.87[0--+-]]                            : || [Z:-1] KJV_TXT2 ||
// ||   : @scripture_web Matthew 13:35                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "that it might be fulfilled which was spoken through the prophet, saying, 'I will open my mouth in          : || [Z:-1] WEB_TXT  ||
// ||   :   parables; I will utter things hidden from the foundation of the world.'" [C97.11[--0-+]]                    : || [Z:-1] WEB_TXT+ ||
// ||   :   Coordinates: [C116.87[0--+-]] (Romans 13:9) | [C97.11[--0-+]] (Matthew 13:35) dual-witness anchor           : || [Z:-1] ANCHOR   ||
// ||   : @principle     Real compiled-binary system probes speak true witness without hiding behind mocked CLI layers. : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:31e2798893267bf0288b3121:8c25d06802a60de01f6bb3f88461b06588197824e118fdcb      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Builds the actual `omni` command in a temp folder and runs real commands like        : || [M.8] HUMAN     ||
// ||   :     `omni status`, `omni scaffold-list`, and `omni systemd-audit` to confirm the finished binary works live.  : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Compiles `./cmd/omni` offline with `CGO_ENABLED=0 GOPROXY=off`, then executes  : || [M.8] INTERMED  ||
// ||   :     read-only CLI verbs and adversarial bad-flag/unknown-command checks validating exact exit codes 0, 1 & 2. : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Clean Water Filter Stage-4 end-to-end verification bench proving full : || [M.8] ENGINE    ||
// ||   :     binary closure (`main -> CLITriadGate -> runner -> Track 7 tools`) under `go test -count=1 -race ./...`.  : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=go_metadata.pkg | modules=10 | tags=24 | seal=V2 | zero_deps=true | no_leak=true : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, Stage-4 system E2E bench & ALGO-02 witness locked; yielding Static Hemisphere X to Block 2.         : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Stage-4 System E2E Bench Intake   | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Pkg/Imports | O.2 Status/Pins | O.3 Corridor | O.4 Types | O.5 Model | O.6 Gate || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Stage-4 System E2E Bench Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]--------+ || [REQ] O.0 INDEX ||
// || | - [class]  go_opening.pkg : Zero-dep Go 1.26 Stage-4 Clean Water Filter end-to-end compiled binary test suite.  | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Package & Imports : `package system_test` + stdlib (`os/exec`, `testing`) + `tests/common`.| || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Status & Rev Pins : Quad-state `SysStatus` (-2..+1), Rev 5 & bit/trit ladder constants.    | || [O.0] ITEM_2    ||
// || | - [O.3]    [STD]     Elastic Corridor  : MIN=16 / IDEAL=64 / MAX=256 bounds for Block 4 triad verification.     | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     E2E Result Type   : `ExecOutcome` capturing subprocess exit code, stdout & stderr.         | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience/Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.      | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Package Identity & Pure Go Stdlib Imports | Z=0 THRESHOLD ]--------------------------------------------+ || [O.1] IMPORTS   ||
// || | DOC: WHAT - Declares `package system_test` importing stdlib `os/exec`, `bytes`, `testing`, `runner` & `common`. | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Compiles a real static `omni` binary in `t.TempDir()` and verifies live CLI invocations end-to-end. | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Uses `CGO_ENABLED=0 GOPROXY=off go build` strictly into temp dirs with zero repo mutations.         | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: External Test Package & Import Block ([MIN/REQ]) ]------------------------------------------------- | || [O.1.1] IMPORTS ||
// Package system_test runs Stage-4 Clean Water Filter end-to-end compiled `omni` CLI checks.                        // | || [O.1] DOC_PKG   ||
package system_test                                                                                                  // | || [O.1] PKG_DECL  ||
import (                                                                                                             // | || [O.1] IMP_OPEN  ||
    "bytes"                                                                                                          // | || [O.1] STD_BYT   ||
    "errors"                                                                                                         // | || [O.1] STD_ERR   ||
    "os"                                                                                                             // | || [O.1] STD_OS    ||
    "os/exec"                                                                                                        // | || [O.1] STD_EXEC  ||
    "path/filepath"                                                                                                  // | || [O.1] STD_PATH  ||
    "strings"                                                                                                        // | || [O.1] STD_STR   ||
    "testing"                                                                                                        // | || [O.1] STD_TST   ||
    "omnicode/track7/infra/omni/internal/runner"                                                                     // | || [O.1] INT_RUN   ||
    "omnicode/track7/infra/omni/tests/common"                                                                        // | || [O.1] TST_CMN   ||
)                                                                                                                    // | || [O.1] IMP_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Quad-State Status Sentinels & Immutable Geometry Pins | Z=0 PINS ]-------------------------------------+ || [REQ] O.2 PINS  ||
// || | DOC: WHAT - Locks Quad-State `SysStatus` (-2..+1), Rev 5 ABI pin & 16..64-bit <=> 8..32-trit constants.         | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Gives Block 4 `verifySysBenchCalipers()` exact compile-time anchors for Stage-4 integrity.          | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Declares exported constants matching sibling `tests/functional` and `tests/integrated` suites.      | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Quad-State Status Enum & Geometry Pins ([MIN/REQ]) ]----------------------------------------------- | || [O.2.1] PINS    ||
// SysStatus models T4 bench verdicts across Stage-4 end-to-end binary verification checks.                          // | || [O.2] DOC_SS    ||
type SysStatus int8                                                                                                  // | || [O.2] TYPE_SS   ||
const (                                                                                                              // | || [O.2] ST_BEG    ||
    SysHalt     SysStatus = -2                                                                                       // | || [O.2] HALT      ||
    SysRollback SysStatus = -1                                                                                       // | || [O.2] ROLLBACK  ||
    SysAwait    SysStatus = 0                                                                                        // | || [O.2] AWAIT     ||
    SysProceed  SysStatus = 1                                                                                        // | || [O.2] PROCEED   ||
)                                                                                                                    // | || [O.2] ST_END    ||
const (                                                                                                              // | || [O.2] P_BEG     ||
    SysInterfaceRev uint32 = 5                                                                                       // | || [O.2] REV5      ||
    SysWordMinBits  uint32 = 16                                                                                      // | || [O.2] BITS_MIN  ||
    SysWordMaxBits  uint32 = 64                                                                                      // | || [O.2] BITS_MAX  ||
    SysTritMinLanes uint32 = 8                                                                                       // | || [O.2] TRIT_MIN  ||
    SysTritMaxLanes uint32 = 32                                                                                      // | || [O.2] TRIT_MAX  ||
)                                                                                                                    // | || [O.2] P_END     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Elastic Fallback Corridor (MIN / IDEAL / MAX) | Z=0 ENVELOPE ]-----------------------------------------+ || [O.3] ENVELOPE  ||
// || | DOC: WHAT - Declares MIN=16, IDEAL=64, MAX=256 & buffer corridor bounds for Block 4 triad verification.         | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Stage-4 system bench bounds uniform across every sibling `infra/omni` Go package.             | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Sets immutable `uint32` corridor pins verified by Block 4 calipers ahead of live binary runs.       | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Elastic Capacity Corridor Constants ([STD]) ]------------------------------------------------------ | || [O.3.1] CORRIDOR||
const (                                                                                                              // | || [O.3] E_BEG     ||
    SysFallbackMinCap uint32 = 16                                                                                    // | || [O.3] MIN=16    ||
    SysIdealCap       uint32 = 64                                                                                    // | || [O.3] IDEAL=64  ||
    SysMaxCap         uint32 = 256                                                                                   // | || [O.3] MAX=256   ||
    SysBufferCap      uint32 = 64                                                                                    // | || [O.3] BUF=64    ||
)                                                                                                                    // | || [O.3] E_END     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Subprocess End-to-End Outcome Struct | Z=0 TYPES ]-----------------------------------------------------+ || [O.4] TYPES     ||
// || | DOC: WHAT - Defines `ExecOutcome` capturing POSIX exit code, stdout, and stderr from a compiled `omni` process. | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Lets Block 4 verify real exit codes `0`, `1`, and `2` cleanly without brittle shell parsing.        | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Populated by Block 3 `runCompiledOmni()` helper using `os/exec` and `exec.ExitError`.               | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: ExecOutcome Value Record ([STD]) ]----------------------------------------------------------------- | || [O.4.1] TYPES   ||
// ExecOutcome records exit code and buffered output from invoking the compiled `omni` binary.                       // | || [O.4] DOC_EO    ||
type ExecOutcome struct {                                                                                            // | || [O.4] TYPE_EO   ||
    Code   int                                                                                                       // | || [O.4] EO_CODE   ||
    Stdout string                                                                                                    // | || [O.4] EO_OUT    ||
    Stderr string                                                                                                    // | || [O.4] EO_ERR    ||
}                                                                                                                    // | || [O.4] EO_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Prepares Stage-4 checks that build and run the real `omni` command in a temp folder.   : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Locks `package system_test` imports and `ExecOutcome` cleanly in Block 2 so      : || [O.5] INTERMED  ||
// ||   :   Block 3 compiles static `./cmd/omni` offline and Block 4 validates live read-only commands & exit codes.    : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Clean Water Filter Stage-4 intake proving end-to-end binary    : || [O.5] ENGINE    ||
// ||   :   closure (`main -> CLITriadGate -> runner`) under `go test -count=1 -race ./...`.                            : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=go_opening.pkg | archetype=operational | wx_safe=true | zero_deps=true | cgo=false      : || [O.6] POSTURE   ||
// ||   : @intake_posture+ python=false | width_ceiling=143 | record_bytes=144 | no_leak=true | audience=tri            : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ schema_tier=standard | subsections=4                                                         : || [O.6] POSTURE2  ||
// ||   : Equilibrium Confirmed: Stage-4 system imports, corridor pins & `ExecOutcome` locked upfront at intake t = 0.  : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Stage-4 Binary Build & Exec Helpers       | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org | [B.1] Static Binary Builder | [B.2] Subprocess Runner | [B.3] Tri-Audience WHY & Gate     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart & Structural Flow (B.0 -> B.1..B.3 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]---------+ || [B.0] ORG CHART ||
// || | - [class] go_body.pkg : Zero-dep Stage-4 static `omni` compiler & subprocess outcome capture helpers.           | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Static Builder   : `buildStaticOmniBinary()` compiling `./cmd/omni` into `t.TempDir()`.      | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Exec Capture     : `runCompiledOmni()` running live CLI args and capturing exit code 0/1/2.  | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   WHY & Contract   : Tri-Audience Stage-4 helper notes + `@body_contract` yielding to Block 4. | || [B.0] ITEM_3    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Offline Static `omni` Binary Builder (`t.TempDir()`) | Z=0 BUILD ]----------------------------+ || [B.1] BUILD     ||
// || | DOC: WHAT - Compiles `./cmd/omni` with `CGO_ENABLED=0 GOPROXY=off` into a disposable `t.TempDir()` binary.      | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Tests the real compiled CLI executable end-to-end without overwriting `omnicode/target/release`.    | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Resolves `infra/omni` via `common.DiscoverLiveWorkspace(t)` and runs `go build -trimpath`.          | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Disposable Offline Binary Compiler ([MIN/REQ]) ]--------------------------------------------------- | || [B.1.1] BLD_FN  ||
func buildStaticOmniBinary(t *testing.T) (string, string) {                                                          // | || [B.1] FN_BSO    ||
    t.Helper()                                                                                                       // | || [B.1] HLP_BSO   ||
    wsRoot, modDir := common.DiscoverLiveWorkspace(t)                                                                // | || [B.1] FIND_WS   ||
    binPath := filepath.Join(t.TempDir(), "omni_e2e")                                                                // | || [B.1] BIN_PTH   ||
    cmd := exec.Command("go", "build", "-trimpath", "-o", binPath, "./cmd/omni")                                     // | || [B.1] MK_CMD    ||
    cmd.Dir = modDir                                                                                                 // | || [B.1] SET_DIR   ||
    cmd.Env = append(os.Environ(), "CGO_ENABLED=0", "GOPROXY=off")                                                   // | || [B.1] SET_ENV   ||
    var out bytes.Buffer                                                                                             // | || [B.1] MK_BUF    ||
    cmd.Stdout = &out                                                                                                // | || [B.1] SET_OUT   ||
    cmd.Stderr = &out                                                                                                // | || [B.1] SET_ERR   ||
    if err := cmd.Run(); err != nil {                                                                                // | || [B.1] DO_BLD    ||
        t.Fatalf("static go build ./cmd/omni failed: %v\n%s", err, out.String())                                     // | || [B.1] FAT_BLD   ||
    }                                                                                                                // | || [B.1] END_BLD   ||
    return binPath, wsRoot                                                                                           // | || [B.1] RET_BIN   ||
}                                                                                                                    // | || [B.1] END_BSO   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Live Compiled Subprocess Outcome Capture | Z=0 EXEC ]---------------------------------------+ || [B.2] EXEC      ||
// || | DOC: WHAT - Runs the compiled `omni` binary in `workDir` with optional env overrides and returns `ExecOutcome`. | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Extracts exact POSIX exit codes (`0`/`1`/`2`) from `exec.ExitError` without failing prematurely.    | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Captures separate `bytes.Buffer` stdout/stderr streams and decodes `ExitError.ExitCode()` cleanly.  | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Subprocess Outcome Capture Runner ([MIN/REQ]) ]---------------------------------------------------- | || [B.2.1] RUN_FN  ||
func runCompiledOmni(                                                                                                // | || [B.2] FN_RCO    ||
    t *testing.T, binPath, workDir string, extraEnv []string, args ...string,                                        // | || [B.2] RCO_ARG   ||
) ExecOutcome {                                                                                                      // | || [B.2] RCO_RET   ||
    t.Helper()                                                                                                       // | || [B.2] HLP_RCO   ||
    cmd := exec.Command(binPath, args...)                                                                            // | || [B.2] MK_CMD    ||
    cmd.Dir = workDir                                                                                                // | || [B.2] SET_DIR   ||
    cmd.Env = append(os.Environ(), extraEnv...)                                                                      // | || [B.2] SET_ENV   ||
    var outBuf, errBuf bytes.Buffer                                                                                  // | || [B.2] MK_BUFS   ||
    cmd.Stdout = &outBuf                                                                                             // | || [B.2] SET_OUT   ||
    cmd.Stderr = &errBuf                                                                                             // | || [B.2] SET_ERR   ||
    err := cmd.Run()                                                                                                 // | || [B.2] DO_RUN    ||
    code := 0                                                                                                        // | || [B.2] DEF_CD    ||
    if err != nil {                                                                                                  // | || [B.2] IF_ERR    ||
        var exitErr *exec.ExitError                                                                                  // | || [B.2] EX_VAR    ||
        if errors.As(err, &exitErr) {                                                                                // | || [B.2] AS_EX     ||
            code = exitErr.ExitCode()                                                                                // | || [B.2] SET_CD    ||
        } else {                                                                                                     // | || [B.2] ELSE_EX   ||
            t.Fatalf("exec %s %v failed unexpectedly: %v", binPath, args, err)                                       // | || [B.2] FAT_EX    ||
        }                                                                                                            // | || [B.2] END_EX    ||
    }                                                                                                                // | || [B.2] END_ERR   ||
    return ExecOutcome{Code: code, Stdout: outBuf.String(), Stderr: errBuf.String()}                                 // | || [B.2] RET_EO    ||
}                                                                                                                    // | || [B.2] END_RCO   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// ||   + - [ B.3: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.3] Z=-1 BOX  ||
// ||   : For Everyday Builders: Compiles a throwaway `omni` binary in a temp dir so end-to-end checks stay spotless.   : || [B.3] HUMAN     ||
// ||   : For Intermediate Developers: Isolates static `CGO_ENABLED=0 GOPROXY=off` binary compilation and `ExitError`   : || [B.3] INTERMED  ||
// ||   :   exit-code decoding in Block 3 so Block 4 verifies live CLI commands and T4 exit codes (`0`/`1`/`2`) cleanly.: || [B.3] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep `go_body.pkg` E2E harness yielding cleanly to Block 4 QA.      : || [B.3] ENGINE    ||
// ||   : @body_contract class=go_body.pkg | archetype=operational | cgo=false | zero_deps=true | no_leak=true          : || [B.3] CONTRACT  ||
// ||   : @body_contract+ audience=tri | schema_tier=standard | subsections=2                                           : || [B.3] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.3] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Stage-4 System E2E Bench | [Z:+1] AUDIT  || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | A.1 Always | A.2 Never | A.3 Assert | A.4 Emerge+DAR | A.5 Proof | A.6 WHY             || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Stage-4 System E2E Bench (class=go_audit.pkg | A.0->A.1..A.6) | Z=0 BENCH ]-----------------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Always Pass  : `TestSysSec1AlwaysPassCompiledBinaryStatusAndEnv` (version/help/status/env).  | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] Never Fail   : `TestSysSec2NeverFailCompiledExitCodes1And2` (POSIX exit codes 1 & 2).        | || [A.0] ITEM_2    ||
// || | - [A.3] [ASSERT]   Invariants   : `TestSysSec3InvariantsCompiledDryRunsAndAudits` (live systemd/yaml/modelfile).| || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   Live Scaffold: `TestSysSec4EmergenceCompiledScaffoldAndReadOnlyLive` + `DAR_MAP 1..4`.       | || [A.0] ITEM_4    ||
// || | - [A.5] [PROOF]    Proof Sheet  : Synthesized VALID / SOUND proof record handed across Audit --> Closing.       | || [A.0] ITEM_5    ||
// || | - [A.6] [WHY]      Contract     : Tri-Audience WHY & `@audit_contract` (`class=go_audit.pkg`, `no_leak=true`).  | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compiled Static Binary Status & Env) | Z=0 ALWAYS_PASS ]-------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Compiles static `omni_e2e` and checks `--version`, `help`, `status` & `env` exit cleanly (`0`).     | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Verifies the real compiled CLI executable (`cmd/omni/main.go`) works end-to-end as a standalone bin.| || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Builds `omni_e2e` in `t.TempDir()` via `buildStaticOmniBinary` and inspects captured stdout/code.   | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Caliper Verifier & Section 1 Compiled Binary Smoke Test ]------------------------------------------ | || [A.1.1] SEC1    ||
func verifySysBenchCalipers() bool {                                                                                 // | || [A.1] FN_CAL    ||
    return SysInterfaceRev == 5 &&                                                                                   // | || [A.1] REV_PIN   ||
        (SysWordMinBits/2) == SysTritMinLanes &&                                                                     // | || [A.1] LAD_MIN   ||
        (SysTritMaxLanes*2) == SysWordMaxBits &&                                                                     // | || [A.1] LAD_MAX   ||
        SysFallbackMinCap > 0 && SysFallbackMinCap <= SysIdealCap &&                                                 // | || [A.1] ENV_LO    ||
        SysIdealCap <= SysMaxCap && SysBufferCap >= SysFallbackMinCap &&                                             // | || [A.1] ENV_HI    ||
        SysBufferCap <= SysMaxCap                                                                                  // ==| || [A.1] CORR_PIN  ||
}                                                                                                                    // | || [A.1] CAL_END   ||
// PreflightSysBench checks calipers & common fixture triad (Catch/Throw/Tripwire gate).                             // | || [A.1] DOC_PF    ||
func PreflightSysBench() bool {                                                                                      // | || [A.1] FN_PF     ||
    return verifySysBenchCalipers() &&                                                                               // | || [A.1] PF_1      ||
        common.CommonTriadGate(common.CommonIdealCap) == common.FixtureProceed                                       // | || [A.1] PF_2      ||
}                                                                                                                    // | || [A.1] END_PF    ||
// TestSysSec1AlwaysPassCompiledBinaryStatusAndEnv builds omni_e2e and verifies core verbs.                          // | || [A.1] DOC_T1    ||
func TestSysSec1AlwaysPassCompiledBinaryStatusAndEnv(t *testing.T) {                                                 // | || [A.1] FN_T1     ||
    if !PreflightSysBench() {                                                                                        // | || [A.1] CHK_CAL   ||
        t.Fatal("system bench preflight failed")                                                                     // | || [A.1] FAT_CAL   ||
    }                                                                                                                // | || [A.1] END_CAL   ||
    bin, wsRoot := buildStaticOmniBinary(t)                                                                          // | || [A.1] BLD_BIN   ||
    ver := runCompiledOmni(t, bin, wsRoot, nil, "--version")                                                         // | || [A.1] RUN_VER   ||
    if ver.Code != runner.ExitProceed || !strings.Contains(ver.Stdout, "omni v0.2.0-dev") {                          // | || [A.1] CHK_VER   ||
        t.Fatalf("--version bad: code=%d out=%s err=%s", ver.Code, ver.Stdout, ver.Stderr)                           // | || [A.1] FAT_VER   ||
    }                                                                                                                // | || [A.1] END_VER   ||
    hlp := runCompiledOmni(t, bin, wsRoot, nil, "help")                                                              // | || [A.1] RUN_HLP   ||
    if hlp.Code != runner.ExitProceed || !strings.Contains(hlp.Stdout, "scaffold-list") ||                           // | || [A.1] CHK_HL1   ||
        !strings.Contains(hlp.Stdout, "era-status") {                                                                // | || [A.1] CHK_HL2   ||
        t.Fatalf("help missing new verbs: code=%d out=%s", hlp.Code, hlp.Stdout)                                     // | || [A.1] FAT_HLP   ||
    }                                                                                                                // | || [A.1] END_HLP   ||
    sts := runCompiledOmni(t, bin, wsRoot, nil, "status")                                                            // | || [A.1] RUN_STS   ||
    if sts.Code != runner.ExitProceed || !strings.Contains(sts.Stdout, "[+1:PROCEED]") {                             // | || [A.1] CHK_STS   ||
        t.Fatalf("status bad: code=%d out=%s err=%s", sts.Code, sts.Stdout, sts.Stderr)                              // | || [A.1] FAT_STS   ||
    }                                                                                                                // | || [A.1] END_STS   ||
    envArgs := []string{"GEMINI_API_KEY=synth_never_echo_9911"}                                                      // | || [A.1] ENV_ARG   ||
    envOut := runCompiledOmni(t, bin, wsRoot, envArgs, "env")                                                        // | || [A.1] RUN_ENV   ||
    if envOut.Code != runner.ExitProceed || !strings.Contains(envOut.Stdout, "OMNISCAFFOLD_BIN=") ||                 // | || [A.1] CHK_EN1   ||
        strings.Contains(envOut.Stdout, "synth_never_echo_9911") {                                                   // | || [A.1] CHK_EN2   ||
        t.Fatalf("env bad or leaked secret: code=%d out=%s", envOut.Code, envOut.Stdout)                             // | || [A.1] FAT_ENV   ||
    }                                                                                                                // | || [A.1] END_ENV   ||
}                                                                                                                    // | || [A.1] END_T1    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Compiled Binary POSIX Exit Codes 1 & 2) | Z=0 NEVER_FAIL ]----------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies compiled `omni_e2e` exits `2` (`ExitUsage`) on bad flags/verbs and `1` (`ExitRollback`).   | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees POSIX scripts and Makefiles can rely on exact `0` / `1` / `2` process exit semantics.    | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Runs compiled binary against unknown flag, unknown verb, and invalid target outside dry-run.        | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Compiled Exit Code 1 (Rollback) & 2 (Usage) Verification ]----------------------------------------- | || [A.2.1] SEC2    ||
// TestSysSec2NeverFailCompiledExitCodes1And2 verifies POSIX exit codes 1 & 2 end-to-end.                            // | || [A.2] DOC_T2    ||
func TestSysSec2NeverFailCompiledExitCodes1And2(t *testing.T) {                                                      // | || [A.2] FN_T2     ||
    bin, wsRoot := buildStaticOmniBinary(t)                                                                          // | || [A.2] BLD_BIN   ||
    badFlag := runCompiledOmni(t, bin, wsRoot, nil, "--no-such-flag")                                                // | || [A.2] RUN_BF    ||
    if badFlag.Code != runner.ExitUsage {                                                                            // | || [A.2] CHK_BF    ||
        t.Fatalf("bad flag expected ExitUsage(%d), got %d", runner.ExitUsage, badFlag.Code)                          // | || [A.2] FAT_BF    ||
    }                                                                                                                // | || [A.2] END_BF    ||
    unkCmd := runCompiledOmni(t, bin, wsRoot, nil, "definitely-not-a-verb")                                          // | || [A.2] RUN_UV    ||
    if unkCmd.Code != runner.ExitUsage {                                                                             // | || [A.2] CHK_UV    ||
        t.Fatalf("unknown verb expected ExitUsage(%d), got %d", runner.ExitUsage, unkCmd.Code)                       // | || [A.2] FAT_UV    ||
    }                                                                                                                // | || [A.2] END_UV    ||
    badSub := runCompiledOmni(t, bin, wsRoot, nil, "wifi-guard", "invalid-action")                                   // | || [A.2] RUN_BS    ||
    if badSub.Code != runner.ExitRollback || !strings.Contains(badSub.Stderr, "[-1:ROLLBACK]") {                     // | || [A.2] CHK_BS    ||
        t.Fatalf("bad wifi-guard action expected ExitRollback(%d), got %d err=%s",                                   // | || [A.2] FAT_BS1   ||
            runner.ExitRollback, badSub.Code, badSub.Stderr)                                                         // | || [A.2] FAT_BS2   ||
    }                                                                                                                // | || [A.2] END_BS    ||
    noWs := runCompiledOmni(t, bin, t.TempDir(), nil, "status")                                                      // | || [A.2] RUN_NWS   ||
    if noWs.Code != runner.ExitRollback {                                                                            // | || [A.2] CHK_NWS   ||
        t.Fatalf("missing workspace want %d, got %d", runner.ExitRollback, noWs.Code)                                // | || [A.2] FAT_NWS   ||
    }                                                                                                                // | || [A.2] END_NWS   ||
}                                                                                                                    // | || [A.2] END_T2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Invariants (Compiled Live Read-Only Audits) | Z=0 ASSERTIONS ]--------------------+ || [A.3] ASSERT    ||
// || | DOC: WHAT - Runs compiled `omni_e2e` live read-only `systemd-audit`, `yaml-audit` & `modelfile-audit` checks.   | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Confirms real `omnicheck` invocations routed through `omni` exit `0` against live Track 7 assets.   | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Executes read-only audit verbs against the live repository and checks exit `0` + dry-run ops plans. | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Live Read-Only Systemd, YAML & Modelfile Audit Invariants ]---------------------------------------- | || [A.3.1] SEC3    ||
// TestSysSec3InvariantsCompiledDryRunsAndAudits runs live read-only audits through omni_e2e.                        // | || [A.3] DOC_T3    ||
func TestSysSec3InvariantsCompiledDryRunsAndAudits(t *testing.T) {                                                   // | || [A.3] FN_T3     ||
    bin, wsRoot := buildStaticOmniBinary(t)                                                                          // | || [A.3] BLD_BIN   ||
    for _, verb := range []string{"systemd-audit", "yaml-audit", "modelfile-audit"} {                                // | || [A.3] LP_AUD    ||
        res := runCompiledOmni(t, bin, wsRoot, nil, verb)                                                            // | || [A.3] RUN_AUD   ||
        if res.Code != runner.ExitProceed {                                                                          // | || [A.3] CHK_AUD   ||
            t.Fatalf("live %s failed: code=%d err=%s", verb, res.Code, res.Stderr)                                   // | || [A.3] FAT_AUD   ||
        }                                                                                                            // | || [A.3] END_AUD   ||
    }                                                                                                                // | || [A.3] END_LP    ||
    for _, args := range [][]string{                                                                                 // | || [A.3] LP_DR     ||
        {"--dry-run", "wifi-status"}, {"--dry-run", "era-status"},                                                   // | || [A.3] DR_C1     ||
        {"--dry-run", "era-doctor"}, {"--dry-run", "era-tui", "--status"},                                           // | || [A.3] DR_C2     ||
    } {                                                                                                              // | || [A.3] DR_OPEN   ||
        res := runCompiledOmni(t, bin, wsRoot, nil, args...)                                                         // | || [A.3] RUN_DR    ||
        if res.Code != runner.ExitProceed || !strings.Contains(res.Stdout, "[DRY-RUN]") {                            // | || [A.3] CHK_DR    ||
            t.Fatalf("compiled %v bad: code=%d err=%s", args, res.Code, res.Stderr)                                  // | || [A.3] FAT_DR    ||
        }                                                                                                            // | || [A.3] END_DR    ||
    }                                                                                                                // | || [A.3] END_LDR   ||
}                                                                                                                    // | || [A.3] END_T3    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Live `omniscaffold` Conduits, Signal Triad & DAR_MAP | Z=0 EMERGENCE ]------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Runs live `omniscaffold` verbs (Catch/Throw/Tripwire +1/0/-1/NULL) via compiled `omni_e2e`.         | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Proves the Track 7 Go conductor and sibling Rust `omniscaffold` binary interlock cleanly live.      | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Executes `scaffold-list`, `scaffold list --json`, and `scaffold-audit` with zero repo mutation.     | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Live End-to-End `omniscaffold` Interlock Test ]---------------------------------------------------- | || [A.4.1] SEC4    ||
// TestSysSec4EmergenceCompiledScaffoldAndReadOnlyLive proves live omni -> omniscaffold runs.                        // | || [A.4] DOC_T4    ||
func TestSysSec4EmergenceCompiledScaffoldAndReadOnlyLive(t *testing.T) {                                             // | || [A.4] FN_T4     ||
    bin, wsRoot := buildStaticOmniBinary(t)                                                                          // | || [A.4] BLD_BIN   ||
    lst := runCompiledOmni(t, bin, wsRoot, nil, "scaffold-list")                                                     // | || [A.4] RUN_LST   ||
    if lst.Code != runner.ExitProceed || !strings.Contains(lst.Stdout, "profiles=43") {                              // | || [A.4] CHK_LST   ||
        t.Fatalf("live scaffold-list failed: code=%d err=%s", lst.Code, lst.Stderr)                                  // | || [A.4] FAT_LST   ||
    }                                                                                                                // | || [A.4] END_LST   ||
    jsnArgs := []string{"scaffold", "list", "--family", "go", "--json"}                                              // | || [A.4] JSN_ARGS  ||
    jsn := runCompiledOmni(t, bin, wsRoot, nil, jsnArgs...)                                                          // | || [A.4] RUN_JSN   ||
    if jsn.Code != runner.ExitProceed || !strings.Contains(jsn.Stdout, "\"go.cmd\"") {                               // | || [A.4] CHK_JSN   ||
        t.Fatalf("live scaffold --json failed: code=%d err=%s", jsn.Code, jsn.Stderr)                                // | || [A.4] FAT_JSN   ||
    }                                                                                                                // | || [A.4] END_JSN   ||
    aud := runCompiledOmni(t, bin, wsRoot, nil, "scaffold-audit")                                                    // | || [A.4] RUN_AUD   ||
    if aud.Code != runner.ExitProceed {                                                                              // | || [A.4] CHK_AUD   ||
        t.Fatalf("live scaffold-audit failed: code=%d err=%s", aud.Code, aud.Stderr)                                 // | || [A.4] FAT_AUD   ||
    }                                                                                                                // | || [A.4] END_AUD   ||
}                                                                                                                    // | || [A.4] END_T4    ||
// || | ---[ A.4.2: DAR Fault-Localization Table (DAR_MAP 1..4) ]------------------------------------------------------ | || [A.4.2] DAR_MAP ||
// || | DAR_MAP 1: sec=A.1 -> target=compiled_core | fix=verify cmd/omni/main.go & runner status/env/version output     | || [A.4.2] DAR_1   ||
// || | DAR_MAP 2: sec=A.2 -> target=posix_exits | fix=verify ExitUsage (2) & ExitRollback (1) mapping in ExecuteFrom   | || [A.4.2] DAR_2   ||
// || | DAR_MAP 3: sec=A.3 -> target=live_audits | fix=verify systemd-audit, yaml-audit & modelfile-audit target paths  | || [A.4.2] DAR_3   ||
// || | DAR_MAP 4: sec=A.4 -> target=live_scaffold | fix=verify omniscaffold binary & scaffold/scaffold-audit routing   | || [A.4.2] DAR_4   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Proof Sheet Synthesis (Live VALID / SOUND -> AUDIT --> CLOSING) | Z=0 PROOF_SHEET ]------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes `A.1..A.4` Stage-4 compiled binary E2E tests into one unified Block 4 Proof Sheet.      | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Anchors Block 5 `PROOF_CARD` directly to audited live binary execution, exits & `omniscaffold`.     | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Records static section states and hands control cleanly across the Audit --> Closing airlock.       | || [A.5] DOC_HOW   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Builds and runs the real `omni` executable to confirm commands behave cleanly live.    : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Verifies static `CGO_ENABLED=0` binary execution across `--version`, `status`,   : || [A.6] INTERMED  ||
// ||   :   `env`, exit codes `1`/`2`, `systemd/yaml/modelfile` audits & live `omniscaffold` verbs under `-race`.       : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Clean Water Filter Stage-4 E2E bench (`go_audit.pkg`, no leak) : || [A.6] ENGINE    ||
// ||   :   with 4-Section coverage and explicit `DAR_MAP 1..4` fault localization pointers.                            : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]     : Readiness probes `IsSysBenchReady()` & `SysBenchStatus()` ("READY" / "UNAVAILABLE").       | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT]  : 4 safe-stop T4 positions (`POS_1..POS_4`) & downstream Track 7 release binary gates.       | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]   : `PROOF_CARD` binding + canonical `SysBenchModuleID` identity constant.                     | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]   : Tri-Audience WHY, `@closing_contract` (`go_closing.pkg`) & 4 witness clauses.              | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS]  : Outward derived 3rd Scripture key (`PENDING_MINT` until ALGO-02 mint).                     | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] Epilogue Readiness Probe & Status Handshake | Z=0 PLAY ]----------------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Publishes `IsSysBenchReady()` and `SysBenchStatus()` gated by calipers & `common.IsCommonReady`.    | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Stage-4 end-to-end compiled binary bench readiness before compiling `omni_e2e`.            | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluates `verifySysBenchCalipers()` && `common.IsCommonReady()` cleanly.                           | || [C.1] DOC_HOW   ||
// IsSysBenchReady returns true when Stage-4 bench calipers and common fixtures clear.                               // | || [C.1] DOC_RDY   ||
func IsSysBenchReady() bool {                                                                                        // | || [C.1] FN_RDY    ||
    return verifySysBenchCalipers() && common.IsCommonReady()                                                        // | || [C.1] RET_RDY   ||
}                                                                                                                    // | || [C.1] END_RDY   ||
// SysBenchStatus returns "READY" or "UNAVAILABLE" for Stage-4 system E2E suite diagnostics.                         // | || [C.1] DOC_STS   ||
func SysBenchStatus() string {                                                                                       // | || [C.1] FN_STS    ||
    if IsSysBenchReady() {                                                                                           // | || [C.1] IF_RDY    ||
        return "READY"                                                                                               // | || [C.1] RET_OK    ||
    }                                                                                                                // | || [C.1] END_IF    ||
    return "UNAVAILABLE"                                                                                             // | || [C.1] RET_BAD   ||
}                                                                                                                    // | || [C.1] END_STS   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Quad-State T4 Safe-Stop Positions (+1 / 0 / -1 / NULL) | Z=0 T4_SWITCH ]---------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Defines the 4 T4 exit states and downstream consumers for `tests/system/system_test.go`.            | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Stage-4 E2E verdicts unambiguous across real binary runs, POSIX exit codes & `omniscaffold`.  | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Maps `+1`, `0`, `-1`, and `NULL` cleanly to `go test -count=1 -race ./...` pass/fail posture.       | || [C.2] DOC_HOW   ||
// || | - proceed  : +1:PROCEED  ( Compiled static `omni_e2e` passes core, exit 1/2, live audits & `omniscaffold` ok )  | || [C.2.1] POS_1   ||
// || | - await    : 0:AWAIT     ( Read-only audits and dry-run plans leave repository trees untouched cleanly )        | || [C.2.1] POS_2   ||
// || | - rollback : -1:ROLLBACK ( Failing static build, exit-code drift, or live audit failure halts release ship )    | || [C.2.1] POS_3   ||
// || | - halt     : NULL:HALT   ( Broken system bench calipers or `tests/common` failure locks gate closed )           | || [C.2.1] POS_4   ||
// || | - batons   : cmd/omni/main.go | target/release/omni | `omni test t7` | `omni gate t7`                           | ||[C.2.1] CONSUMERS||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card Binding & Module Identity Seal | Z=0 SEAL ]----------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 `PROOF_SHEET` to `PROOF_CARD` and publishes `SysBenchModuleID`.                       | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Provides deterministic provenance and module identity for Track 7 Stage-4 E2E audits.               | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - References `A.5` proof verdict and exports constant dot-separated suite ID string.                  | || [C.3] DOC_HOW   ||
// || | PROOF_CARD: proof_sheet_ref=A.5 | verdict=+1:PROCEED | validity=VALID | soundness=SOUND | sections=4 | deps=0   | || [C.3] CARD      ||
// SysBenchModuleID publishes the canonical dot-separated Stage-4 system E2E suite identity.                         // | || [C.3] DOC_ID    ||
const SysBenchModuleID string = "omnicode.track7.infra.omni.tests.system"                                            // | || [C.3] SEAL_ID   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Tri-Audience WHY, Closing Contract & 4 Witness Clauses | Z=0 COMMIT ]-------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Locks closing commitment contract and all 4 T4 witness statements inside Block 5 Sanctuary.         | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Satisfies `closing.rs` 5/5 `+1:STANDARD` verification and binds outward behavior honestly.          | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Declares closing contract fields (`go_closing.pkg`) and `witness_proceed..witness_halt` clauses.    | || [C.4] DOC_HOW   ||
// ||   + - [ Tri-Audience WHY, @closing_contract & Witness Clauses | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - -+ || [C.4] Z=-1 BOX  ||
// ||   : For Everyday Builders: Compiles and runs the real `omni` CLI to prove commands work before release shipping.  : || [C.4] HUMAN     ||
// ||   : For Intermediate Developers: Covers Stage-4 E2E binary execution, exit 0/1/2, live audits & `omniscaffold`.   : || [C.4] INTERMED  ||
// ||   : For Systems Programmers & Consumers: Publishes `IsSysBenchReady`, `SysBenchStatus` & `SysBenchModuleID`.      : || [C.4] ENGINE    ||
// ||   : @closing_contract class=go_closing.pkg | audience=tri | schema_tier=standard | archetype=go_closing           : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | t4_positions=4 | third_key=true | zero_deps=true   : || [C.4] CONTR_2   ||
// ||   : @closing_contract+ cgo=false | no_leak=true                                                                   : || [C.4] CONTR_3   ||
// ||   : witness_proceed: Compiled static `omni_e2e` passes all 4 E2E sections under `-race` with zero repo mutations. : || [C.4] WIT_PRO   ||
// ||   : witness_await: Dry-run and live read-only checks execute cleanly without modifying build or config folders.   : || [C.4] WIT_AWT   ||
// ||   : witness_rollback: Build errors, wrong exit codes, or failing live audits abort Stage-4 release promotion.     : || [C.4] WIT_RBK   ||
// ||   : witness_halt: Broken Stage-4 bench calipers or unready `tests/common` fixtures lock readiness closed.         : || [C.4] WIT_HLT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// || +---[ C.5: [WITNESS] Outward 3rd Key Witness (Derived from M.7) | Z=-1 SANCTUARY ]--------------------------------+ || [C.5] THIRD_KEY ||
// || | DOC: WHAT - Carries the ALGO-02 derived 3rd Scripture key anchoring outward stewardship to Block 1 M.7.         | || [C.5] DOC_WHAT  ||
// || | DOC: WHY  - Completes the triadic witness chain (`KJV=0 + WEB=+1 -> 3rd Key`) verified by `omnicheck seal`.     | || [C.5] DOC_WHY   ||
// || | DOC: HOW  - Populated deterministically by `omnicheck seal --mint --open` from Block 1 M.7 witnesses.           | || [C.5] DOC_HOW   ||
// ||   + - [ SCRIPTURE:THIRD:KEY | DERIVED FROM BLOCK 1 M.7 WITNESSES ] - - - - - - - - - - - - - - - - - - - - - - - -+ || [C.5] Z=-1 BOX  ||
// ||   : @scripture_third_key 2 Kings 17:21 (open:WEB) [C41.42[-00+-]]                                                 : || [C.5] 3RD_KEY   ||
// ||   :   "For he tore Israel from the house of David; and they made Jeroboam the son of Nebat king: and Jeroboam     : || [C.5] 3RD_TXT   ||
// ||   :   drove Israel from following Yahweh, and made them sin a great sin."                                         : || [C.5] 3RD_TX2   ||
// ||   :   Triadic origin: [C116.87[0--+-]] + [C97.11[--0-+]] -> [C41.42[-00+-]]                                       : || [C.5] ANCHOR    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.5] END       ||
// +======================================================================================================================+===================+
