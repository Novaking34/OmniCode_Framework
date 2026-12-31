// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Baton & DAG 4-Section Unit Test Suite  | [Z:+1] METADATA || [Z:+1] METADATA ||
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
// || | @file          <TRACK 7> : {Toolchain, Validation, Ops & Publishing}/infra/omni/tests/unit/baton_test.go        | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track7.infra.omni.tests.unit.baton                                                      | || [M.2] ID        ||
// || | @group         track7.infra.omni                                                                                | || [M.2] GROUP     ||
// || | @layer         Track 7 Layer 3 - Toolchain Go Verification Bench                                                | || [M.2] LAYER     ||
// || | @archetype     go_pkg | operational | cgo_disabled | std_only | zero_deps | tier_1_working                      | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> <unit_bench> [ go_test_baton ] | Option A 143+1 LF = 144 B                              | || [M.2] ONTOLOGY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.3] LIFECYCLE ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-20                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-31                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 7 Autonomic Toolchain Conductor (`omni`)                                          | || [M.4] SYSTEM    ||
// || | @role          Verify Two-Rail Digests, Track 0 DAG, 14 Track 7 Rungs, Slice Batons & Freshness Ledger Bounds   | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; 5/5 +1:STANDARD Target)                                       | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | Go 1.26.8 stdlib-only (`testing`) | `-race` verified | static                        | || [M.5] PROFILE   ||
// || | @scale         O(V + E) in-memory + live read-only Track 0 DAG & `t.TempDir()` ledger round-trip verification   | || [M.5] SCALE     ||
// || | @format        go_unit_suite                                                                                    | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-trit <=> Option A 143+1 LF = 144 B                                 | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=16 | IDEAL=64 | MAX=256                                                     | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain lang:go pkg:tests_unit four_section:true baton:dag cgo:false                    | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: internal/runner/baton.go + workspace | out: `go test -race ./tests/...`                      | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; 80 banner).    | || [M.6] INVAR 1   ||
// || |                2. Strictly Go stdlib (`testing`, `sync`) -- zero external assertion packages.                   | || [M.6] INVAR 2   ||
// || |                3. Executes 4-Section `-race` tests using `t.TempDir()` without mutating tracked repo files.     | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Exodus 20:20                                                                                   : || [KJV 0] ANCHOR  ||
// ||   :   "And Moses said unto the people, Fear not: for God is come to prove you, and that his fear may be before    : || [KJV 0] TXT     ||
// ||   :   your faces, that ye sin not." [C8.127[00+-0]]                                                               : || [KJV 0] TXT+    ||
// ||   : @scripture_web Proverbs 4:25                                                                                  : || [WEB +1] LIGHT  ||
// ||   :   "Let your eyes look straight ahead. Fix your gaze directly before you." [C67.238[+++00]]                    : || [WEB +1] TXT    ||
// ||   :   Coordinates: [C8.127[00+-0]] (Exodus 20:20) | [C67.238[+++00]] (Proverbs 4:25) dual-witness anchor          : || [M.7] ANCHOR    ||
// ||   : @principle     Directed proof tests verify acyclic closures straight ahead without stale baton drift.         : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:185620af75192bab3c30b0ad:458e88caa091d5236f3ff764c0957de1eddba5d693a44bec      : || [SEAL] ALGO-02  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Proves the earned baton cache catches real code changes, ignores harmless comment or : || [M.8] HUMAN     ||
// ||   :     seal remints, and forces a fresh live check once the 12-reuse ceiling is reached.                         : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Verifies 14 Track 7 test rungs (`omnicheck`, `omniscaffold`, 4 Go modules),    : || [M.8] INTERMED  ||
// ||   :     9 Rust slices, 6 module slices, live Track 0 DAG closures, and `BatonLedger` `-race` persistence.         : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Exercises `BuildTrack0DAG` against live Track 0 headers, synthetic    : || [M.8] ENGINE    ||
// ||   :     cycles, corrupted TOML ledgers, concurrent `-race` reuse increments & `--dry-run verify` CLI plans.       : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=go_metadata.pkg | modules=10 | tags=24 | seal=V2 | zero_deps=true | no_leak=true : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard                                                       : || [M.9] CONTR_2   ||
// ||   : Identity, 4-Section `-race` baton bench & ALGO-02 witness locked; yielding Static Hemisphere X to Block 2.    : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | BATON TEST PINS & IMPORTS        | [Z:+1] OPENING  || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Imports | O.2 Fixtures | O.3 Geometry Pins | O.4 Corridor | O.5..6 Gate         || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Baton Bench Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]---------------------+ || [REQ] O.0 INDEX ||
// || | - [class]  go_opening.pkg : Sibling `package omni_test` suite proving two-rail hashing, DAG & ledger bounds.    | || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] Package & Imports  : Pure Go stdlib (`testing`, `sync`, `os`, `strings`) + `runner`/`workspace`| || [O.0] ITEM_1    ||
// || | - [O.2]    [REQ] Sample Fixtures    : Deterministic reuse-ceiling & sample key constants for temp-dir benches.  | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Geometry & Rev     : Immutable Rev 5 & 16-bit/8-trit ladder constants matching `baton.go`.     | || [O.0] ITEM_3    ||
// || | - [O.4]    Elastic Corridor         : MIN=16 / IDEAL=64 / MAX=256 bounds for Block 4 triad verification.        | || [O.0] ITEM_4    ||
// || | - [O.5..6] Tri-Aud & Intake Gate    : Everyday + Intermediate + Senior/CPI-SI model & `@intake_posture` gate.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Package Identity & Pure Go Stdlib Test Imports | Z=0 THRESHOLD ]---------------------------------------+ || [REQ] O.1 IMPORT||
// || | DOC: WHAT - Joins `package omni_test` with Go stdlib `testing`, `sync`, `os`, `strings` & internal packages.    | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps unit tests 100% dependency-free, race-detector-clean & isolated from `omni_test.go`.          | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Imports only Go standard library packages plus `runner` and `workspace` under test.                 | || [O.1] DOC_HOW   ||
package omni_test                                                                                                    // | || [O.1] PKG_DECL  ||
import (                                                                                                             // | || [O.1] IMP_OPEN  ||
    "errors"                                                                                                         // | || [O.1] STD_ERR   ||
    "os"                                                                                                             // | || [O.1] STD_OS    ||
    "path/filepath"                                                                                                  // | || [O.1] STD_PATH  ||
    "slices"                                                                                                         // | || [O.1] STD_SLC   ||
    "strings"                                                                                                        // | || [O.1] STD_STR   ||
    "sync"                                                                                                           // | || [O.1] STD_SYNC  ||
    "testing"                                                                                                        // | || [O.1] STD_TST   ||
    "omnicode/track7/infra/omni/internal/runner"                                                                     // | || [O.1] INT_RUN   ||
    "omnicode/track7/infra/omni/internal/workspace"                                                                  // | || [O.1] INT_WS    ||
)                                                                                                                    // | || [O.1] IMP_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Baton Bench Fixture Constants | Z=0 FIXTURES ]---------------------------------------------------------+ || [O.2] CONSTS    ||
// || | DOC: WHAT - Locks deterministic test reuse ceiling and sample baton key prefix for `t.TempDir()` ledger tests.  | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps ceiling tests fast (`max=3`) without waiting 12 runs or touching `target/`.                   | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Declares immutable fixture constants consumed across Block 4 Sections 1..4.                         | || [O.2] DOC_HOW   ||
const (                                                                                                              // | || [O.2] F_BEG     ||
    benchBatonMaxReuses int    = 3                                                                                   // | || [O.2] MAX_3     ||
    benchSampleKey      string = "t0:stage1:fs/c_fs_test.c"                                                          // | || [O.2] KEY_FS    ||
)                                                                                                                    // | || [O.2] F_END     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Option A Geometry & ABI Revision Pins | Z=0 PINS ]-------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Pins Rev 5 & 16-bit/8-trit ladder constants matching `baton.go` and `concurrency_test.go`.          | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives Block 4 `verifyBatonBenchCalipers()` exact compile-time anchors for drift detection.          | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Declares exported uint32 constants checked inside Section 1 unit verification.                      | || [O.3] DOC_HOW   ||
const (                                                                                                              // | || [O.3] P_BEG     ||
    BatonBenchInterfaceRev uint32 = 5                                                                                // | || [O.3] REV5      ||
    BatonBenchWordMinBits  uint32 = 16                                                                               // | || [O.3] BIT_MIN   ||
    BatonBenchTritMinLanes uint32 = 8                                                                                // | || [O.3] TRT_MIN   ||
)                                                                                                                    // | || [O.3] P_END     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Elastic Fallback Corridor (MIN / IDEAL / MAX) | Z=0 ENVELOPE ]-----------------------------------------+ || [O.4] ENVELOPE  ||
// || | DOC: WHAT - Declares MIN=16, IDEAL=64 & MAX=256 corridor constants for Block 4 triad verification.              | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps sibling test bench audit bounds uniform across `tests/unit/`.                                 | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Sets immutable corridor pins checked by `batonBenchTriadGate()`.                                    | || [O.4] DOC_HOW   ||
const (                                                                                                              // | || [O.4] E_BEG     ||
    BatonBenchFallbackMinCap uint32 = 16                                                                             // | || [O.4] MIN=16    ||
    BatonBenchIdealCap       uint32 = 64                                                                             // | || [O.4] IDEAL=64  ||
    BatonBenchMaxCap         uint32 = 256                                                                            // | || [O.4] MAX=256   ||
)                                                                                                                    // | || [O.4] E_END     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Tests the baton ledger inside throwaway temp folders while reading real Track 0 headers: || [O.5] HUMAN     ||
// ||   :   read-only to confirm dependency tracking stays sharp before running real builds or analyzers.               : || [O.5] HUMAN+    ||
// ||   : For Intermediate Developers: Pins reuse fixtures (`max=3`), sample keys, and calipers in Block 2 before       : || [O.5] INTERMED  ||
// ||   :   Block 4 verifies 14 Track 7 test rungs, 6 module slices, live Track 0 DAGs, and `-race` ledger persistence. : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Pins pure stdlib imports and corridor calipers ahead of Block 3 helpers : || [O.5] ENGINE    ||
// ||   :   and Block 4 four-section `-race` verification suites (`TestBatonSec1..TestBatonSec4`).                      : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=go_opening.pkg | archetype=operational | zero_deps=true | cgo=false | wx_safe=true      : || [O.6] POSTURE   ||
// ||   : @intake_posture+ python=false | width_ceiling=143 | record_bytes=144 | no_leak=true | audience=tri            : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ schema_tier=standard                                                                         : || [O.6] POSTURE2  ||
// ||   : Equilibrium Confirmed: Fixture pins, calipers & stdlib imports locked cleanly ahead of Block 3 helpers.       : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Track 0 Read-Only Fixture Helper         | [Z:+1] BODY     || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org | [B.1] Live Track 0 Locator | [B.2] WHY & Body Contract                                    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart & Fixture Flow (class=go_test | B.0 -> B.1..B.2) | Z=0 NAVIGATION MAP ]-------------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square] Live Track 0 Locator : `locateTrack0Dir()` resolves real Track 0 root read-only via workspace. | || [B.0] ITEM_1    ||
// || | - [B.2] {Circle} WHY & Body Contract  : Isolation guarantee yielding cleanly to Block 4 4-Section `-race` bench.| || [B.0] ITEM_2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Read-Only Track 0 Root Locator | Z=0 FIXTURES ]-----------------------------------------------+ || [B.1] FIXTURES  ||
// || | DOC: WHAT - Discovers the live Track 0 directory read-only using `workspace.DiscoverWorkspaceSnapshot(".")`.    | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Lets DAG unit tests verify real `include/bedrock/` closures without hardcoding host paths.          | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Calls `workspace.DiscoverWorkspaceSnapshot` and extracts `"t0"` cleanly via `t.Helper()`.           | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Read-Only Track 0 Root Lookup (`locateTrack0Dir`) ]------------------------------------------------ | || [B.1.1] LOCATE  ||
func locateTrack0Dir(t *testing.T) string {                                                                          // | || [B.1.1] FN_LOC  ||
    t.Helper()                                                                                                       // | || [B.1.1] HELPER  ||
    _, tracks, err := workspace.DiscoverWorkspaceSnapshot(".")                                                       // | || [B.1.1] SNAP_WS ||
    if err != nil {                                                                                                  // | || [B.1.1] CHK_ERR ||
        t.Fatalf("DiscoverWorkspaceSnapshot failed: %v", err)                                                        // | || [B.1.1] FAT_ERR ||
    }                                                                                                                // | || [B.1.1] END_ERR ||
    for _, td := range tracks {                                                                                      // | || [B.1.1] LP_TRK  ||
        if td.ID == "t0" {                                                                                           // | || [B.1.1] HIT_T0  ||
            return td.AbsPath                                                                                        // | || [B.1.1] RET_T0  ||
        }                                                                                                            // | || [B.1.1] END_T0  ||
    }                                                                                                                // | || [B.1.1] END_LP  ||
    t.Fatal("track 0 directory not found in workspace snapshot")                                                     // | || [B.1.1] FAT_MS  ||
    return ""                                                                                                        // | || [B.1.1] RET_EMP ||
}                                                                                                                    // | || [B.1.1] END_LOC ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// ||   + - [ B.2: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.2] Z=-1 BOX  ||
// ||   : For Everyday Builders: Reads real Track 0 headers without changing a byte and puts test ledgers in temp dirs. : || [B.2] HUMAN     ||
// ||   : For Intermediate Developers: Resolves live Track 0 directories read-only in Block 3 so Block 4 unit tests     : || [B.2] INTERMED  ||
// ||   :   verify 14 Track 7 rungs, 6 module slices, cycle rejection & freshness expiry without mutating tracked files.: || [B.2] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep `go_body.pkg` test fixture boundary isolating helper lookups   : || [B.2] ENGINE    ||
// ||   :   ahead of Block 4 four-section `-race` verification suites (`TestBatonSec1..TestBatonSec4`).                 : || [B.2] ENGINE+   ||
// ||   : @body_contract class=go_body.pkg | archetype=operational | cgo=false | zero_deps=true | no_leak=true          : || [B.2] CONTRACT  ||
// ||   : @body_contract+ audience=tri | schema_tier=standard | subsections=1                                           : || [B.2] CONTRACT+ ||
// ||   : Fixture helper sealed inside 143+1 cols; yielding cleanly to Block 4 Four-Section Baton Bench.                : || [B.2] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.2] FLOOR     ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Baton 4-Section Bench  | [Z:+1] AUDIT    || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | A.1 Always | A.2 Never | A.3 Assert | A.4 Emerge+DAR | A.5 Proof | A.6 WHY             || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Baton 4-Section Unit Bench (class=go_audit.pkg | A.0->A.1..A.6) | Z=0 BENCH ]---------------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Always Pass  : `verifyBatonBenchCalipers()` + `TestBatonSec1AlwaysPassDAGAndDryRun`.         | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] Never Fail   : `TestBatonSec2NeverFailCyclesAndCorruptLedger` traps cycles & garbage TOML.   | || [A.0] ITEM_2    ||
// || | - [A.3] [ASSERT]   Assertions   : `TestBatonSec3*` checks two-rail digests, 14 Track 7 rungs & 6 module slices. | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   Triad & DAR  : `TestBatonSec4EmergenceConcurrentLedgerAndTriad` + `DAR_MAP 1..4`.            | || [A.0] ITEM_4    ||
// || | - [A.5] [PROOF]    Proof Sheet  : Synthesized VALID / SOUND proof record handed across Audit --> Closing.       | || [A.0] ITEM_5    ||
// || | - [A.6] [WHY]      Contract     : Tri-Audience WHY & `@audit_contract` (`class=go_audit.pkg`, `no_leak=true`).  | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Live Track 0 DAG Closures & Dry-Run) | Z=0 ALWAYS_PASS ]-------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Verifies calipers, `IsBatonReady()`, live Track 0 acyclic DAG closures & `--dry-run verify` plan.   | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Confirms `c_fs_test.c` closure includes `fs/zone.h` while `c_time_test.c` does NOT depend on `fs/`. | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Builds live `Track0DAG`, checks transitive memberships & runs `captureExecute("--dry-run", ...)`.   | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Calipers & Section 1 Always-Pass Verification ]---------------------------------------------------- | || [A.1.1] SEC1    ||
func verifyBatonBenchCalipers() bool {                                                                               // | || [A.1.1] FN_CAL  ||
    return BatonBenchInterfaceRev == 5 &&                                                                            // | || [A.1.1] REV_PIN ||
        (BatonBenchWordMinBits/2) == BatonBenchTritMinLanes &&                                                       // | || [A.1.1] LAD_PIN ||
        BatonBenchFallbackMinCap > 0 &&                                                                              // | || [A.1.1] MIN_NZ  ||
        BatonBenchFallbackMinCap <= BatonBenchIdealCap &&                                                            // | || [A.1.1] MID_PIN ||
        BatonBenchIdealCap <= BatonBenchMaxCap                                                                     // ==| || [A.1.1] MAX_PIN ||
}                                                                                                                    // | || [A.1.1] CAL_END ||
// TestBatonSec1AlwaysPassDAGAndDryRun verifies readiness, live Track 0 DAG & verify dry-run.                        // | || [A.1.1] DOC_T1  ||
func TestBatonSec1AlwaysPassDAGAndDryRun(t *testing.T) {                                                             // | || [A.1.1] FN_T1   ||
    if !verifyBatonBenchCalipers() {                                                                                 // | || [A.1.1] CHK_CAL ||
        t.Fatal("baton bench calipers drifted")                                                                      // | || [A.1.1] FAT_CAL ||
    }                                                                                                                // | || [A.1.1] END_CAL ||
    if !runner.IsBatonReady() || runner.BatonStatus() != "READY" {                                                   // | || [A.1.1] CHK_RDY ||
        t.Fatal("runner baton engine not READY")                                                                     // | || [A.1.1] FAT_RDY ||
    }                                                                                                                // | || [A.1.1] END_RDY ||
    t0Dir := locateTrack0Dir(t)                                                                                      // | || [A.1.1] GET_T0  ||
    dag, err := runner.BuildTrack0DAG(t0Dir)                                                                         // | || [A.1.1] BLD_DAG ||
    if err != nil {                                                                                                  // | || [A.1.1] CHK_DAG ||
        t.Fatalf("BuildTrack0DAG failed on live Track 0: %v", err)                                                   // | || [A.1.1] FAT_DAG ||
    }                                                                                                                // | || [A.1.1] END_DAG ||
    if dag.HeaderCount < 35 || dag.UnitCount < 15 {                                                                  // | || [A.1.1] CHK_CNT ||
        t.Fatalf("unexpected Track 0 DAG counts: headers=%d units=%d",                                               // | || [A.1.1] FAT_CNT ||
            dag.HeaderCount, dag.UnitCount)                                                                          // | || [A.1.1] FAT_CN2 ||
    }                                                                                                                // | || [A.1.1] END_CNT ||
    fsCl := dag.Closure["tests/unit/bedrock/fs/c_fs_test.c"]                                                         // | || [A.1.1] CL_FS   ||
    tmCl := dag.Closure["tests/unit/bedrock/time/c_time_test.c"]                                                     // | || [A.1.1] CL_TM   ||
    if !slices.Contains(fsCl, "include/bedrock/fs/zone.h") ||                                                        // | || [A.1.1] CK_FS1  ||
        !slices.Contains(fsCl, "include/bedrock/prelude/bytes.h") {                                                  // | || [A.1.1] CK_FS2  ||
        t.Fatalf("c_fs_test.c closure missing fs/zone.h or prelude/bytes.h: %v", fsCl)                               // | || [A.1.1] FT_FS   ||
    }                                                                                                                // | || [A.1.1] EN_FS   ||
    if slices.Contains(tmCl, "include/bedrock/fs/zone.h") {                                                          // | || [A.1.1] CK_TM   ||
        t.Fatalf("c_time_test.c unexpectedly depends on fs/zone.h: %v", tmCl)                                        // | || [A.1.1] FT_TM   ||
    }                                                                                                                // | || [A.1.1] EN_TM   ||
    vPlan := captureExecute("--dry-run", "verify", "t0")                                                             // | || [A.1.1] RUN_VP  ||
    if vPlan.Code != runner.ExitProceed || !strings.Contains(vPlan.Stdout, "OMNI [verify t0]") {                     // | || [A.1.1] CHK_VP  ||
        t.Fatalf("dry-run verify t0 bad: code=%d out=%s err=%s",                                                     // | || [A.1.1] FAT_VP  ||
            vPlan.Code, vPlan.Stdout, vPlan.Stderr)                                                                  // | || [A.1.1] FAT_VP2 ||
    }                                                                                                                // | || [A.1.1] END_VP  ||
    bSt := captureExecute("baton", "status")                                                                         // | || [A.1.1] RUN_BS  ||
    if bSt.Code != runner.ExitProceed || !strings.Contains(bSt.Stdout, "BatonLedger:") {                             // | || [A.1.1] CHK_BS  ||
        t.Fatalf("baton status bad: code=%d out=%s err=%s", bSt.Code, bSt.Stdout, bSt.Stderr)                        // | || [A.1.1] FAT_BS  ||
    }                                                                                                                // | || [A.1.1] END_BS  ||
}                                                                                                                    // | || [A.1.1] END_T1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Cycle Rejection, Corrupt Ledger & Bad Flags) | Z=0 NEVER_FAIL ]-----+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Rejects synthetic 3-node include cycles, falls safe on corrupt TOML ledgers & blocks bad subcmds.   | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures circular headers halt immediately and malformed cache files never crash or false-pass.      | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Exercises `BuildIncludeDAGFromMap`, `LoadBatonLedgerAt` & `captureExecute("baton", "bogus")`.       | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Adversarial Cycle & Corrupted Ledger Rejection Verification ]-------------------------------------- | || [A.2.1] SEC2    ||
// TestBatonSec2NeverFailCyclesAndCorruptLedger validates cycle errors & corrupt-ledger fallback.                    // | || [A.2.1] DOC_T2  ||
func TestBatonSec2NeverFailCyclesAndCorruptLedger(t *testing.T) {                                                    // | || [A.2.1] FN_T2   ||
    cyc := map[string][]byte{                                                                                        // | || [A.2.1] CYC_M   ||
        "include/bedrock/x.h": []byte("#include \"bedrock/y.h\"\n"),                                                 // | || [A.2.1] CYC_X   ||
        "include/bedrock/y.h": []byte("#include \"bedrock/z.h\"\n"),                                                 // | || [A.2.1] CYC_Y   ||
        "include/bedrock/z.h": []byte("#include \"bedrock/x.h\"\n"),                                                 // | || [A.2.1] CYC_Z   ||
    }                                                                                                                // | || [A.2.1] CYC_E   ||
    if _, err := runner.BuildIncludeDAGFromMap("", cyc); err == nil {                                                // | || [A.2.1] CHK_CYC ||
        t.Fatal("expected cycle error for x -> y -> z -> x include loop")                                            // | || [A.2.1] FAT_CYC ||
    }                                                                                                                // | || [A.2.1] END_CYC ||
    tmp := t.TempDir()                                                                                               // | || [A.2.1] MK_TMP  ||
    badPath := filepath.Join(tmp, "ledger.toml")                                                                     // | || [A.2.1] BAD_PTH ||
    if err := os.WriteFile(badPath, []byte("[[[broken\ndigest = not_64_hex\n"), 0o644); err != nil {                 // | || [A.2.1] WR_BAD  ||
        t.Fatal(err)                                                                                                 // | || [A.2.1] FAT_WRB ||
    }                                                                                                                // | || [A.2.1] END_WRB ||
    ldg := runner.LoadBatonLedgerAt(badPath, benchBatonMaxReuses)                                                    // | || [A.2.1] LD_BAD  ||
    tot, _, _ := ldg.Summary()                                                                                       // | || [A.2.1] SUM_BAD ||
    if tot != 0 {                                                                                                    // | || [A.2.1] CHK_0   ||
        t.Fatalf("corrupt ledger should fail safe to 0 entries, got %d", tot)                                        // | || [A.2.1] FAT_0   ||
    }                                                                                                                // | || [A.2.1] END_0   ||
    badCmd := captureExecute("baton", "not-a-subcmd")                                                                // | || [A.2.1] RUN_BC  ||
    if badCmd.Code != runner.ExitRollback {                                                                          // | || [A.2.1] CHK_BC  ||
        t.Fatalf("expected ExitRollback for unknown baton subcommand, got %d", badCmd.Code)                          // | || [A.2.1] FAT_BC  ||
    }                                                                                                                // | || [A.2.1] END_BC  ||
}                                                                                                                    // | || [A.2.1] END_T2  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Live Assertions (Two-Rail Invariance & Reuse Ceiling) | Z=0 ASSERT ]--------------+ || [A.3] ASSERT    ||
// || | DOC: WHAT - Tests comment/seal semantic invariance, Rust lifetime safety, string retention & reuse ceiling.     | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Proves Ring 0 sees raw byte edits while compiled suites ignore Option-A comments until real changes.| || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Runs `RawBytesDigest`, `SemanticCodeDigest` & `Save`/`LoadBatonLedgerAt` round-trips in `TempDir`.  | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Two-Rail Hashing, Rust Lifetime & Freshness Ceiling Assertions ]----------------------------------- | || [A.3.1] SEC3    ||
// TestBatonSec3InvariantsTwoRailDigestsAndFreshness proves two-rail semantics & reuse ceiling.                      // | || [A.3.1] DOC_T3  ||
func TestBatonSec3InvariantsTwoRailDigestsAndFreshness(t *testing.T) {                                               // | || [A.3.1] FN_T3   ||
    sealHdr := "// @scripture" + "_seal "                                                                            // | || [A.3.1] SL_HDR  ||
    rs1 := []byte(sealHdr + "OLD\nfn f<'a>(s: &'a str) -> &'a str { \"// keep\" } // [TAG1]\n")                      // | || [A.3.1] RS_1    ||
    rs2 := []byte(sealHdr + "NEW\nfn f<'a>(s: &'a str) -> &'a str { \"// keep\" } // [TAG2]\n")                      // | || [A.3.1] RS_2    ||
    rs3 := []byte(sealHdr + "OLD\nfn f<'a>(s: &'a str) -> &'a str { \"// mut!\" } // [TAG1]\n")                      // | || [A.3.1] RS_3    ||
    if runner.RawBytesDigest(rs1) == runner.RawBytesDigest(rs2) {                                                    // | || [A.3.1] CHK_RAW ||
        t.Fatal("raw rail failed to detect seal/comment edit")                                                       // | || [A.3.1] FAT_RAW ||
    }                                                                                                                // | || [A.3.1] END_RAW ||
    if runner.SemanticCodeDigest(rs1) != runner.SemanticCodeDigest(rs2) {                                            // | || [A.3.1] CHK_SEM ||
        t.Fatal("semantic rail falsely invalidated on comment/seal edit with Rust lifetimes")                        // | || [A.3.1] FAT_SEM ||
    }                                                                                                                // | || [A.3.1] END_SEM ||
    if runner.SemanticCodeDigest(rs1) == runner.SemanticCodeDigest(rs3) {                                            // | || [A.3.1] CHK_STR ||
        t.Fatal("semantic rail failed to detect string literal change containing //")                                // | || [A.3.1] FAT_STR ||
    }                                                                                                                // | || [A.3.1] END_STR ||
    tmp := t.TempDir()                                                                                               // | || [A.3.1] MK_TMP  ||
    lp := filepath.Join(tmp, "test_batons", "ledger.toml")                                                           // | || [A.3.1] L_PATH  ||
    ldg := runner.LoadBatonLedgerAt(lp, benchBatonMaxReuses)                                                         // | || [A.3.1] NEW_LDG ||
    dig := runner.SemanticCodeDigest(rs1)                                                                            // | || [A.3.1] DIG_1   ||
    ldg.Mint(benchSampleKey, dig, "semantic", 42)                                                                    // | || [A.3.1] DO_MNT  ||
    if err := ldg.Save(); err != nil {                                                                               // | || [A.3.1] DO_SAV  ||
        t.Fatalf("ledger Save failed: %v", err)                                                                      // | || [A.3.1] FAT_SAV ||
    }                                                                                                                // | || [A.3.1] END_SAV ||
    reloaded := runner.LoadBatonLedgerAt(lp, benchBatonMaxReuses)                                                    // | || [A.3.1] RELOAD  ||
    for step := 1; step <= benchBatonMaxReuses; step++ {                                                             // | || [A.3.1] LP_REU  ||
        hit, cnt, lim := reloaded.CheckAndTouch(benchSampleKey, dig, false)                                          // | || [A.3.1] DO_CAT  ||
        if !hit || cnt != step || lim != benchBatonMaxReuses {                                                       // | || [A.3.1] CHK_HIT ||
            t.Fatalf("reuse %d expected hit=%d/%d, got hit=%t %d/%d",                                                // | || [A.3.1] FAT_HIT ||
                step, step, benchBatonMaxReuses, hit, cnt, lim)                                                      // | || [A.3.1] FAT_HT2 ||
        }                                                                                                            // | || [A.3.1] END_HIT ||
    }                                                                                                                // | || [A.3.1] END_LPR ||
    if hit, _, _ := reloaded.CheckAndTouch(benchSampleKey, dig, false); hit {                                        // | || [A.3.1] CHK_CEI ||
        t.Fatal("baton did not expire after reaching max_reuses ceiling")                                            // | || [A.3.1] FAT_CEI ||
    }                                                                                                                // | || [A.3.1] END_CEI ||
    reloaded.Mint(benchSampleKey, dig, "semantic", 17)                                                               // | || [A.3.1] REMINT  ||
    if hit, _, _ := reloaded.CheckAndTouch(benchSampleKey, dig, true); hit {                                         // | || [A.3.1] CHK_FRC ||
        t.Fatal("force=true did not bypass baton cache")                                                             // | || [A.3.1] FAT_FRC ||
    }                                                                                                                // | || [A.3.1] END_FRC ||
}                                                                                                                    // | || [A.3.1] END_T3  ||
// TestBatonSec3Track7RungConeIsolation proves single-cone Track 7 rung & 6-slice baton isolation.                   // | || [A.3.1] DOC_T7I ||
func TestBatonSec3Track7RungConeIsolation(t *testing.T) {                                                            // | || [A.3.1] FN_T7I  ||
    rungs := runner.Track7TestRungs()                                                                                // | || [A.3.1] GET_T7R ||
    if len(rungs) != 14 || rungs[0].Label != "rust_lib" ||                                                           // | || [A.3.1] CHK_T7L ||
        rungs[7].Label != "rust_sys_auditors" || rungs[8].Label != "rust_scaffold" ||                                // | || [A.3.1] CHK_T72 ||
        rungs[9].Ladder != "go" || rungs[13].Label != "go_pdf_race" {                                                // | || [A.3.1] CHK_T73 ||
        t.Fatalf("unexpected Track 7 test rung order: %+v", rungs)                                                   // | || [A.3.1] FAT_T7L ||
    }                                                                                                                // | || [A.3.1] END_T7L ||
    ws := t.TempDir()                                                                                                // | || [A.3.1] T7_TMP  ||
    t7 := filepath.Join(ws, "t7")                                                                                    // | || [A.3.1] T7_DIR  ||
    wr := func(rel, body string) {                                                                                   // | || [A.3.1] T7_WR   ||
        p := filepath.Join(ws, filepath.FromSlash(rel))                                                              // | || [A.3.1] T7_WP   ||
        if err := os.MkdirAll(filepath.Dir(p), 0o755); err != nil {                                                  // | || [A.3.1] T7_MK   ||
            t.Fatal(err)                                                                                             // | || [A.3.1] T7_FMK  ||
        }                                                                                                            // | || [A.3.1] T7_EMK  ||
        if err := os.WriteFile(p, []byte(body), 0o644); err != nil {                                                 // | || [A.3.1] T7_WF   ||
            t.Fatal(err)                                                                                             // | || [A.3.1] T7_FWF  ||
        }                                                                                                            // | || [A.3.1] T7_EWF  ||
    }                                                                                                                // | || [A.3.1] END_WR  ||
    wr(".cargo/config.toml", "[build]\ntarget-dir = \"target\"\n")                                                   // | || [A.3.1] F_CFG   ||
    wr("README.adoc", "= OmniCode\n")                                                                                // | || [A.3.1] F_RDM   ||
    wr("Makefile", "# hub v1\n")                                                                                     // | || [A.3.1] F_MK    ||
    wr("t7/validator/omnicheck/Cargo.toml", "[package]\nname = \"omnicheck\"\n")                                     // | || [A.3.1] F_CRG   ||
    wr("t7/validator/omnicheck/build.rs", "fn main() {}\n")                                                          // | || [A.3.1] F_BLD   ||
    wr("t7/validator/omnicheck/src/registry.toml", "rung_mask = 2047\n")                                             // | || [A.3.1] F_REG   ||
    wr("t7/validator/rules/r.toml", "k = 1\n")                                                                       // | || [A.3.1] F_RUL   ||
    wr("t7/validator/templates/t.toml", "v = 1\n")                                                                   // | || [A.3.1] F_TPL   ||
    wr("t7/validator/ledger/scripture_hash_ledger.toml", "version = 2\n")                                            // | || [A.3.1] F_LDG   ||
    wr("t7/validator/omnicheck/src/error/mod.rs", "pub fn e() -> u8 { 1 }\n")                                        // | || [A.3.1] F_SERR  ||
    wr("t7/validator/omnicheck/src/common/mod.rs", "pub fn cm() -> u8 { 1 }\n")                                      // | || [A.3.1] F_SCMN  ||
    wr("t7/validator/omnicheck/src/core.rs", "pub fn cr() -> u8 { 1 }\n")                                            // | || [A.3.1] F_SCOR  ||
    wr("t7/validator/omnicheck/src/rules/mod.rs", "pub fn rl() -> u8 { 1 }\n")                                       // | || [A.3.1] F_SRUL  ||
    wr("t7/validator/omnicheck/src/scripture/mod.rs", "pub fn sc() -> u8 { 1 }\n")                                   // | || [A.3.1] F_SSCR  ||
    wr("t7/validator/omnicheck/src/fmt/mod.rs", "pub fn fm() -> u8 { 1 }\n")                                         // | || [A.3.1] F_SFMT  ||
    wr("t7/validator/omnicheck/src/auditors/framework/mod.rs", "pub fn fw() -> u8 { 1 }\n")                          // | || [A.3.1] F_SFW   ||
    wr("t7/validator/omnicheck/src/auditors/languages/mod.rs", "pub fn lg() -> u8 { 1 }\n")                          // | || [A.3.1] F_SLG   ||
    wr("t7/validator/omnicheck/src/auditors/track/mod.rs", "pub fn tr() -> u8 { 1 }\n")                              // | || [A.3.1] F_STR   ||
    wr("t7/validator/omnicheck/src/auditors/mod.rs", "pub fn au() -> u8 { 1 }\n")                                    // | || [A.3.1] F_SAUD  ||
    wr("t7/validator/omnicheck/src/cli/mod.rs", "pub fn cl() -> u8 { 1 }\n")                                         // | || [A.3.1] F_SCLI  ||
    wr("t7/validator/omnicheck/src/lib.rs", "/// doc1\n// note1\npub fn a() -> i32 { 1 }\n")                         // | || [A.3.1] F_LIB   ||
    wr("t7/validator/omnicheck/src/main.rs", "fn main() {}\n")                                                       // | || [A.3.1] F_MAIN  ||
    wr("t7/validator/omnicheck/tests/common/mod.rs", "pub fn h() {}\n")                                              // | || [A.3.1] F_CMN   ||
    wr("t7/validator/omnicheck/tests/unit/u.rs", "fn u() { assert_eq!(1, 1); }\n")                                   // | || [A.3.1] F_UNT   ||
    wr("t7/validator/omnicheck/tests/functional/f.rs", "fn f() {}\n")                                                // | || [A.3.1] F_FNC   ||
    wr("t7/validator/omnicheck/tests/integrated/i.rs", "fn i() {}\n")                                                // | || [A.3.1] F_INT   ||
    sysMain := "mod cli; mod rules; mod fmt; mod auditors;\n"                                                        // | || [A.3.1] F_SMNS  ||
    wr("t7/validator/omnicheck/tests/system/main.rs", sysMain)                                                       // | || [A.3.1] F_SMN   ||
    wr("t7/validator/omnicheck/tests/system/cli/mod.rs", "fn c() {}\n")                                              // | || [A.3.1] F_SCL   ||
    wr("t7/validator/omnicheck/tests/system/rules/rules.rs", "fn r() {}\n")                                          // | || [A.3.1] F_SRL   ||
    wr("t7/validator/omnicheck/tests/system/fmt/mod.rs", "fn fm() {}\n")                                             // | || [A.3.1] F_SFM   ||
    wr("t7/validator/omnicheck/tests/system/auditors/auditors.rs", "fn a() {}\n")                                    // | || [A.3.1] F_SAU   ||
    wr("t7/infra/omni/go.mod", "module test/omni\n")                                                                 // | || [A.3.1] F_GMD   ||
    wr("t7/infra/omni/internal/runner/foo.go", "package runner\nfunc Foo() int { return 1 }\n")                      // | || [A.3.1] F_GOF   ||
    wr("t7/validator/omniscaffold/Cargo.toml", "[package]\nname = \"omniscaffold\"\n")                               // | || [A.3.1] F_SFCG  ||
    wr("t7/validator/omniscaffold/src/lib.rs", "pub fn s() -> u8 { 1 }\n")                                           // | || [A.3.1] F_SFLB  ||
    wr("t7/infra/links/go.mod", "module test/links\n")                                                               // | || [A.3.1] F_LKMD  ||
    wr("t7/infra/links/internal/atlas/a.go", "package atlas\nfunc A() int { return 1 }\n")                           // | || [A.3.1] F_LKGO  ||
    wr("t7/infra/bridge/go.mod", "module test/bridge\n")                                                             // | || [A.3.1] F_BRMD  ||
    wr("t7/publishing/pdf_pipeline/go.mod", "module test/pdf\n")                                                     // | || [A.3.1] F_PDMD  ||
    tracks := map[string]workspace.TrackDir{"t7": {ID: "t7", AbsPath: t7}}                                           // | || [A.3.1] T7_MAP  ||
    snap := func() map[string]string {                                                                               // | || [A.3.1] T7_SNP  ||
        m := make(map[string]string, len(rungs))                                                                     // | || [A.3.1] T7_SM   ||
        for _, r := range rungs {                                                                                    // | || [A.3.1] T7_SL   ||
            d, err := runner.Track7TestRungDigest(ws, tracks, r.Label)                                               // | || [A.3.1] T7_SD   ||
            if err != nil {                                                                                          // | || [A.3.1] T7_SE   ||
                t.Fatalf("digest %s failed: %v", r.Label, err)                                                       // | || [A.3.1] T7_SF   ||
            }                                                                                                        // | || [A.3.1] T7_SX   ||
            m[r.Label] = d                                                                                           // | || [A.3.1] T7_SP   ||
        }                                                                                                            // | || [A.3.1] T7_SLE  ||
        return m                                                                                                     // | || [A.3.1] T7_SR   ||
    }                                                                                                                // | || [A.3.1] END_SNP ||
    base := snap()                                                                                                   // | || [A.3.1] D_BASE  ||
    lgv, err := runner.Track7LintRungDigest(ws, tracks["t7"], "go_vet", "")                                          // | || [A.3.1] D_LGV   ||
    if err != nil || lgv != base["go_vet"] {                                                                         // | || [A.3.1] CHK_LGV ||
        t.Fatalf("lint go_vet must share test go_vet digest: err=%v", err)                                           // | || [A.3.1] FAT_LGV ||
    }                                                                                                                // | || [A.3.1] END_LGV ||
    wr("t7/validator/omnicheck/tests/unit/u.rs", "fn u() { assert_eq!(2, 2); }\n")                                   // | || [A.3.1] MUT_U   ||
    afterU := snap()                                                                                                 // | || [A.3.1] D_AFTU  ||
    if afterU["rust_unit"] == base["rust_unit"] {                                                                    // | || [A.3.1] CHK_U1  ||
        t.Fatal("unit test edit did not invalidate rust_unit baton")                                                 // | || [A.3.1] FAT_U1  ||
    }                                                                                                                // | || [A.3.1] END_U1  ||
    for _, keep := range []string{"rust_lib", "rust_bins", "rust_functional",                                        // | || [A.3.1] LP_KU1  ||
        "rust_integrated", "rust_doc", "rust_sys_fast", "go_vet", "go_race"} {                                       // | || [A.3.1] LP_KU2  ||
        if afterU[keep] != base[keep] {                                                                              // | || [A.3.1] CHK_KU  ||
            t.Fatalf("unit test edit falsely invalidated %s baton", keep)                                            // | || [A.3.1] FAT_KU  ||
        }                                                                                                            // | || [A.3.1] END_KU  ||
    }                                                                                                                // | || [A.3.1] END_LKU ||
    wr("t7/infra/omni/internal/runner/foo.go", "package runner\nfunc Foo() int { return 2 }\n")                      // | || [A.3.1] MUT_GO  ||
    afterGo := snap()                                                                                                // | || [A.3.1] D_AFTG  ||
    if afterGo["go_vet"] == afterU["go_vet"] || afterGo["go_race"] == afterU["go_race"] {                            // | || [A.3.1] CHK_G1  ||
        t.Fatal("go source edit did not invalidate go_vet/go_race batons")                                           // | || [A.3.1] FAT_G1  ||
    }                                                                                                                // | || [A.3.1] END_G1  ||
    for _, keep := range []string{"rust_lib", "rust_bins", "rust_unit",                                              // | || [A.3.1] LP_KG1  ||
        "rust_functional", "rust_integrated", "rust_doc", "rust_sys_fast"} {                                         // | || [A.3.1] LP_KG2  ||
        if afterGo[keep] != afterU[keep] {                                                                           // | || [A.3.1] CHK_KG  ||
            t.Fatalf("go edit falsely invalidated %s baton", keep)                                                   // | || [A.3.1] FAT_KG  ||
        }                                                                                                            // | || [A.3.1] END_KG  ||
    }                                                                                                                // | || [A.3.1] END_LKG ||
    wr("t7/validator/omnicheck/src/lib.rs", "/// doc1\n// note2\npub fn a() -> i32 { 1 }\n")                         // | || [A.3.1] MUT_CM  ||
    afterCmt := snap()                                                                                               // | || [A.3.1] D_AFTC  ||
    if afterCmt["rust_lib"] != afterGo["rust_lib"] {                                                                 // | || [A.3.1] CHK_CM  ||
        t.Fatal("non-doc // comment edit falsely invalidated rust_lib semantic baton")                               // | || [A.3.1] FAT_CM  ||
    }                                                                                                                // | || [A.3.1] END_CM  ||
    wr("t7/validator/omnicheck/src/lib.rs", "/// doc2\n// note2\npub fn a() -> i32 { 1 }\n")                         // | || [A.3.1] MUT_DC  ||
    afterDoc := snap()                                                                                               // | || [A.3.1] D_AFTD  ||
    if afterDoc["rust_lib"] != afterCmt["rust_lib"] ||                                                               // | || [A.3.1] CHK_DC  ||
        afterDoc["rust_doc"] == afterCmt["rust_doc"] {                                                               // | || [A.3.1] CHK_DC2 ||
        t.Fatal("/// doc-comment edit must invalidate rust_doc while keeping rust_lib intact")                       // | || [A.3.1] FAT_DC  ||
    }                                                                                                                // | || [A.3.1] END_DC  ||
    wr("t7/validator/rules/r.toml", "k = 2\n")                                                                       // | || [A.3.1] MUT_RUL ||
    afterRule := snap()                                                                                              // | || [A.3.1] D_AFTR  ||
    if afterRule["rust_lib"] == afterDoc["rust_lib"] ||                                                              // | || [A.3.1] CHK_RUL ||
        afterRule["go_vet"] != afterDoc["go_vet"] {                                                                  // | || [A.3.1] CHK_RL2 ||
        t.Fatal("validator/rules edit must invalidate rust_lib without touching go_vet")                             // | || [A.3.1] FAT_RUL ||
    }                                                                                                                // | || [A.3.1] END_RUL ||
    wr("t7/validator/templates/t.toml", "v = 2\n")                                                                   // | || [A.3.1] MUT_TPL ||
    afterTpl := snap()                                                                                               // | || [A.3.1] D_AFTT  ||
    if afterTpl["rust_lib"] == afterRule["rust_lib"] ||                                                              // | || [A.3.1] CHK_TPL ||
        afterTpl["go_race"] != afterRule["go_race"] {                                                                // | || [A.3.1] CHK_TP2 ||
        t.Fatal("validator/templates edit must invalidate rust_lib without touching go_race")                        // | || [A.3.1] FAT_TPL ||
    }                                                                                                                // | || [A.3.1] END_TPL ||
    wr("Makefile", "# hub v2\n")                                                                                     // | || [A.3.1] MUT_MK  ||
    afterMk := snap()                                                                                                // | || [A.3.1] D_AFTM  ||
    if afterMk["rust_sys_auditors"] == afterTpl["rust_sys_auditors"] ||                                              // | || [A.3.1] CHK_MK1 ||
        afterMk["rust_lib"] != afterTpl["rust_lib"] || afterMk["go_vet"] != afterTpl["go_vet"] {                     // | || [A.3.1] CHK_MK2 ||
        t.Fatal("Makefile edit must invalidate rust_sys_auditors and keep rust_lib/go_vet warm")                     // | || [A.3.1] FAT_MK  ||
    }                                                                                                                // | || [A.3.1] END_MK  ||
    wr("t7/validator/omnicheck/build.rs", "fn main() { println!(\"cargo:rerun-if-changed=x\"); }\n")                 // | || [A.3.1] MUT_BLD ||
    afterBld := snap()                                                                                               // | || [A.3.1] D_BLD   ||
    if afterBld["rust_lib"] == afterMk["rust_lib"] || afterBld["go_vet"] != afterMk["go_vet"] {                      // | || [A.3.1] CHK_BLD ||
        t.Fatal("build.rs edit must invalidate rust_lib without touching go_vet")                                    // | || [A.3.1] FAT_BLD ||
    }                                                                                                                // | || [A.3.1] END_BLD ||
    wr("t7/validator/omnicheck/src/registry.toml", "rung_mask = 4095\n")                                             // | || [A.3.1] MUT_REG ||
    afterReg := snap()                                                                                               // | || [A.3.1] D_REG   ||
    if afterReg["rust_lib"] == afterBld["rust_lib"] || afterReg["go_race"] != afterBld["go_race"] {                  // | || [A.3.1] CHK_REG ||
        t.Fatal("registry.toml edit must invalidate rust_lib without touching go_race")                              // | || [A.3.1] FAT_REG ||
    }                                                                                                                // | || [A.3.1] END_REG ||
    wr("t7/validator/omnicheck/tests/system/fmt/mod.rs", "fn fm() { assert_eq!(2, 2); }\n")                          // | || [A.3.1] MUT_SFM ||
    afterSfm := snap()                                                                                               // | || [A.3.1] D_SFM   ||
    if afterSfm["rust_sys_fast"] == afterReg["rust_sys_fast"] ||                                                     // | || [A.3.1] CHK_SF1 ||
        afterSfm["rust_lib"] != afterReg["rust_lib"] ||                                                              // | || [A.3.1] CHK_SF2 ||
        afterSfm["rust_unit"] != afterReg["rust_unit"] ||                                                            // | || [A.3.1] CHK_SF3 ||
        afterSfm["go_vet"] != afterReg["go_vet"] {                                                                   // | || [A.3.1] CHK_SF4 ||
        t.Fatal("tests/system/fmt edit must invalidate rust_sys_fast without lower cones")                           // | || [A.3.1] FAT_SFM ||
    }                                                                                                                // | || [A.3.1] END_SFM ||
    sliceSnap := func() map[string]string {                                                                          // | || [A.3.1] FN_SSNP ||
        sl, sErr := runner.Track7RungSlices(ws, tracks, "rust_lib")                                                  // | || [A.3.1] DO_SSL  ||
        if sErr != nil || len(sl) != 9 {                                                                             // | || [A.3.1] CHK_SSL ||
            t.Fatalf("expected 9 rust_lib slices, got %d err=%v", len(sl), sErr)                                     // | || [A.3.1] FAT_SSL ||
        }                                                                                                            // | || [A.3.1] END_SSL ||
        m := make(map[string]string, len(sl))                                                                        // | || [A.3.1] MK_SSM  ||
        for _, item := range sl {                                                                                    // | || [A.3.1] LP_SSM  ||
            m[item.Label] = item.Digest                                                                              // | || [A.3.1] PUT_SSM ||
        }                                                                                                            // | || [A.3.1] END_LSM ||
        return m                                                                                                     // | || [A.3.1] RET_SSM ||
    }                                                                                                                // | || [A.3.1] END_SS  ||
    slBase := sliceSnap()                                                                                            // | || [A.3.1] SL_BASE ||
    wr("t7/validator/omnicheck/src/cli/mod.rs", "pub fn cl() -> u8 { 2 }\n")                                         // | || [A.3.1] MUT_CLI ||
    slCli := sliceSnap()                                                                                             // | || [A.3.1] SL_CLI  ||
    if slCli["cli_lib"] == slBase["cli_lib"] {                                                                       // | || [A.3.1] CHK_CL1 ||
        t.Fatal("src/cli edit did not invalidate cli_lib slice baton")                                               // | || [A.3.1] FAT_CL1 ||
    }                                                                                                                // | || [A.3.1] END_CL1 ||
    for _, keep := range []string{"error", "common_core", "rules", "scripture",                                      // | || [A.3.1] LP_KCL1 ||
        "fmt", "framework", "languages", "track"} {                                                                  // | || [A.3.1] LP_KCL2 ||
        if slCli[keep] != slBase[keep] {                                                                             // | || [A.3.1] CHK_KCL ||
            t.Fatalf("src/cli edit falsely invalidated lower slice %s", keep)                                        // | || [A.3.1] FAT_KCL ||
        }                                                                                                            // | || [A.3.1] END_KCL ||
    }                                                                                                                // | || [A.3.1] END_LKC ||
    wr("t7/validator/omnicheck/src/fmt/mod.rs", "pub fn fm() -> u8 { 2 }\n")                                         // | || [A.3.1] MUT_FMT ||
    slFmt := sliceSnap()                                                                                             // | || [A.3.1] SL_FMT  ||
    for _, hit := range []string{"fmt", "languages", "track", "cli_lib"} {                                           // | || [A.3.1] LP_HFM  ||
        if slFmt[hit] == slCli[hit] {                                                                                // | || [A.3.1] CHK_HFM ||
            t.Fatalf("src/fmt edit failed to invalidate dependent slice %s", hit)                                    // | || [A.3.1] FAT_HFM ||
        }                                                                                                            // | || [A.3.1] END_HFM ||
    }                                                                                                                // | || [A.3.1] END_LHF ||
    for _, keep := range []string{"error", "common_core", "rules", "scripture", "framework"} {                       // | || [A.3.1] LP_KFM  ||
        if slFmt[keep] != slCli[keep] {                                                                              // | || [A.3.1] CHK_KFM ||
            t.Fatalf("src/fmt edit falsely invalidated independent slice %s", keep)                                  // | || [A.3.1] FAT_KFM ||
        }                                                                                                            // | || [A.3.1] END_KFM ||
    }                                                                                                                // | || [A.3.1] END_LKF ||
    modSnap := func() map[string]string {                                                                            // | || [A.3.1] FN_MSNP ||
        ms, mErr := runner.Track7ModuleSlices(ws, tracks)                                                            // | || [A.3.1] DO_MS   ||
        if mErr != nil || len(ms) != 6 {                                                                             // | || [A.3.1] CHK_MS  ||
            t.Fatalf("expected 6 Track 7 module slices, got %d err=%v", len(ms), mErr)                               // | || [A.3.1] FAT_MS  ||
        }                                                                                                            // | || [A.3.1] END_MS  ||
        out := make(map[string]string, len(ms))                                                                      // | || [A.3.1] MK_MSM  ||
        for _, item := range ms {                                                                                    // | || [A.3.1] LP_MSM  ||
            out[item.Label] = item.Digest                                                                            // | || [A.3.1] PUT_MSM ||
        }                                                                                                            // | || [A.3.1] END_LM  ||
        return out                                                                                                   // | || [A.3.1] RET_MSM ||
    }                                                                                                                // | || [A.3.1] END_MSF ||
    msBase := modSnap()                                                                                              // | || [A.3.1] MS_BASE ||
    wr("t7/infra/links/internal/atlas/a.go", "package atlas\nfunc A() int { return 2 }\n")                           // | || [A.3.1] MUT_LK  ||
    msLinks := modSnap()                                                                                             // | || [A.3.1] MS_LKS  ||
    if msLinks["links"] == msBase["links"] {                                                                         // | || [A.3.1] CHK_MLK ||
        t.Fatal("infra/links edit did not invalidate links module slice")                                            // | || [A.3.1] FAT_MLK ||
    }                                                                                                                // | || [A.3.1] END_MLK ||
    for _, keep := range []string{"omnicheck", "omniscaffold", "bridge", "pdf_pipeline", "omni"} {                   // | || [A.3.1] LP_MKL  ||
        if msLinks[keep] != msBase[keep] {                                                                           // | || [A.3.1] CHK_MKL ||
            t.Fatalf("infra/links edit falsely invalidated module slice %s", keep)                                   // | || [A.3.1] FAT_MKL ||
        }                                                                                                            // | || [A.3.1] END_MKL ||
    }                                                                                                                // | || [A.3.1] END_LMK ||
}                                                                                                                    // | || [A.3.1] END_T7I ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Concurrent `-race` Ledger Stress, Triad & DAR_MAP | Z=0 EMERGENCE ]---------------+ || [A.4] EMERGENCE ||
// || | DOC: WHAT - Hammers `BatonLedger` concurrently under `-race`, checks `BatonTriadGate` & `--force` arg parsing.  | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Proves horizontal worker pools in `cmdAnalyze` safely share one ledger with zero data races.        | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Spawns 8 goroutines calling `CheckAndTouch` + `Mint` in parallel and validates `BatonTriadGate`.    | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Concurrent Ledger Race Stress & Triad Gate Emergence Verification ]-------------------------------- | || [A.4.1] SEC4    ||
// PreflightBatonBench checks static calipers and runner baton preflight invariants.                                 // | || [A.4.1] DOC_PF  ||
func PreflightBatonBench() error {                                                                                   // | || [A.4.1] FN_PF   ||
    if !verifyBatonBenchCalipers() {                                                                                 // | || [A.4.1] CHK_PC  ||
        return errors.New("baton bench preflight failed: calipers drifted")                                          // | || [A.4.1] ERR_PC  ||
    }                                                                                                                // | || [A.4.1] END_PC  ||
    return runner.PreflightBaton()                                                                                 // ==| || [A.4.1] RET_PF  ||
}                                                                                                                    // | || [A.4.1] PF_END  ||
func batonBenchTriadGate(capVal uint32) runner.StatusCode {                                                          // | || [A.4.1] FN_TG   ||
    if PreflightBatonBench() != nil {                                                                                // | || [A.4.1] GATE_W  ||
        return runner.StatusHalt                                                                                     // | || [A.4.1] RET_HLT ||
    }                                                                                                                // | || [A.4.1] END_W   ||
    if capVal < BatonBenchFallbackMinCap || capVal > BatonBenchMaxCap {                                              // | || [A.4.1] CHK_BND ||
        return runner.StatusRollback                                                                                 // | || [A.4.1] RET_RBK ||
    }                                                                                                                // | || [A.4.1] END_BND ||
    if capVal == BatonBenchFallbackMinCap {                                                                          // | || [A.4.1] CHK_AW  ||
        return runner.StatusAwait                                                                                    // | || [A.4.1] RET_AW  ||
    }                                                                                                                // | || [A.4.1] END_AW  ||
    return runner.StatusProceed                                                                                    // ==| || [A.4.1] RET_PR  ||
}                                                                                                                    // | || [A.4.1] END_TG  ||
// TestBatonSec4EmergenceConcurrentLedgerAndTriad stresses thread-safety & triad routing.                            // | || [A.4.1] DOC_T4  ||
func TestBatonSec4EmergenceConcurrentLedgerAndTriad(t *testing.T) {                                                  // | || [A.4.1] FN_T4   ||
    if runner.BatonTriadGate(runner.BatonIdealCap) != runner.StatusProceed ||                                        // | || [A.4.1] CHK_TG1 ||
        runner.BatonTriadGate(runner.BatonFallbackMinCap) != runner.StatusAwait ||                                   // | || [A.4.1] CHK_TG2 ||
        runner.BatonTriadGate(0) != runner.StatusRollback ||                                                         // | || [A.4.1] CHK_TG3 ||
        batonBenchTriadGate(BatonBenchIdealCap) != runner.StatusProceed {                                            // | || [A.4.1] CHK_TG4 ||
        t.Fatal("baton triad gate routing drifted")                                                                  // | || [A.4.1] FAT_TG  ||
    }                                                                                                                // | || [A.4.1] END_TG4 ||
    opts, err := runner.ParseArgs([]string{"--force", "verify", "t0"})                                               // | || [A.4.1] PRS_FRC ||
    if err != nil || !opts.Force || opts.Command != "verify" || opts.Target != "t0" {                                // | || [A.4.1] CHK_OPT ||
        t.Fatalf("ParseArgs --force verify t0 failed: %+v err=%v", opts, err)                                        // | || [A.4.1] FAT_OPT ||
    }                                                                                                                // | || [A.4.1] END_OPT ||
    ldg := runner.LoadBatonLedgerAt(filepath.Join(t.TempDir(), "ledger.toml"), 12)                                   // | || [A.4.1] MK_CLDG ||
    dig := runner.RawBytesDigest([]byte("concurrent-baton-test"))                                                    // | || [A.4.1] DIG_C   ||
    ldg.Mint("shared", dig, "semantic", 5)                                                                           // | || [A.4.1] MNT_SHR ||
    var wg sync.WaitGroup                                                                                            // | || [A.4.1] MK_WG   ||
    for g := 0; g < 8; g++ {                                                                                         // | || [A.4.1] LP_GO   ||
        wg.Add(1)                                                                                                    // | || [A.4.1] WG_ADD  ||
        go func(id int) {                                                                                            // | || [A.4.1] DO_GO   ||
            defer wg.Done()                                                                                          // | || [A.4.1] WG_DN   ||
            _, _, _ = ldg.CheckAndTouch("shared", dig, false)                                                        // | || [A.4.1] DO_CAT  ||
            ldg.Mint("worker:"+string(rune('a'+id)), dig, "raw", int64(id))                                          // | || [A.4.1] DO_MNT  ||
        }(g)                                                                                                         // | || [A.4.1] END_GO  ||
    }                                                                                                                // | || [A.4.1] END_LPG ||
    wg.Wait()                                                                                                        // | || [A.4.1] WG_WT   ||
    if err := ldg.Save(); err != nil {                                                                               // | || [A.4.1] SAV_C   ||
        t.Fatalf("concurrent ledger Save failed: %v", err)                                                           // | || [A.4.1] FAT_SC  ||
    }                                                                                                                // | || [A.4.1] END_SC  ||
    tot, _, _ := ldg.Summary()                                                                                       // | || [A.4.1] SUM_C   ||
    if tot != 9 {                                                                                                    // | || [A.4.1] CHK_9   ||
        t.Fatalf("expected 9 concurrent ledger entries, got %d", tot)                                                // | || [A.4.1] FAT_9   ||
    }                                                                                                                // | || [A.4.1] END_9   ||
}                                                                                                                    // | || [A.4.1] END_T4  ||
// || | ---[ A.4.2: DAR Fault-Localization Table (DAR_MAP 1..4) ]------------------------------------------------------ | || [A.4.2] DAR_MAP ||
// || | DAR_MAP 1: sec=A.1 -> target=track0_dag | fix=verify BuildTrack0DAG parses live include/bedrock/ closures       | || [A.4.2] DAR_1   ||
// || | DAR_MAP 2: sec=A.2 -> target=cycle_corrupt | fix=keep 3-color DFS cycle error & empty-ledger fallback intact    | || [A.4.2] DAR_2   ||
// || | DAR_MAP 3: sec=A.3 -> target=two_rail_reuse | fix=keep comment invariance, string retention & max_reuses expiry | || [A.4.2] DAR_3   ||
// || | DAR_MAP 4: sec=A.4 -> target=race_triad | fix=keep BatonLedger mutex & --force CLI option parsing intact        | || [A.4.2] DAR_4   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Proof Sheet Synthesis (Live VALID / SOUND -> AUDIT --> CLOSING) | Z=0 PROOF_SHEET ]------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes `A.1..A.4` `-race` baton & DAG tests into one unified Block 4 Proof Sheet.              | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Anchors Block 5 `PROOF_CARD` directly to audited read-only Track 0 DAG & TempDir ledger suites.     | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Records static section states and hands control cleanly across the Audit --> Closing airlock.       | || [A.5] DOC_HOW   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms earned verification batons never miss real edits and expire on schedule.      : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Proves live Track 0 DAG closures, cycle traps, 14 Track 7 test rungs, 6 module   : || [A.6] INTERMED  ||
// ||   :   slices, two-rail SHA-256 invariance, and concurrent ledger safety inside `t.TempDir()` under `-race`.       : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Non-destructive 4-Section Go `-race` test bench (`go_audit.pkg`)        : || [A.6] ENGINE    ||
// ||   :   locking earned baton isolation with explicit `DAR_MAP 1..4` localization pointers.                          : || [A.6] ENGINE+   ||
// ||   : Signal Triad: Catch=TempDir isolation | Throw=t.Fatalf on drift | Tripwire=cycle/corrupt/ceiling (+1/0/-1/N)  : || [A.6] TRIAD     ||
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
// || | - [C.1] [PLAY]     : Readiness probes `IsBatonBenchReady()` & `BatonBenchStatus()` ("READY"/"UNAVAILABLE").     | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT]  : 4 safe-stop T4 positions (`POS_1..POS_4`) & downstream Track 7 `-race` test consumers.     | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]   : `PROOF_CARD` binding + canonical `BatonBenchModuleID` identity constant.                   | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]   : Dual-Audience WHY, `@closing_contract` & 4 witness clauses (`proceed..halt`).              | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS]  : Outward derived 3rd Scripture key (`PENDING` until ALGO-02 mint).                          | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] Epilogue Readiness Probe & Status Handshake | Z=0 PLAY ]----------------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Publishes `IsBatonBenchReady()` and `BatonBenchStatus()` gated by bench calipers & baton ready.     | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Confirms baton test bench invariants without touching files outside `t.TempDir()`.                  | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluates `verifyBatonBenchCalipers()` and `runner.IsBatonReady()` cleanly.                         | || [C.1] DOC_HOW   ||
// IsBatonBenchReady returns true when bench calipers and runner baton preflight clear.                              // | || [C.1] DOC_RDY   ||
func IsBatonBenchReady() bool {                                                                                      // | || [C.1] FN_RDY    ||
    return verifyBatonBenchCalipers() && runner.IsBatonReady()                                                       // | || [C.1] RET_RDY   ||
}                                                                                                                    // | || [C.1] END_RDY   ||
// BatonBenchStatus returns "READY" or "UNAVAILABLE" for verification suite diagnostics.                             // | || [C.1] DOC_STS   ||
func BatonBenchStatus() string {                                                                                     // | || [C.1] FN_STS    ||
    if IsBatonBenchReady() {                                                                                         // | || [C.1] IF_RDY    ||
        return "READY"                                                                                               // | || [C.1] RET_OK    ||
    }                                                                                                                // | || [C.1] END_IF    ||
    return "UNAVAILABLE"                                                                                             // | || [C.1] RET_BAD   ||
}                                                                                                                    // | || [C.1] END_STS   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Quad-State T4 Safe-Stop Positions (+1 / 0 / -1 / NULL) | Z=0 T4_SWITCH ]---------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Defines the 4 T4 exit states and downstream consumers for `baton_test.go`.                          | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `-race` verification verdicts unambiguous across live DAG, cycle & freshness ceiling tests.   | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Maps `+1`, `0`, `-1`, and `NULL` cleanly to `go test -race ./tests/...` pass/fail posture.          | || [C.2] DOC_HOW   ||
// || | - proceed  : +1:PROCEED  ( All 4 baton/DAG sections pass under `go test -race` with zero repo disk mutation )   | || [C.2.1] POS_1   ||
// || | - await    : 0:AWAIT     ( Healthy corrupt-ledger fallback, reuse ceiling expiry & `--force` bypass verified )  | || [C.2.1] POS_2   ||
// || | - rollback : -1:ROLLBACK ( Failing closure check, escaped cycle, or race fault stops Track 7 gate promotion )   | || [C.2.1] POS_3   ||
// || | - halt     : NULL:HALT   ( Corrupted bench calipers or baton preflight failure locks test triad gate closed )   | || [C.2.1] POS_4   ||
// || | - batons   : internal/runner/baton.go | internal/runner/runner.go | `omni test t7` | `omni gate t7`             | ||[C.2.1] CONSUMERS||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card Binding & Module Identity Seal | Z=0 SEAL ]----------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 `PROOF_SHEET` to `PROOF_CARD` and publishes `BatonBenchModuleID`.                     | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Provides deterministic provenance and module identity for Track 7 audits.                           | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - References `A.5` proof verdict and exports constant dot-separated module ID string.                 | || [C.3] DOC_HOW   ||
// || | PROOF_CARD: proof_sheet_ref=A.5 | verdict=+1:PROCEED | validity=VALID | soundness=SOUND | sections=4 | deps=0   | || [C.3] CARD      ||
// BatonBenchModuleID publishes the canonical dot-separated baton bench identity.                                    // | || [C.3] DOC_ID    ||
const BatonBenchModuleID string = "omnicode.track7.infra.omni.tests.unit.baton"                                      // | || [C.3] SEAL_ID   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Tri-Audience WHY, Closing Contract & 4 Witness Clauses | Z=0 COMMIT ]-------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Locks closing commitment contract and all 4 T4 witness statements inside Block 5 Sanctuary.         | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Satisfies `closing.rs` 5/5 `+1:STANDARD` verification and binds outward behavior honestly.          | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Declares closing contract fields (`go_closing.pkg`) and `witness_proceed..witness_halt` clauses.    | || [C.4] DOC_HOW   ||
// ||   + - [ Tri-Audience WHY, @closing_contract & Witness Clauses | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - -+ || [C.4] Z=-1 BOX  ||
// ||   : For Everyday Builders: Confirms all 4 earned-baton & DAG test sections stay green before runs ship.           : || [C.4] HUMAN     ||
// ||   : For Intermediate Developers: Covers 14 Track 7 test rungs, 6 module slices & concurrent ledger safety.        : || [C.4] INTERMED  ||
// ||   : For Systems Programmers & Consumers: Publishes `IsBatonBenchReady`, `BatonBenchStatus` & `BatonBenchModuleID`.: || [C.4] ENGINE    ||
// ||   : @closing_contract class=go_closing.pkg | audience=tri | schema_tier=standard | archetype=go_closing           : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | t4_positions=4 | third_key=true | zero_deps=true   : || [C.4] CONTR_2   ||
// ||   : @closing_contract+ cgo=false | no_leak=true                                                                   : || [C.4] CONTR_3   ||
// ||   : witness_proceed: All 4 baton sections pass under `-race` proving DAG closures, two-rail SHA-256 & mutex locks.: || [C.4] WIT_PRO   ||
// ||   : witness_await: Corrupt ledgers, reuse ceiling exhaustion, and `--force` flags reset cleanly without panic.    : || [C.4] WIT_AWT   ||
// ||   : witness_rollback: Escaped include cycles, bad baton subcommands, or stale hits fail tests immediately.        : || [C.4] WIT_RBK   ||
// ||   : witness_halt: Broken bench calipers or baton preflight drift lock the triad gate closed cleanly.              : || [C.4] WIT_HLT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// || +---[ C.5: [WITNESS] Outward 3rd Key Witness (Derived from M.7) | Z=-1 SANCTUARY ]--------------------------------+ || [C.5] THIRD_KEY ||
// || | DOC: WHAT - Carries the ALGO-02 derived 3rd Scripture key anchoring outward stewardship to Block 1 M.7.         | || [C.5] DOC_WHAT  ||
// || | DOC: WHY  - Completes the triadic witness chain (`KJV=0 + WEB=+1 -> 3rd Key`) verified by `omnicheck seal`.     | || [C.5] DOC_WHY   ||
// || | DOC: HOW  - Populated deterministically by `omnicheck seal --mint --open` from Exodus 20:20 + Proverbs 4:25.    | || [C.5] DOC_HOW   ||
// ||   + - [ SCRIPTURE:THIRD:KEY | DERIVED FROM BLOCK 1 M.7 WITNESSES ] - - - - - - - - - - - - - - - - - - - - - - - -+ || [C.5] Z=-1 BOX  ||
// ||   : @scripture_third_key Deuteronomy 12:19 (open:WEB) [C21.157[0++00]]                                            : || [C.5] THIRD_REF ||
// ||   :   "Take heed to yourself that you don't forsake the Levite as long as you live in your land."                 : || [C.5] VERSE     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.5] END       ||
// +======================================================================================================================+===================+
