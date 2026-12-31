// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Concurrency 4-Section Unit Test Suite  | [Z:+1] METADATA || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, chassis, scale, directional seams & invariants.    | || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Tri-Audience Purpose  : Everyday Builder, Intermediate Dev & Senior/CPI-SI `-race` guarantees.     | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 7> : {Toolchain, Validation, Ops & Publishing}/infra/omni/tests/unit/concurrency_test.go  | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track7.infra.omni.tests.unit.concurrency                                                | || [M.2] ID        ||
// || | @group         track7.infra.omni                                                                                | || [M.2] GROUP     ||
// || | @layer         Track 7 Layer 3 - Toolchain Go Verification Bench                                                | || [M.2] LAYER     ||
// || | @archetype     go_pkg | operational | cgo_disabled | std_only | zero_deps | tier_1_working                      | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> <unit_bench> [ go_test_concurrency ] | Option A 143+1 LF = 144 B                        | || [M.2] ONTOLOGY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.3] LIFECYCLE ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-19                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-31                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 7 Autonomic Toolchain Conductor (`omni`)                                          | || [M.4] SYSTEM    ||
// || | @role          Verify RAM-Elastic Headroom Clamping, Bounded Pool Determinism & Baton-Staged `omni analyze t0`  | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; 5/5 +1:STANDARD Target)                                       | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | Go 1.26.8 stdlib-only (`testing`) | `-race` verified | static                        | || [M.5] PROFILE   ||
// || | @scale         O(N) pure in-memory and `t.TempDir()` synthetic `/proc/meminfo` verification                     | || [M.5] SCALE     ||
// || | @format        go_unit_suite                                                                                    | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-trit <=> Option A 143+1 LF = 144 B                                 | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=16 | IDEAL=64 | MAX=256                                                     | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain lang:go pkg:tests_unit four_section:true ram_elastic:true cgo:false             | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: internal/runner/concurrency.go + runner.go | out: `go test -race ./tests/...`                | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; 80 banner).    | || [M.6] INVAR 1   ||
// || |                2. Strictly Go stdlib (`testing`, `sync/atomic`) -- zero external assertion packages.            | || [M.6] INVAR 2   ||
// || |                3. Executes 4-Section `-race` tests using synthetic `RootFS` without mutating repository files.  | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv 2 Corinthians 8:11                                                                             : || [KJV 0] ANCHOR  ||
// ||   :   "Now therefore perform the doing of it; that as there was a readiness to will, so there may be a            : || [KJV 0] TXT     ||
// ||   :   performance also out of that which ye have." [C119.26[--+++]]                                               : || [KJV 0] TXT+    ||
// ||   : @scripture_web 2 Corinthians 13:3                                                                             : || [WEB +1] LIGHT  ||
// ||   :   "seeing that you seek a proof of Christ who speaks in me; who toward you is not weak, but is powerful in    : || [WEB +1] TXT    ||
// ||   :   you." [C119.138[0+-0-]]                                                                                     : || [WEB +1] TXT+   ||
// ||   :   Coordinates: [C119.26[--+++]] (2 Corinthians 8:11) | [C119.138[0+-0-]] (2 Corinthians 13:3) dual-witness    : || [M.7] ANCHOR    ||
// ||   : @principle     Performance matched out of available host memory proves concurrency safe under live load.      : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:e9ea9645f6600cffe89624af:4f49eb9d13355401788702e26cb90e3ce488a2c8b31661fb      : || [SEAL] ALGO-02  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Tests `omni`'s RAM-aware parallelism and `analyze t0` dry-run plans so memory caps   : || [M.8] HUMAN     ||
// ||   :     and error stops stay verified before running live C static analyzers on your machine.                     : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Drives `writeMockMemInfo` across nominal, tight, starving & absent RootFS      : || [M.8] INTERMED  ||
// ||   :     fixtures plus `-j` validation and `RunBoundedPool` concurrency stress under `go test -race`.              : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Exercises `ProbeHostHeadroomFrom`, `ComputeLadderJobs`,               : || [M.8] ENGINE    ||
// ||   :     `RunBoundedPool`, `-j` clamping, and Stage 1 -> Stage 2 fail-closed gating under `go test -race`.         : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=go_metadata.pkg | modules=10 | tags=24 | seal=V2 | zero_deps=true | no_leak=true : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard                                                       : || [M.9] CONTR_2   ||
// ||   : Identity, 4-Section `-race` unit bench & ALGO-02 witness locked; yielding Static Hemisphere X to Block 2.     : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | CONCURRENCY TEST PINS & IMPORTS  | [Z:+1] OPENING  || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Imports | O.2 Fixtures | O.3 Geometry Pins | O.4 Corridor | O.5..6 Gate         || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Concurrency Bench Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]---------------+ || [REQ] O.0 INDEX ||
// || | - [class]  go_opening.pkg : Sibling `package omni_test` suite proving RAM-elastic parallelism under `-race`.    | || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] Package & Imports  : Pure Go stdlib (`testing`, `sync/atomic`, `time`) + internal `runner`.    | || [O.0] ITEM_1    ||
// || | - [O.2]    [REQ] Synthetic Meminfo  : Deterministic MiB/KiB `/proc/meminfo` sample constants for mock RootFS.   | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Geometry & Rev     : Immutable Rev 5 & bit/trit ladder constants matching `concurrency.go`.    | || [O.0] ITEM_3    ||
// || | - [O.4]    Elastic Corridor         : MIN=16 / IDEAL=64 / MAX=256 bounds for Block 4 triad verification.        | || [O.0] ITEM_4    ||
// || | - [O.5..6] Tri-Aud & Intake Gate    : Everyday + Intermediate + Senior/CPI-SI model & `@intake_posture` gate.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Package Identity & Pure Go Stdlib Test Imports | Z=0 THRESHOLD ]---------------------------------------+ || [REQ] O.1 IMPORT||
// || | DOC: WHAT - Joins `package omni_test` with Go stdlib `testing`, `sync/atomic`, `os`, `strings` & `runner`.      | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps unit tests 100% dependency-free, race-detector-clean & isolated from `omni_test.go`.          | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Imports only standard library packages and the internal `runner` package under test.                | || [O.1] DOC_HOW   ||
package omni_test                                                                                                    // | || [O.1] PKG_DECL  ||
import (                                                                                                             // | || [O.1] IMP_OPEN  ||
    "errors"                                                                                                         // | || [O.1] STD_ERR   ||
    "fmt"                                                                                                            // | || [O.1] STD_FMT   ||
    "os"                                                                                                             // | || [O.1] STD_OS    ||
    "path/filepath"                                                                                                  // | || [O.1] STD_PATH  ||
    "strings"                                                                                                        // | || [O.1] STD_STR   ||
    "sync/atomic"                                                                                                    // | || [O.1] STD_ATOM  ||
    "testing"                                                                                                        // | || [O.1] STD_TST   ||
    "time"                                                                                                           // | || [O.1] STD_TIME  ||
    "omnicode/track7/infra/omni/internal/runner"                                                                     // | || [O.1] INT_RUN   ||
)                                                                                                                    // | || [O.1] IMP_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Synthetic `/proc/meminfo` Fixture Constants | Z=0 FIXTURES ]-------------------------------------------+ || [O.2] CONSTS    ||
// || | DOC: WHAT - Locks nominal (11000 MiB), tight (4000 MiB) and starving (2500 MiB) mock host memory baselines.     | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Lets tests verify all 3 RAM regimes deterministically on any host regardless of live load.          | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Defines immutable KiB-convertible MiB constants consumed by Block 3 `writeMockMemInfo()`.           | || [O.2] DOC_HOW   ||
const (                                                                                                              // | || [O.2] F_BEG     ||
    mockTotalRAMMiB   int = 15672                                                                                    // | || [O.2] TOT_RAM   ||
    mockNominalRAMMiB int = 11000                                                                                    // | || [O.2] NOM_RAM   ||
    mockTightRAMMiB   int = 4000                                                                                     // | || [O.2] TGH_RAM   ||
    mockStarveRAMMiB  int = 2500                                                                                     // | || [O.2] STV_RAM   ||
)                                                                                                                    // | || [O.2] F_END     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Option A Geometry & ABI Revision Pins | Z=0 PINS ]-------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Pins Rev 5 & 16-bit/8-trit ladder constants matching `concurrency.go` and `omni_test.go`.           | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives Block 4 `verifyConcurrencyBenchCalipers()` exact compile-time anchors for drift detection.    | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Declares exported uint32 constants checked inside Section 1 unit verification.                      | || [O.3] DOC_HOW   ||
const (                                                                                                              // | || [O.3] P_BEG     ||
    ConcBenchInterfaceRev uint32 = 5                                                                                 // | || [O.3] REV5      ||
    ConcBenchWordMinBits  uint32 = 16                                                                                // | || [O.3] BIT_MIN   ||
    ConcBenchTritMinLanes uint32 = 8                                                                                 // | || [O.3] TRT_MIN   ||
)                                                                                                                    // | || [O.3] P_END     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Elastic Fallback Corridor (MIN / IDEAL / MAX) | Z=0 ENVELOPE ]-----------------------------------------+ || [O.4] ENVELOPE  ||
// || | DOC: WHAT - Declares MIN=16, IDEAL=64 & MAX=256 corridor constants for Block 4 triad verification.              | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps sibling test bench audit bounds uniform across `tests/unit/`.                                 | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Sets immutable corridor pins checked by `concBenchTriadGate()`.                                     | || [O.4] DOC_HOW   ||
const (                                                                                                              // | || [O.4] E_BEG     ||
    ConcBenchFallbackMinCap uint32 = 16                                                                              // | || [O.4] MIN=16    ||
    ConcBenchIdealCap       uint32 = 64                                                                              // | || [O.4] IDEAL=64  ||
    ConcBenchMaxCap         uint32 = 256                                                                             // | || [O.4] MAX=256   ||
)                                                                                                                    // | || [O.4] E_END     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Prepares fake memory files inside temporary folders so tests never touch real system   : || [O.5] HUMAN     ||
// ||   :   files while proving `omni` respects your desktop's 3072 MiB safety floor.                                   : || [O.5] HUMAN+    ||
// ||   : For Intermediate Developers: Locks nominal/tight/starving mock RAM fixtures and calipers inside Block 2       : || [O.5] INTERMED  ||
// ||   :   before Block 4 exercises `ProbeHostHeadroomFrom`, `-j` clamping, and `RunBoundedPool` under `-race`.        : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Pins deterministic RAM regimes and pure stdlib imports ahead of Block 3 : || [O.5] ENGINE    ||
// ||   :   fixture helpers and Block 4 four-section `-race` verification suites.                                       : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=go_opening.pkg | archetype=operational | zero_deps=true | cgo=false | wx_safe=true      : || [O.6] POSTURE   ||
// ||   : @intake_posture+ python=false | width_ceiling=143 | record_bytes=144 | no_leak=true | audience=tri            : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ schema_tier=standard                                                                         : || [O.6] POSTURE2  ||
// ||   : Equilibrium Confirmed: Mock RAM constants, calipers & stdlib imports locked cleanly ahead of Block 3 helpers. : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Mock RootFS Fixture Builder              | [Z:+1] BODY     || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org | [B.1] Synthetic `/proc/meminfo` Fixture | [B.2] WHY & Body Contract                       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart & Fixture Flow (class=go_test | B.0 -> B.1..B.2) | Z=0 NAVIGATION MAP ]-------------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square] Mock RootFS Builder : `writeMockMemInfo()` writes isolated `proc/meminfo` under `t.TempDir()`. | || [B.0] ITEM_1    ||
// || | - [B.2] {Circle} WHY & Body Contract : Isolation guarantee yielding cleanly to Block 4 4-Section `-race` tests. | || [B.0] ITEM_2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Isolated Synthetic `/proc/meminfo` RootFS Helper | Z=0 FIXTURES ]-----------------------------+ || [B.1] FIXTURES  ||
// || | DOC: WHAT - Creates `<tmp>/proc/meminfo` with exact `MemTotal` and `MemAvailable` KiB lines inside `t.TempDir`. | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Lets Block 4 tests exercise low/nominal/high RAM clamping deterministically without mocking globals.| || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Converts MiB inputs to KiB (`* 1024`) and writes standard Linux `/proc/meminfo` lines.              | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Synthetic RootFS Meminfo Writer (`writeMockMemInfo`) ]--------------------------------------------- | || [B.1.1] MEMINFO ||
func writeMockMemInfo(t *testing.T, totalMiB, availMiB int) string {                                                 // | || [B.1.1] FN_WMI  ||
    t.Helper()                                                                                                       // | || [B.1.1] HELPER  ||
    root := t.TempDir()                                                                                              // | || [B.1.1] TMP     ||
    procDir := filepath.Join(root, "proc")                                                                           // | || [B.1.1] PDIR    ||
    if err := os.MkdirAll(procDir, 0o755); err != nil {                                                              // | || [B.1.1] MK_PR   ||
        t.Fatalf("mkdir mock proc failed: %v", err)                                                                  // | || [B.1.1] FAT_PR  ||
    }                                                                                                                // | || [B.1.1] END_PR  ||
    body := fmt.Sprintf("MemTotal: %d kB\nMemFree: 1024 kB\nMemAvailable: %d kB\n",                                  // | || [B.1.1] FMT_1   ||
        totalMiB*1024, availMiB*1024)                                                                                // | || [B.1.1] FMT_2   ||
    if err := os.WriteFile(filepath.Join(procDir, "meminfo"), []byte(body), 0o644); err != nil {                     // | || [B.1.1] WR_MI   ||
        t.Fatalf("write mock meminfo failed: %v", err)                                                               // | || [B.1.1] FAT_WR  ||
    }                                                                                                                // | || [B.1.1] END_WR  ||
    return root                                                                                                      // | || [B.1.1] RET_RT  ||
}                                                                                                                    // | || [B.1.1] END_WMI ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// ||   + - [ B.2: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.2] Z=-1 BOX  ||
// ||   : For Everyday Builders: Uses throwaway temporary directories to test RAM limits safely with zero system edits. : || [B.2] HUMAN     ||
// ||   : For Intermediate Developers: Writes mock `/proc/meminfo` fixtures inside `t.TempDir()` in Block 3 so Block 4  : || [B.2] INTERMED  ||
// ||   :   verifies reserve clamping, `-j` overrides & bounded pool ordering deterministically under `-race`.          : || [B.2] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep `go_body.pkg` fixture helper boundary ahead of Block 4         : || [B.2] ENGINE    ||
// ||   :   four-section `-race` verification suites (`TestConcSec1..TestConcSec4`).                                    : || [B.2] ENGINE+   ||
// ||   : @body_contract class=go_body.pkg | archetype=operational | cgo=false | zero_deps=true | no_leak=true          : || [B.2] CONTRACT  ||
// ||   : @body_contract+ audience=tri | schema_tier=standard | subsections=1                                           : || [B.2] CONTRACT+ ||
// ||   : Fixture helper sealed inside 143+1 cols; yielding cleanly to Block 4 Four-Section Concurrency Bench.          : || [B.2] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.2] FLOOR     ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Concurrency 4-Sec Bench| [Z:+1] AUDIT    || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | A.1 Always | A.2 Never | A.3 Assert | A.4 Emerge+DAR | A.5 Proof | A.6 WHY             || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Concurrency 4-Section Unit Bench (class=go_audit.pkg | A.0->A.1..A.6) | Z=0 BENCH ]---------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Always Pass  : `verifyConcBenchCalipers()` + `TestConcSec1AlwaysPassNominalAndDryRun`.       | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] Never Fail   : `TestConcSec2NeverFailInvalidJobsAndTargets` rejects bad `-j` & `analyze t7`. | || [A.0] ITEM_2    ||
// || | - [A.3] [ASSERT]   Assertions   : `TestConcSec3InvariantsSyntheticMeminfoAndClamps` verifies reserve clamps.    | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   Triad & DAR  : `TestConcSec4EmergencePoolRaceOrderAndBaton` + `DAR_MAP 1..4`.                | || [A.0] ITEM_4    ||
// || | - [A.5] [PROOF]    Proof Sheet  : Synthesized VALID / SOUND proof record handed across Audit --> Closing.       | || [A.0] ITEM_5    ||
// || | - [A.6] [WHY]      Contract     : Tri-Audience WHY & `@audit_contract` (`class=go_audit.pkg`, `no_leak=true`).  | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Calipers, Readiness & Nominal Dry-Run) | Z=0 ALWAYS_PASS ]-----------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Verifies bench calipers, `IsConcurrencyReady()`, nominal headroom math & `analyze t0` dry-run plan. | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees Stage 1 uses real `-c -o /dev/null` and Stage 2 sweeps `clang-tidy` across 15 suites.    | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Checks `ComputeLadderJobs`, `status` Headroom output & `--dry-run analyze t0` via `captureExecute`. | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Calipers & Section 1 Always-Pass Verification ]---------------------------------------------------- | || [A.1.1] SEC1    ||
func verifyConcBenchCalipers() bool {                                                                                // | || [A.1.1] FN_CAL  ||
    return ConcBenchInterfaceRev == 5 &&                                                                             // | || [A.1.1] REV_PIN ||
        (ConcBenchWordMinBits/2) == ConcBenchTritMinLanes &&                                                         // | || [A.1.1] LAD_PIN ||
        ConcBenchFallbackMinCap > 0 &&                                                                               // | || [A.1.1] MIN_NZ  ||
        ConcBenchFallbackMinCap <= ConcBenchIdealCap &&                                                              // | || [A.1.1] MID_PIN ||
        ConcBenchIdealCap <= ConcBenchMaxCap                                                                       // ==| || [A.1.1] MAX_PIN ||
}                                                                                                                    // | || [A.1.1] CAL_END ||
// TestConcSec1AlwaysPassNominalAndDryRun verifies readiness, headroom, status & dry-run.                            // | || [A.1.1] DOC_T1  ||
func TestConcSec1AlwaysPassNominalAndDryRun(t *testing.T) {                                                          // | || [A.1.1] FN_T1   ||
    if !verifyConcBenchCalipers() {                                                                                  // | || [A.1.1] CHK_CAL ||
        t.Fatal("concurrency bench calipers drifted")                                                                // | || [A.1.1] FAT_CAL ||
    }                                                                                                                // | || [A.1.1] END_CAL ||
    if !runner.IsConcurrencyReady() || runner.ConcurrencyStatus() != "READY" {                                       // | || [A.1.1] CHK_RDY ||
        t.Fatal("runner concurrency governor not READY")                                                             // | || [A.1.1] FAT_RDY ||
    }                                                                                                                // | || [A.1.1] END_RDY ||
    anJobs, anSt := runner.ComputeLadderJobs(mockNominalRAMMiB, runner.DefaultDesktopRAMReserveMiB,                  // | || [A.1.1] CMP_AN1 ||
        runner.AnalyzeWorkerRAMMiB, runner.AnalyzeMaxWorkers, 16)                                                    // | || [A.1.1] CMP_AN2 ||
    if anJobs != 2 || anSt != runner.StatusProceed {                                                                 // | || [A.1.1] CHK_AN  ||
        t.Fatalf("expected analyze jobs=2 PROCEED at 11000 MiB, got j=%d st=%d", anJobs, anSt)                       // | || [A.1.1] FAT_AN  ||
    }                                                                                                                // | || [A.1.1] END_AN  ||
    stPlan := captureExecute("status")                                                                               // | || [A.1.1] RUN_ST  ||
    if stPlan.Code != runner.ExitProceed || !strings.Contains(stPlan.Stdout, "Headroom  :") {                        // | || [A.1.1] CHK_ST  ||
        t.Fatalf("status missing Headroom line: code=%d out=%s err=%s",                                              // | || [A.1.1] FAT_ST  ||
            stPlan.Code, stPlan.Stdout, stPlan.Stderr)                                                               // | || [A.1.1] FAT_ST2 ||
    }                                                                                                                // | || [A.1.1] END_ST  ||
    anPlan := captureExecute("--dry-run", "analyze", "t0")                                                           // | || [A.1.1] RUN_AP  ||
    if anPlan.Code != runner.ExitProceed ||                                                                          // | || [A.1.1] CHK_AP1 ||
        !strings.Contains(anPlan.Stdout, "-fanalyzer") ||                                                            // | || [A.1.1] CHK_AP2 ||
        !strings.Contains(anPlan.Stdout, "-c -o "+os.DevNull) ||                                                     // | || [A.1.1] CHK_AP3 ||
        !strings.Contains(anPlan.Stdout, "clang-tidy") ||                                                            // | || [A.1.1] CHK_AP4 ||
        !strings.Contains(anPlan.Stdout, "stage1_gcc=17/17") ||                                                      // | || [A.1.1] CHK_AP5 ||
        !strings.Contains(anPlan.Stdout, "stage2_tidy=19/19") {                                                      // | || [A.1.1] CHK_AP6 ||
        t.Fatalf("dry-run analyze t0 bad: code=%d out=%s err=%s",                                                    // | || [A.1.1] FAT_AP  ||
            anPlan.Code, anPlan.Stdout, anPlan.Stderr)                                                               // | || [A.1.1] FAT_AP2 ||
    }                                                                                                                // | || [A.1.1] END_AP  ||
    ntPlan := captureExecute("--dry-run", "--no-tools", "analyze", "t0")                                             // | || [A.1.1] RUN_NT  ||
    if ntPlan.Code != runner.ExitProceed || !strings.Contains(ntPlan.Stdout, "0:AWAIT skipped") {                    // | || [A.1.1] CHK_NT  ||
        t.Fatalf("dry-run --no-tools analyze t0 bad: %s %s", ntPlan.Stdout, ntPlan.Stderr)                           // | || [A.1.1] FAT_NT  ||
    }                                                                                                                // | || [A.1.1] END_NT  ||
    fsPlan := captureExecute("--dry-run", "-L", "fs", "analyze", "t0")                                               // | || [A.1.1] RUN_FS  ||
    if fsPlan.Code != runner.ExitProceed || !strings.Contains(fsPlan.Stdout, "c_fs_test.c") ||                       // | || [A.1.1] CHK_FS1 ||
        !strings.Contains(fsPlan.Stdout, "stage1_gcc=1/1") ||                                                        // | || [A.1.1] CHK_FS2 ||
        !strings.Contains(fsPlan.Stdout, "stage2_tidy=1/1") {                                                        // | || [A.1.1] CHK_FS3 ||
        t.Fatalf("dry-run -L fs analyze t0 bad: %s %s", fsPlan.Stdout, fsPlan.Stderr)                                // | || [A.1.1] FAT_FS  ||
    }                                                                                                                // | || [A.1.1] END_FS  ||
}                                                                                                                    // | || [A.1.1] END_T1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Invalid `-j` Flags & Unsupported Target Guards) | Z=0 NEVER_FAIL ]--+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Rejects `-j 0`, `-j -3`, `-j abc`, missing `-j` value (`ExitUsage`) & `analyze t7` (`ExitRollback`).| || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Prevents malformed parallelism overrides or unsupported Track targets from launching subprocesses.  | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Drives `runner.ParseArgs` and `captureExecute` across adversarial inputs in `TestConcSec2...`.      | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Adversarial CLI Flag & Target Rejection Verification ]--------------------------------------------- | || [A.2.1] SEC2    ||
// TestConcSec2NeverFailInvalidJobsAndTargets validates rejection of bad `-j` & `analyze t7`.                        // | || [A.2.1] DOC_T2  ||
func TestConcSec2NeverFailInvalidJobsAndTargets(t *testing.T) {                                                      // | || [A.2.1] FN_T2   ||
    badCases := [][]string{                                                                                          // | || [A.2.1] BAD_0   ||
        {"-j"}, {"--jobs"}, {"-j", "0"}, {"-j", "-3"}, {"--jobs=abc"}, {"--jobs=0"},                                 // | || [A.2.1] BAD_1   ||
    }                                                                                                                // | || [A.2.1] BAD_E   ||
    for _, tc := range badCases {                                                                                    // | || [A.2.1] LP_BAD  ||
        res := captureExecute(tc...)                                                                                 // | || [A.2.1] RUN_BAD ||
        if res.Code != runner.ExitUsage {                                                                            // | || [A.2.1] CHK_BAD ||
            t.Fatalf("expected ExitUsage (2) for %v, got %d (err=%s)", tc, res.Code, res.Stderr)                     // | || [A.2.1] FAT_BAD ||
        }                                                                                                            // | || [A.2.1] END_BAD ||
    }                                                                                                                // | || [A.2.1] END_LPB ||
    badTgt := captureExecute("--dry-run", "analyze", "t7")                                                           // | || [A.2.1] RUN_T7  ||
    if badTgt.Code != runner.ExitRollback {                                                                          // | || [A.2.1] CHK_T7  ||
        t.Fatalf("expected ExitRollback (1) for analyze t7, got %d (%s)",                                            // | || [A.2.1] FAT_T7  ||
            badTgt.Code, badTgt.Stderr)                                                                              // | || [A.2.1] FAT_T72 ||
    }                                                                                                                // | || [A.2.1] END_T7  ||
    if j, st := runner.ComputeLadderJobs(11000, 3072, 0, 4, 8); j != 1 ||                                            // | || [A.2.1] CHK_PW0 ||
        st != runner.StatusRollback {                                                                                // | || [A.2.1] CHK_PW2 ||
        t.Fatalf("expected (1, StatusRollback) on zero worker RAM, got (%d, %d)", j, st)                             // | || [A.2.1] FAT_PW0 ||
    }                                                                                                                // | || [A.2.1] END_PW0 ||
}                                                                                                                    // | || [A.2.1] END_T2  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Live Assertions (Synthetic RootFS Reserve Clamps & `-j` Bounds) | Z=0 ASSERT ]----+ || [A.3] ASSERT    ||
// || | DOC: WHAT - Tests `ProbeHostHeadroomFrom` across nominal, tight, starving & missing `/proc/meminfo` roots.      | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Proves `-j 99` clamps safely to live RAM ceilings while `-j 1` honors lower operator requests.      | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Uses `writeMockMemInfo()` temp roots so assertions run deterministically across any machine.        | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Synthetic RootFS Meminfo & Override Clamp Assertions ]--------------------------------------------- | || [A.3.1] SEC3    ||
// TestConcSec3InvariantsSyntheticMeminfoAndClamps verifies reserve protection & `-j` clamping.                      // | || [A.3.1] DOC_T3  ||
func TestConcSec3InvariantsSyntheticMeminfoAndClamps(t *testing.T) {                                                 // | || [A.3.1] FN_T3   ||
    nomRoot := writeMockMemInfo(t, mockTotalRAMMiB, mockNominalRAMMiB)                                               // | || [A.3.1] MK_NOM  ||
    hNom := runner.ProbeHostHeadroomFrom(nomRoot, 16, 0)                                                             // | || [A.3.1] PR_NOM  ||
    if !hNom.Available || hNom.Posture != runner.StatusProceed ||                                                    // | || [A.3.1] CK_NM1  ||
        hNom.BuildJobs != 10 || hNom.CTestJobs != 10 ||                                                              // | || [A.3.1] CK_NM2  ||
        hNom.AnalyzeJobs != 2 || hNom.TidyJobs != 4 {                                                                // | || [A.3.1] CK_NM3  ||
        t.Fatalf("unexpected nominal headroom: %+v", hNom)                                                           // | || [A.3.1] FT_NOM  ||
    }                                                                                                                // | || [A.3.1] EN_NOM  ||
    hHighOvr := runner.ProbeHostHeadroomFrom(nomRoot, 16, 99)                                                        // | || [A.3.1] PR_HOV  ||
    if hHighOvr.AnalyzeJobs != 2 || hHighOvr.TidyJobs != 4 || hHighOvr.BuildJobs != 10 {                             // | || [A.3.1] CK_HOV  ||
        t.Fatalf("-j 99 bypassed RAM cap: %+v", hHighOvr)                                                            // | || [A.3.1] FT_HOV  ||
    }                                                                                                                // | || [A.3.1] EN_HOV  ||
    hLowOvr := runner.ProbeHostHeadroomFrom(nomRoot, 16, 1)                                                          // | || [A.3.1] PR_LOV  ||
    if hLowOvr.AnalyzeJobs != 1 || hLowOvr.TidyJobs != 1 ||                                                          // | || [A.3.1] CK_LOV  ||
        hLowOvr.BuildJobs != 1 || hLowOvr.CTestJobs != 1 {                                                           // | || [A.3.1] CK_LOV2 ||
        t.Fatalf("-j 1 not honored: %+v", hLowOvr)                                                                   // | || [A.3.1] FT_LOV  ||
    }                                                                                                                // | || [A.3.1] EN_LOV  ||
    tightRoot := writeMockMemInfo(t, mockTotalRAMMiB, mockTightRAMMiB)                                               // | || [A.3.1] MK_TGH  ||
    hTight := runner.ProbeHostHeadroomFrom(tightRoot, 16, 0)                                                         // | || [A.3.1] PR_TGH  ||
    if !hTight.Available || hTight.Posture != runner.StatusAwait ||                                                  // | || [A.3.1] CK_TGH  ||
        hTight.AnalyzeJobs != 1 || hTight.TidyJobs != 1 {                                                            // | || [A.3.1] CK_TGH2 ||
        t.Fatalf("tight RAM did not step down to AWAIT j=1: %+v", hTight)                                            // | || [A.3.1] FT_TGH  ||
    }                                                                                                                // | || [A.3.1] EN_TGH  ||
    starveRoot := writeMockMemInfo(t, mockTotalRAMMiB, mockStarveRAMMiB)                                             // | || [A.3.1] MK_STV  ||
    hStarve := runner.ProbeHostHeadroomFrom(starveRoot, 16, 99)                                                      // | || [A.3.1] PR_STV  ||
    if !hStarve.Available || hStarve.Posture != runner.StatusAwait ||                                                // | || [A.3.1] CK_ST1  ||
        hStarve.BuildJobs != 1 || hStarve.CTestJobs != 1 ||                                                          // | || [A.3.1] CK_ST2  ||
        hStarve.AnalyzeJobs != 1 || hStarve.TidyJobs != 1 {                                                          // | || [A.3.1] CK_ST3  ||
        t.Fatalf("starving RAM did not clamp all lanes to 1: %+v", hStarve)                                          // | || [A.3.1] FT_STV  ||
    }                                                                                                                // | || [A.3.1] EN_STV  ||
    missRoot := t.TempDir()                                                                                          // | || [A.3.1] MK_MIS  ||
    hMiss := runner.ProbeHostHeadroomFrom(missRoot, 16, 8)                                                           // | || [A.3.1] PR_MIS  ||
    if hMiss.Available || hMiss.Posture != runner.StatusAwait ||                                                     // | || [A.3.1] CK_MIS  ||
        hMiss.AnalyzeJobs != 1 || hMiss.BuildJobs != 1 {                                                             // | || [A.3.1] CK_MIS2 ||
        t.Fatalf("missing meminfo did not fail-safe to j=1 AWAIT: %+v", hMiss)                                       // | || [A.3.1] FT_MIS  ||
    }                                                                                                                // | || [A.3.1] EN_MIS  ||
}                                                                                                                    // | || [A.3.1] END_T3  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Bounded Pool `-race` Ordering, Fail-Closed Baton & DAR_MAP | Z=0 EMERGENCE ]------+ || [A.4] EMERGENCE ||
// || | DOC: WHAT - Hammers `RunBoundedPool` under `-race` for max-active<=workers, index order & fail-closed halt.     | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Proves concurrent analyzer stages never interleave logs, exceed worker caps, or ignore errors.      | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Tracks live active peak via `sync/atomic`, injects reverse sleeps & triggers a mid-pool error.      | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Race-Safe Bounded Pool & Triad Gate Emergence Verification ]--------------------------------------- | || [A.4.1] SEC4    ||
// PreflightConcBench checks static calipers and runner concurrency preflight invariants.                            // | || [A.4.1] DOC_PF  ||
func PreflightConcBench() error {                                                                                    // | || [A.4.1] FN_PF   ||
    if !verifyConcBenchCalipers() {                                                                                  // | || [A.4.1] CHK_PC  ||
        return errors.New("concurrency bench preflight failed: calipers drifted")                                    // | || [A.4.1] ERR_PC  ||
    }                                                                                                                // | || [A.4.1] END_PC  ||
    return runner.PreflightConcurrency()                                                                           // ==| || [A.4.1] RET_PF  ||
}                                                                                                                    // | || [A.4.1] PF_END  ||
// concBenchTriadGate enforces Catch (+1/0), Throw (-1), and Tripwire (NULL) T4 routing.                             // | || [A.4.1] DOC_TG  ||
func concBenchTriadGate(capVal uint32) runner.StatusCode {                                                           // | || [A.4.1] FN_TG   ||
    if PreflightConcBench() != nil {                                                                                 // | || [A.4.1] GATE_W  ||
        return runner.StatusHalt                                                                                     // | || [A.4.1] RET_HLT ||
    }                                                                                                                // | || [A.4.1] END_W   ||
    if capVal < ConcBenchFallbackMinCap || capVal > ConcBenchMaxCap {                                                // | || [A.4.1] CHK_BND ||
        return runner.StatusRollback                                                                                 // | || [A.4.1] RET_RBK ||
    }                                                                                                                // | || [A.4.1] END_BND ||
    if capVal == ConcBenchFallbackMinCap {                                                                           // | || [A.4.1] CHK_AW  ||
        return runner.StatusAwait                                                                                    // | || [A.4.1] RET_AW  ||
    }                                                                                                                // | || [A.4.1] END_AW  ||
    return runner.StatusProceed                                                                                    // ==| || [A.4.1] RET_PR  ||
}                                                                                                                    // | || [A.4.1] END_TG  ||
// TestConcSec4EmergencePoolRaceOrderAndBaton checks pool caps, order & fail-closed stop.                            // | || [A.4.1] DOC_T4  ||
func TestConcSec4EmergencePoolRaceOrderAndBaton(t *testing.T) {                                                      // | || [A.4.1] FN_T4   ||
    if runner.ConcurrencyTriadGate(runner.ConcurrencyIdealCap) != runner.StatusProceed ||                            // | || [A.4.1] CHK_TG1 ||
        runner.ConcurrencyTriadGate(runner.ConcurrencyFallbackMinCap) != runner.StatusAwait ||                       // | || [A.4.1] CHK_TG2 ||
        runner.ConcurrencyTriadGate(0) != runner.StatusRollback ||                                                   // | || [A.4.1] CHK_TG3 ||
        concBenchTriadGate(ConcBenchIdealCap) != runner.StatusProceed {                                              // | || [A.4.1] CHK_TG4 ||
        t.Fatal("concurrency triad gate routing drifted")                                                            // | || [A.4.1] FAT_TG  ||
    }                                                                                                                // | || [A.4.1] END_TG4 ||
    items := []string{"s0", "s1", "s2", "s3", "s4", "s5"}                                                            // | || [A.4.1] ITEMS   ||
    var active, peak atomic.Int64                                                                                    // | || [A.4.1] AT_ACT  ||
    out, err := runner.RunBoundedPool(2, items, func(idx int, item string) (string, error) {                         // | || [A.4.1] RUN_PL  ||
        cur := active.Add(1)                                                                                         // | || [A.4.1] INC_ACT ||
        for {                                                                                                        // | || [A.4.1] LP_PK   ||
            old := peak.Load()                                                                                       // | || [A.4.1] LD_PK   ||
            if cur <= old || peak.CompareAndSwap(old, cur) {                                                         // | || [A.4.1] CAS_PK  ||
                break                                                                                                // | || [A.4.1] BRK_PK  ||
            }                                                                                                        // | || [A.4.1] END_CAS ||
        }                                                                                                            // | || [A.4.1] END_LPP ||
        time.Sleep(time.Duration(len(items)-idx) * time.Millisecond)                                                 // | || [A.4.1] SLP_REV ||
        active.Add(-1)                                                                                               // | || [A.4.1] DEC_ACT ||
        return fmt.Sprintf("ok:%d:%s", idx, item), nil                                                               // | || [A.4.1] RET_OK  ||
    })                                                                                                               // | || [A.4.1] END_PL  ||
    if err != nil || peak.Load() > 2 || len(out) != len(items) {                                                     // | || [A.4.1] CHK_PL  ||
        t.Fatalf("pool violation: err=%v peak=%d len=%d", err, peak.Load(), len(out))                                // | || [A.4.1] FAT_PL  ||
    }                                                                                                                // | || [A.4.1] END_CPL ||
    for i, item := range items {                                                                                     // | || [A.4.1] LP_ORD  ||
        want := fmt.Sprintf("ok:%d:%s", i, item)                                                                     // | || [A.4.1] WNT_ORD ||
        if out[i] != want {                                                                                          // | || [A.4.1] CHK_ORD ||
            t.Fatalf("pool output order drifted at %d: got %q want %q", i, out[i], want)                             // | || [A.4.1] FAT_ORD ||
        }                                                                                                            // | || [A.4.1] END_ORD ||
    }                                                                                                                // | || [A.4.1] END_LPO ||
    wantErr := errors.New("stage1 baton fault")                                                                      // | || [A.4.1] WNT_ER  ||
    var started atomic.Int64                                                                                         // | || [A.4.1] AT_STRT ||
    _, failErr := runner.RunBoundedPool(1, items, func(idx int, item string) (string, error) {                       // | || [A.4.1] RUN_FL  ||
        started.Add(1)                                                                                               // | || [A.4.1] INC_ST  ||
        if idx == 1 {                                                                                                // | || [A.4.1] HIT_1   ||
            return "fail:1", wantErr                                                                                 // | || [A.4.1] RET_F1  ||
        }                                                                                                            // | || [A.4.1] END_H1  ||
        return "ok:" + item, nil                                                                                     // | || [A.4.1] RET_FI  ||
    })                                                                                                               // | || [A.4.1] END_RFL ||
    if !errors.Is(failErr, wantErr) || started.Load() != 2 {                                                         // | || [A.4.1] CHK_FCL ||
        t.Fatalf("pool fail-closed baton drifted: err=%v started=%d", failErr, started.Load())                       // | || [A.4.1] FAT_FCL ||
    }                                                                                                                // | || [A.4.1] END_FCL ||
}                                                                                                                    // | || [A.4.1] END_T4  ||
// || | ---[ A.4.2: DAR Fault-Localization Table (DAR_MAP 1..4) ]------------------------------------------------------ | || [A.4.2] DAR_MAP ||
// || | DAR_MAP 1: sec=A.1 -> target=analyze_dry_run | fix=verify cmdAnalyze emits -c -o /dev/null & 17/19 stage counts | || [A.4.2] DAR_1   ||
// || | DAR_MAP 2: sec=A.2 -> target=jobs_flag_guard | fix=keep parsePositiveJobs rejecting <=0 and non-integers (2)    | || [A.4.2] DAR_2   ||
// || | DAR_MAP 3: sec=A.3 -> target=reserve_clamp | fix=keep ProbeHostHeadroomFrom clamping overrides above 3072 MiB   | || [A.4.2] DAR_3   ||
// || | DAR_MAP 4: sec=A.4 -> target=bounded_pool | fix=keep RunBoundedPool atomic work index & fail-closed stop        | || [A.4.2] DAR_4   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Proof Sheet Synthesis (Live VALID / SOUND -> AUDIT --> CLOSING) | Z=0 PROOF_SHEET ]------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes `A.1..A.4` `-race` concurrency tests into one unified Block 4 Proof Sheet.              | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Anchors Block 5 `PROOF_CARD` directly to audited headless/mock-RootFS unit suites.                  | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Records static section states and hands control cleanly across the Audit --> Closing airlock.       | || [A.5] DOC_HOW   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms `omni` respects your desktop's RAM reserve before launching parallel tasks.   : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Drives mock `/proc/meminfo` fixtures across nominal, tight & starving regimes    : || [A.6] INTERMED  ||
// ||   :   and stresses `RunBoundedPool` under `go test -race` with deterministic index ordering and fail-closed stop. : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Non-destructive 4-Section Go `-race` test bench (`go_audit.pkg`)        : || [A.6] ENGINE    ||
// ||   :   locking RAM reserve protection with explicit `DAR_MAP 1..4` localization routes.                            : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]     : Readiness probes `IsConcBenchReady()` & `ConcBenchStatus()` ("READY"/"UNAVAILABLE").       | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT]  : 4 safe-stop T4 positions (`POS_1..POS_4`) & downstream Track 7 `-race` test consumers.     | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]   : `PROOF_CARD` binding + canonical `ConcBenchModuleID` identity constant.                    | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]   : Dual-Audience WHY, `@closing_contract` & 4 witness clauses (`proceed..halt`).              | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS]  : Outward derived 3rd Scripture key (`PENDING` until ALGO-02 mint).                          | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] Epilogue Readiness Probe & Status Handshake | Z=0 PLAY ]----------------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Publishes `IsConcBenchReady()` and `ConcBenchStatus()` gated directly by calipers & governor ready. | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Confirms concurrency test bench invariants without touching files outside `t.TempDir()`.            | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluates `verifyConcBenchCalipers()` and `runner.IsConcurrencyReady()` cleanly.                    | || [C.1] DOC_HOW   ||
// IsConcBenchReady returns true when bench calipers and runner concurrency preflight clear.                         // | || [C.1] DOC_RDY   ||
func IsConcBenchReady() bool {                                                                                       // | || [C.1] FN_RDY    ||
    return verifyConcBenchCalipers() && runner.IsConcurrencyReady()                                                  // | || [C.1] RET_RDY   ||
}                                                                                                                    // | || [C.1] END_RDY   ||
// ConcBenchStatus returns "READY" or "UNAVAILABLE" for verification suite diagnostics.                              // | || [C.1] DOC_STS   ||
func ConcBenchStatus() string {                                                                                      // | || [C.1] FN_STS    ||
    if IsConcBenchReady() {                                                                                          // | || [C.1] IF_RDY    ||
        return "READY"                                                                                               // | || [C.1] RET_OK    ||
    }                                                                                                                // | || [C.1] END_IF    ||
    return "UNAVAILABLE"                                                                                             // | || [C.1] RET_BAD   ||
}                                                                                                                    // | || [C.1] END_STS   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Quad-State T4 Safe-Stop Positions (+1 / 0 / -1 / NULL) | Z=0 T4_SWITCH ]---------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Defines the 4 T4 exit states and downstream consumers for `concurrency_test.go`.                    | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `-race` verification verdicts unambiguous across nominal, tight, starving & failing runs.     | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Maps `+1`, `0`, `-1`, and `NULL` cleanly to `go test -race ./tests/...` pass/fail posture.          | || [C.2] DOC_HOW   ||
// || | - proceed  : +1:PROCEED  ( All 4 concurrency sections pass under `go test -race` with zero disk mutation )      | || [C.2.1] POS_1   ||
// || | - await    : 0:AWAIT     ( Healthy tight/missing meminfo step-down & `--no-tools` standby verified cleanly )    | || [C.2.1] POS_2   ||
// || | - rollback : -1:ROLLBACK ( Failing clamp, pool order drift, or bad-flag escape stops Track 7 gate promotion )   | || [C.2.1] POS_3   ||
// || | - halt     : NULL:HALT   ( Corrupted bench calipers or runner preflight failure locks test triad gate closed )  | || [C.2.1] POS_4   ||
// || | - batons   : internal/runner/concurrency.go | internal/runner/runner.go | `omni test t7` | `omni gate t7`       | ||[C.2.1] CONSUMERS||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card Binding & Module Identity Seal | Z=0 SEAL ]----------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 `PROOF_SHEET` to `PROOF_CARD` and publishes `ConcBenchModuleID`.                      | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Provides deterministic provenance and module identity for Track 7 audits.                           | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - References `A.5` proof verdict and exports constant dot-separated module ID string.                 | || [C.3] DOC_HOW   ||
// || | PROOF_CARD: proof_sheet_ref=A.5 | verdict=+1:PROCEED | validity=VALID | soundness=SOUND | sections=4 | deps=0   | || [C.3] CARD      ||
// ConcBenchModuleID publishes the canonical dot-separated concurrency bench identity.                               // | || [C.3] DOC_ID    ||
const ConcBenchModuleID string = "omnicode.track7.infra.omni.tests.unit.concurrency"                                 // | || [C.3] SEAL_ID   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Tri-Audience WHY, Closing Contract & 4 Witness Clauses | Z=0 COMMIT ]-------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Locks closing commitment contract and all 4 T4 witness statements inside Block 5 Sanctuary.         | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Satisfies `closing.rs` 5/5 `+1:STANDARD` verification and binds outward behavior honestly.          | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Declares closing contract fields (`go_closing.pkg`) and `witness_proceed..witness_halt` clauses.    | || [C.4] DOC_HOW   ||
// ||   + - [ Tri-Audience WHY, @closing_contract & Witness Clauses | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - -+ || [C.4] Z=-1 BOX  ||
// ||   : For Everyday Builders: Confirms all 4 concurrency & memory-limit unit sections stay green before runs ship.   : || [C.4] HUMAN     ||
// ||   : For Intermediate Developers: Drives mock `/proc/meminfo` fixtures & `RunBoundedPool` under `go test -race`.   : || [C.4] INTERMED  ||
// ||   : For Systems Programmers & Consumers: Publishes `IsConcBenchReady`, `ConcBenchStatus` & `ConcBenchModuleID`.   : || [C.4] ENGINE    ||
// ||   : @closing_contract class=go_closing.pkg | audience=tri | schema_tier=standard | archetype=go_closing           : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | t4_positions=4 | third_key=true | zero_deps=true   : || [C.4] CONTR_2   ||
// ||   : @closing_contract+ cgo=false | no_leak=true                                                                   : || [C.4] CONTR_3   ||
// ||   : witness_proceed: All 4 concurrency sections pass under `-race` proving RAM caps & deterministic pool order.   : || [C.4] WIT_PRO   ||
// ||   : witness_await: Tight/starving/missing meminfo regimes step down safely to `j=1` AWAIT posture cleanly.        : || [C.4] WIT_AWT   ||
// ||   : witness_rollback: Invalid `-j` flags, unsupported targets & pool errors fail closed without launching Stage 2.: || [C.4] WIT_RBK   ||
// ||   : witness_halt: Broken bench calipers or concurrency preflight drift lock the triad gate closed cleanly.        : || [C.4] WIT_HLT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// || +---[ C.5: [WITNESS] Outward 3rd Key Witness (Derived from M.7) | Z=-1 SANCTUARY ]--------------------------------+ || [C.5] THIRD_KEY ||
// || | DOC: WHAT - Carries the ALGO-02 derived 3rd Scripture key anchoring outward stewardship to Block 1 M.7.         | || [C.5] DOC_WHAT  ||
// || | DOC: WHY  - Completes the triadic witness chain (`KJV=0 + WEB=+1 -> 3rd Key`) verified by `omnicheck seal`.     | || [C.5] DOC_WHY   ||
// || | DOC: HOW  - Populated deterministically by `omnicheck seal --mint --open` from 2 Cor 8:11 + 2 Cor 13:3.         | || [C.5] DOC_HOW   ||
// ||   + - [ SCRIPTURE:THIRD:KEY | DERIVED FROM BLOCK 1 M.7 WITNESSES ] - - - - - - - - - - - - - - - - - - - - - - - -+ || [C.5] Z=-1 BOX  ||
// ||   : @scripture_third_key Hosea 9:3 (open:WEB) [C91.103[0-+00]]                                                    : || [C.5] THIRD_REF ||
// ||   :   "They won't dwell in Yahweh's land; but Ephraim will return to Egypt, and they will eat unclean food in     : || [C.5] THIRD_TXT ||
// ||   :   Assyria."                                                                                                   : || [C.5] THIRD_TX2 ||
// ||   :   Triadic origin: [C119.26[--+++]] + [C119.138[0+-0-]] -> [C91.103[0-+00]]                                    : || [C.5] ANCHOR    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.5] END       ||
// +======================================================================================================================+===================+
