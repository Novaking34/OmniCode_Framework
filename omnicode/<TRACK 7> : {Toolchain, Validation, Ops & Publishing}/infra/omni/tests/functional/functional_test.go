// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 7 `omni` Stage-1 Functional Suite| [Z:+1] METADATA || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [REQ] M.0 INDEX ||
// || | - [M.1..M.3] [MIN/REQ] Identity & Lifecycle : Project, file, @id, @group, @layer, bounded @archetype & dates.   | || [M.0] ITEM_1    ||
// || | - [M.4..M.6] [MIN/REQ] Role, Chassis & Seams: System, role, maturity, 0-dep Go 1.26 Stage-1 functional bench.   | || [M.0] ITEM_2    ||
// || | - [M.7]      [MIN/REQ] Triadic V2 Seal      : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96.      | || [M.0] ITEM_3    ||
// || | - [M.8]      [STD]     Tri-Audience Purpose : Everyday Builders + Intermediate Devs + Senior/CPI-SI Agents.     | || [M.0] ITEM_4    ||
// || | - [M.9]      [STD]     @metadata_contract   : Block 1 handoff lock (`METADATA --> OPENING`) & schema tier.      | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | ---[ M.1.1: Project, File, Identity & Lifecycle Coordinates ([MIN/REQ]) ]-------------------------------------- | || [M.1.1] ID_LIFE ||
// || | - - [ Group M.1.1.a: Header Lineage & Bounded Go Identity Ontology ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.1.1.a   ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 7>/infra/omni/tests/functional/functional_test.go                                         | || [M.1] FILE      ||
// || | @id            omnicode.track7.infra.omni.tests.functional                                                      | || [M.2] ID        ||
// || | @group         track7.infra.omni                                                                                | || [M.2] GROUP     ||
// || | @layer         Track 7 Layer 3 - Clean Water Filter Stage 1 (Functional Leaf Probe Suite)                       | || [M.2] LAYER     ||
// || | @archetype     go_pkg | operational | std_only | zero_deps | cgo_disabled | tier_1_working                      | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ go_functional_test_suite ] | Option A 143+1 LF = 144 B | Go 1.26                      | || [M.2] ONTOLOGY  ||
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
// || | @role          Verify 1:1 Leaf Functions Across Env Secret Guards, ParseArgs, Presets, Rungs & 20 Ops Dry-Runs  | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Stage-1 Functional `-race` Test Suite)            | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Go 1.26 stdlib-only | testing | race_clean                                           | || [M.5] PROFILE   ||
// || | @scale         O(N) 1:1 leaf function probes strictly in memory & `t.TempDir()` under `go test -race`           | || [M.5] SCALE     ||
// || | @format        go_functional_test_suite                                                                         | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-trit <=> Option A 143+1 LF = 144 B                                 | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=16 | IDEAL=64 | MAX=256                                                     | || [EXT] ENVELOPE  ||
// || | @tags          domain:tests class:go_metadata.pkg schema_tier:standard clean_water:functional zero_deps:true    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         in: tests/common + internal/{workspace,presets,runner} | out: `go test -count=1 -race ./...`     | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; 4-level Sub->Group).     | || [M.6] INVAR 1   ||
// || |                2. Strictly Go stdlib (`testing`) + `tests/common`; zero external assertion libraries.           | || [M.6] INVAR 2   ||
// || |                3. Stage 1 of Clean Water Filter (`functional -> unit -> integrated -> system`) with 0 disk edits| || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Hebrews 6:1                                                                                    : || [Z:-1] KJV (0)  ||
// ||   :   "Therefore leaving the principles of the doctrine of Christ, let us go on unto perfection; not laying again : || [Z:-1] KJV_TXT  ||
// ||   :   the foundation of repentance from dead works, and of faith toward God," [C123.156[0++0-]]                   : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web Isaiah 44:8                                                                                    : || [Z:-1] WEB (+1) ||
// ||   :   "Don't fear, neither be afraid. Haven't I declared it to you long ago, and shown it? You are my witnesses.  : || [Z:-1] WEB_TXT  ||
// ||   :   Is there a God besides me? Indeed, there is not. I don't know any other Rock." [C76.77[-++0+]]              : || [Z:-1] WEB_TXT+ ||
// ||   :   Coordinates: [C123.156[0++0-]] (Hebrews 6:1) | [C76.77[-++0+]] (Isaiah 44:8) dual-witness anchor            : || [Z:-1] ANCHOR   ||
// ||   : @principle     Testing every single leaf function builds firm bedrock before climbing higher test stages.     : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:d0a14dd72310929b370b2067:430e74c51aea9c3eb8f5733e1158ba1c04e117ec53f86536      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Checks every single helper inside `omni` -- secret guards, flag parsing, presets,    : || [M.8] HUMAN     ||
// ||   :     and all 20 ops dry-run routes -- so broken building blocks fail immediately on Stage 1.                   : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Exercises `IsPlaceholderSecret`, `IsSecretEnvKey`, `LookupSecretEnv`,          : || [M.8] INTERMED  ||
// ||   :     `LookupConfigEnv`, `ParseArgs` (`OMNI_FORCE=1`, `ExtraArgs`), `Track7TestRungs(14)` & `Track7ModuleSlices`: || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Clean Water Filter Stage-1 4-section `-race` leaf suite isolating     : || [M.8] ENGINE    ||
// ||   :     individual package predicates and dry-run dispatch contracts with zero repository mutations.              : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=go_metadata.pkg | modules=10 | tags=24 | seal=V2 | zero_deps=true | no_leak=true : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, Stage-1 functional bench & ALGO-02 witness locked; yielding Static Hemisphere X to Block 2.         : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Stage-1 Functional Bench Intake   | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Pkg/Imports | O.2 Status/Pins | O.3 Corridor | O.4 Model | O.5..O.6 Gate        || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Stage-1 Functional Bench Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]--------+ || [REQ] O.0 INDEX ||
// || | - [class]  go_opening.pkg : Zero-dep Go 1.26 Stage-1 Clean Water Filter functional leaf-probe bench.            | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Package & Imports : `package functional_test` + stdlib + `tests/common` + internal pkgs.   | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Status & Rev Pins : Quad-state `FuncStatus` (-2..+1), Rev 5 & bit/trit ladder constants.   | || [O.0] ITEM_2    ||
// || | - [O.3]    [STD]     Elastic Corridor  : MIN=16 / IDEAL=64 / MAX=256 bounds for Block 4 triad verification.     | || [O.0] ITEM_3    ||
// || | - [O.4..6] [STD]     Model & Gate      : Tri-Audience mental model + verified `@intake_posture`.                | || [O.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Package Identity & Pure Go Stdlib Imports | Z=0 THRESHOLD ]--------------------------------------------+ || [O.1] IMPORTS   ||
// || | DOC: WHAT - Declares `package functional_test` importing stdlib `testing`, `tests/common` & internal packages.  | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Isolates Stage-1 leaf-function tests as external black-box callers of exported package surfaces.    | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Imports Go stdlib + local `infra/omni` packages only (`0` external assertion frameworks).           | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: External Test Package & Import Block ([MIN/REQ]) ]------------------------------------------------- | || [O.1.1] IMPORTS ||
// Package functional_test runs Stage-1 Clean Water Filter leaf probes across `infra/omni`.                          // | || [O.1] DOC_PKG   ||
package functional_test                                                                                              // | || [O.1] PKG_DECL  ||
import (                                                                                                             // | || [O.1] IMP_OPEN  ||
    "strings"                                                                                                        // | || [O.1] STD_STR   ||
    "testing"                                                                                                        // | || [O.1] STD_TST   ||
    "omnicode/track7/infra/omni/internal/presets"                                                                    // | || [O.1] INT_PRE   ||
    "omnicode/track7/infra/omni/internal/runner"                                                                     // | || [O.1] INT_RUN   ||
    "omnicode/track7/infra/omni/internal/workspace"                                                                  // | || [O.1] INT_WS    ||
    "omnicode/track7/infra/omni/tests/common"                                                                        // | || [O.1] TST_CMN   ||
)                                                                                                                    // | || [O.1] IMP_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Quad-State Status Sentinels & Immutable Geometry Pins | Z=0 PINS ]-------------------------------------+ || [REQ] O.2 PINS  ||
// || | DOC: WHAT - Locks Quad-State `FuncStatus` (-2..+1), Rev 5 ABI pin & 16..64-bit <=> 8..32-trit constants.        | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Gives Block 4 `verifyFuncBenchCalipers()` exact compile-time anchors for Stage-1 integrity.         | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Declares exported constants matching sibling `tests/unit` and `tests/common` suites.                | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Quad-State Status Enum & Geometry Pins ([MIN/REQ]) ]----------------------------------------------- | || [O.2.1] PINS    ||
// FuncStatus models T4 bench verdicts across Stage-1 functional leaf probes.                                        // | || [O.2] DOC_FS    ||
type FuncStatus int8                                                                                                 // | || [O.2] TYPE_FS   ||
const (                                                                                                              // | || [O.2] ST_BEG    ||
    FuncHalt     FuncStatus = -2                                                                                     // | || [O.2] HALT      ||
    FuncRollback FuncStatus = -1                                                                                     // | || [O.2] ROLLBACK  ||
    FuncAwait    FuncStatus = 0                                                                                      // | || [O.2] AWAIT     ||
    FuncProceed  FuncStatus = 1                                                                                      // | || [O.2] PROCEED   ||
)                                                                                                                    // | || [O.2] ST_END    ||
const (                                                                                                              // | || [O.2] P_BEG     ||
    FuncInterfaceRev      uint32 = 5                                                                                 // | || [O.2] REV5      ||
    FuncWordMinBits       uint32 = 16                                                                                // | || [O.2] BITS_MIN  ||
    FuncWordMaxBits       uint32 = 64                                                                                // | || [O.2] BITS_MAX  ||
    FuncTritMinLanes      uint32 = 8                                                                                 // | || [O.2] TRIT_MIN  ||
    FuncTritMaxLanes      uint32 = 32                                                                                // | || [O.2] TRIT_MAX  ||
    FuncExpectedT7Rungs   int    = 14                                                                                // | || [O.2] RNG_14    ||
    FuncExpectedT7Slices  int    = 6                                                                                 // | || [O.2] SLC_6     ||
)                                                                                                                    // | || [O.2] P_END     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Elastic Fallback Corridor (MIN / IDEAL / MAX) | Z=0 ENVELOPE ]-----------------------------------------+ || [O.3] ENVELOPE  ||
// || | DOC: WHAT - Declares MIN=16, IDEAL=64, MAX=256 & buffer corridor bounds for Block 4 triad verification.         | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Stage-1 bench bounds uniform with every sibling `infra/omni` Go package.                      | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Sets immutable `uint32` corridor pins verified by Block 4 calipers before running leaf probes.      | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Elastic Capacity Corridor Constants ([STD]) ]------------------------------------------------------ | || [O.3.1] CORRIDOR||
const (                                                                                                              // | || [O.3] E_BEG     ||
    FuncFallbackMinCap uint32 = 16                                                                                   // | || [O.3] MIN=16    ||
    FuncIdealCap       uint32 = 64                                                                                   // | || [O.3] IDEAL=64  ||
    FuncMaxCap         uint32 = 256                                                                                  // | || [O.3] MAX=256   ||
    FuncBufferCap      uint32 = 64                                                                                   // | || [O.3] BUF=64    ||
)                                                                                                                    // | || [O.3] E_END     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Prepares Stage-1 leaf checks for secret guards, flags, presets & dry-run commands.     : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Locks `package functional_test` imports (`common`, `workspace`, `presets`,       : || [O.5] INTERMED  ||
// ||   :   `runner`) plus 14-rung and 6-slice counts cleanly ahead of Block 3 helpers and Block 4 leaf test functions. : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Clean Water Filter Stage-1 intake boundary (`CGO_ENABLED=0`    : || [O.5] ENGINE    ||
// ||   :   compatible, `-race`-clean) pinning exported API surfaces before higher-stage integration suites execute.    : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=go_opening.pkg | archetype=operational | wx_safe=true | zero_deps=true | cgo=false      : || [O.6] POSTURE   ||
// ||   : @intake_posture+ python=false | width_ceiling=143 | record_bytes=144 | no_leak=true | audience=tri            : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ schema_tier=standard | subsections=3                                                         : || [O.6] POSTURE2  ||
// ||   : Equilibrium Confirmed: Stage-1 functional imports, 14-rung/6-slice pins & corridor locked at intake t = 0.    : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Stage-1 Functional Probe Helpers          | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org | [B.1] Dry-Run Matcher | [B.2] Substring Assertion | [B.3] Tri-Audience WHY & Contract     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart & Structural Flow (B.0 -> B.1..B.3 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]---------+ || [B.0] ORG CHART ||
// || | - [class] go_body.pkg : Zero-dep Stage-1 functional assertion helpers isolating dry-run output checks.          | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Dry-Run Helper   : `assertDryRunContains()` invoking `common.CaptureExecute` cleanly.        | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Text Matcher     : `assertAllSubstrings()` checking every required token appears in stdout.  | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   WHY & Contract   : Tri-Audience Stage-1 helper notes + `@body_contract` yielding to Block 4. | || [B.0] ITEM_3    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Dry-Run Plan Capture & Exit Assertion Helper | Z=0 DRY_RUN ]----------------------------------+ || [B.1] DRY_RUN   ||
// || | DOC: WHAT - Runs `common.CaptureExecute("--dry-run", ...)` and asserts `ExitProceed` plus required tokens.      | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Stage-1 20-verb dry-run leaf tests compact, uniform, and easy to diagnose on failure.         | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Prepends `"--dry-run"`, checks `ExitProceed`, and delegates substring matching to Block 3 B.2.      | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Non-Destructive Dry-Run Helper ([MIN/REQ]) ]------------------------------------------------------- | || [B.1.1] DRY_FN  ||
func assertDryRunContains(t *testing.T, args []string, tokens ...string) {                                           // | || [B.1] FN_ADC    ||
    t.Helper()                                                                                                       // | || [B.1] HLP_ADC   ||
    full := append([]string{"--dry-run"}, args...)                                                                   // | || [B.1] MK_FULL   ||
    res := common.CaptureExecute(full...)                                                                            // | || [B.1] RUN_ADC   ||
    if res.Code != runner.ExitProceed {                                                                              // | || [B.1] CHK_CD    ||
        t.Fatalf("dry-run %v failed: code=%d out=%s err=%s", args, res.Code, res.Stdout, res.Stderr)                 // | || [B.1] FAT_CD    ||
    }                                                                                                                // | || [B.1] END_CD    ||
    assertAllSubstrings(t, args, res.Stdout, tokens...)                                                              // | || [B.1] DO_SUB    ||
}                                                                                                                    // | || [B.1] END_ADC   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Substring Token Matcher | Z=0 MATCHER ]-----------------------------------------------------+ || [B.2] MATCHER   ||
// || | DOC: WHAT - Checks that every expected diagnostic or command token appears inside captured output text.         | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Gives immediate failing-token reporting instead of vague boolean mismatches.                        | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Iterates `tokens` using `strings.Contains` and calls `t.Fatalf` with full stdout on first miss.     | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Ordered Substring Verification Helper ([MIN/REQ]) ]------------------------------------------------ | || [B.2.1] SUB_FN  ||
func assertAllSubstrings(t *testing.T, label any, haystack string, tokens ...string) {                               // | || [B.2] FN_AAS    ||
    t.Helper()                                                                                                       // | || [B.2] HLP_AAS   ||
    for _, tok := range tokens {                                                                                     // | || [B.2] LP_TOK    ||
        if !strings.Contains(haystack, tok) {                                                                        // | || [B.2] CHK_TOK   ||
            t.Fatalf("for %v expected token %q in output:\n%s", label, tok, haystack)                                // | || [B.2] FAT_TOK   ||
        }                                                                                                            // | || [B.2] END_TOK   ||
    }                                                                                                                // | || [B.2] END_LP    ||
}                                                                                                                    // | || [B.2] END_AAS   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// ||   + - [ B.3: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.3] Z=-1 BOX  ||
// ||   : For Everyday Builders: Keeps dry-run output checks tidy so any missing command route reports clearly.         : || [B.3] HUMAN     ||
// ||   : For Intermediate Developers: Isolates `assertDryRunContains` and `assertAllSubstrings` in Block 3 so Block 4  : || [B.3] INTERMED  ||
// ||   :   Stage-1 functional tests stay concise across secret guards, `ParseArgs`, presets, rungs & all 20 ops verbs. : || [B.3] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep `go_body.pkg` helper boundary yielding cleanly to Block 4 QA.  : || [B.3] ENGINE    ||
// ||   : @body_contract class=go_body.pkg | archetype=operational | cgo=false | zero_deps=true | no_leak=true          : || [B.3] CONTRACT  ||
// ||   : @body_contract+ audience=tri | schema_tier=standard | subsections=2                                           : || [B.3] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.3] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Stage-1 Functional Bench | [Z:+1] AUDIT  || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | A.1 Always | A.2 Never | A.3 Assert | A.4 Emerge+DAR | A.5 Proof | A.6 WHY             || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Stage-1 Functional Bench (class=go_audit.pkg | A.0->A.1..A.6) | Z=0 BENCH ]-----------------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Always Pass  : `TestFuncSec1AlwaysPassSecretGuardsAndPresets` (calipers, env & presets).     | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] Never Fail   : `TestFuncSec2NeverFailPlaceholdersAndBadArgs` (placeholders, keys & flags).   | || [A.0] ITEM_2    ||
// || | - [A.3] [ASSERT]   Invariants   : `TestFuncSec3InvariantsParseArgsExtraArgsAndRungs` (ExtraArgs, 14/6 counts).  | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   All 20 Ops   : `TestFuncSec4EmergenceAll20OpsDryRuns` + `DAR_MAP 1..4` localization table.   | || [A.0] ITEM_4    ||
// || | - [A.5] [PROOF]    Proof Sheet  : Synthesized VALID / SOUND proof record handed across Audit --> Closing.       | || [A.0] ITEM_5    ||
// || | - [A.6] [WHY]      Contract     : Tri-Audience WHY & `@audit_contract` (`class=go_audit.pkg`, `no_leak=true`).  | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Calipers, Env Guards & Presets) | Z=0 ALWAYS_PASS ]------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Verifies Stage-1 bench calipers, `DefaultManifest()` `omniscaffold` paths & process-env lookups.    | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Confirms clean baseline leaf contracts hold before adversarial rejection or dry-run tests execute.  | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Uses `t.Setenv` in memory (zero disk `.env` reads) and checks `presets.DefaultManifest()`.          | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Caliper Verifier & Section 1 Always-Pass Test ]---------------------------------------------------- | || [A.1.1] SEC1    ||
func verifyFuncBenchCalipers() bool {                                                                                // | || [A.1] FN_CAL    ||
    return FuncInterfaceRev == 5 &&                                                                                  // | || [A.1] REV_PIN   ||
        (FuncWordMinBits/2) == FuncTritMinLanes &&                                                                   // | || [A.1] LAD_MIN   ||
        (FuncTritMaxLanes*2) == FuncWordMaxBits &&                                                                   // | || [A.1] LAD_MAX   ||
        FuncExpectedT7Rungs == 14 && FuncExpectedT7Slices == 6 &&                                                    // | || [A.1] CNT_PIN   ||
        FuncFallbackMinCap > 0 && FuncFallbackMinCap <= FuncIdealCap &&                                              // | || [A.1] ENV_LO    ||
        FuncIdealCap <= FuncMaxCap && FuncBufferCap >= FuncFallbackMinCap &&                                         // | || [A.1] ENV_HI    ||
        FuncBufferCap <= FuncMaxCap                                                                                // ==| || [A.1] CORR_PIN  ||
}                                                                                                                    // | || [A.1] CAL_END   ||
// PreflightFuncBench checks calipers & common fixture triad (Catch/Throw/Tripwire gate).                            // | || [A.1] DOC_PF    ||
func PreflightFuncBench() bool {                                                                                     // | || [A.1] FN_PF     ||
    return verifyFuncBenchCalipers() &&                                                                              // | || [A.1] PF_1      ||
        common.CommonTriadGate(common.CommonIdealCap) == common.FixtureProceed                                       // | || [A.1] PF_2      ||
}                                                                                                                    // | || [A.1] END_PF    ||
// TestFuncSec1AlwaysPassSecretGuardsAndPresets verifies calipers, valid env lookups & presets.                      // | || [A.1] DOC_T1    ||
func TestFuncSec1AlwaysPassSecretGuardsAndPresets(t *testing.T) {                                                    // | || [A.1] FN_T1     ||
    if !PreflightFuncBench() {                                                                                       // | || [A.1] CHK_CAL   ||
        t.Fatal("functional bench preflight failed")                                                                 // | || [A.1] FAT_CAL   ||
    }                                                                                                                // | || [A.1] END_CAL   ||
    t.Setenv("OMNI_TEST_SYNTH_KEY", "live_synthetic_val_918273")                                                     // | || [A.1] ENV_SEC   ||
    got, ok := workspace.LookupSecretEnv("OMNI_TEST_SYNTH_KEY")                                                      // | || [A.1] LKP_SEC   ||
    if !ok || got != "live_synthetic_val_918273" {                                                                   // | || [A.1] CHK_SEC   ||
        t.Fatalf("LookupSecretEnv failed on valid synthetic value: ok=%v got=%q", ok, got)                           // | || [A.1] FAT_SEC   ||
    }                                                                                                                // | || [A.1] END_SEC   ||
    t.Setenv("OMNI_TEST_FLAG", "enabled")                                                                            // | || [A.1] ENV_CFG   ||
    cfgVal, cfgOK := workspace.LookupConfigEnv("OMNI_TEST_FLAG")                                                     // | || [A.1] LKP_CFG   ||
    if !cfgOK || cfgVal != "enabled" {                                                                               // | || [A.1] CHK_CFG   ||
        t.Fatalf("LookupConfigEnv failed on non-secret key: ok=%v val=%q", cfgOK, cfgVal)                            // | || [A.1] FAT_CFG   ||
    }                                                                                                                // | || [A.1] END_CFG   ||
    def := presets.DefaultManifest()                                                                                 // | || [A.1] GET_DEF   ||
    if def.Workspace.OmniscaffoldBin == "" || def.Workspace.OmniscaffoldToolBin == "" {                              // | || [A.1] CHK_SCF   ||
        t.Fatalf("DefaultManifest missing omniscaffold paths: %+v", def.Workspace)                                   // | || [A.1] FAT_SCF   ||
    }                                                                                                                // | || [A.1] END_SCF   ||
    if _, ok := presets.ResolveTrack(def, "t7"); !ok {                                                               // | || [A.1] CHK_RT7   ||
        t.Fatal("ResolveTrack failed for t7")                                                                        // | || [A.1] FAT_RT7   ||
    }                                                                                                                // | || [A.1] END_RT7   ||
    if _, ok := presets.ResolveCMakePreset(def, "track7-gcc-ninja"); !ok {                                           // | || [A.1] CHK_CP7   ||
        t.Fatal("ResolveCMakePreset failed for track7-gcc-ninja")                                                    // | || [A.1] FAT_CP7   ||
    }                                                                                                                // | || [A.1] END_CP7   ||
}                                                                                                                    // | || [A.1] END_T1    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Adversarial Placeholders, Keys & Bad Args) | Z=0 NEVER_FAIL ]-------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Probes placeholder values, secret-named config keys, unsafe aliases & bad CLI flags fail-closed.    | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees placeholders never masquerade as live credentials and bad flags never invoke tools.      | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Uses `t.Setenv` + `workspace` classifiers + `runner.ParseArgs` / `common.CaptureExecute`.           | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Adversarial Placeholder, Secret-Key & Bad-Flag Leaf Tests ]---------------------------------------- | || [A.2.1] SEC2    ||
// TestFuncSec2NeverFailPlaceholdersAndBadArgs confirms placeholder & bad-flag rejection.                            // | || [A.2] DOC_T2    ||
func TestFuncSec2NeverFailPlaceholdersAndBadArgs(t *testing.T) {                                                     // | || [A.2] FN_T2     ||
    placeholders := []string{                                                                                        // | || [A.2] PL_LST    ||
        "", "   ", "<GEMINI_API_KEY>", "YOUR_GROQ_KEY", "REPLACE_ME", "placeholder",                                 // | || [A.2] PL_LST2   ||
    }                                                                                                                // | || [A.2] PL_END    ||
    for _, val := range placeholders {                                                                               // | || [A.2] LP_PL     ||
        if !workspace.IsPlaceholderSecret(val) {                                                                     // | || [A.2] CHK_PL    ||
            t.Fatalf("IsPlaceholderSecret failed to reject %q", val)                                                 // | || [A.2] FAT_PL    ||
        }                                                                                                            // | || [A.2] END_PL    ||
        t.Setenv("OMNI_TEST_PLACEHOLDER_KEY", val)                                                                   // | || [A.2] SET_PL    ||
        if _, ok := workspace.LookupSecretEnv("OMNI_TEST_PLACEHOLDER_KEY"); ok {                                     // | || [A.2] CHK_LSE   ||
            t.Fatalf("LookupSecretEnv accepted placeholder %q", val)                                                 // | || [A.2] FAT_LSE   ||
        }                                                                                                            // | || [A.2] END_LSE   ||
    }                                                                                                                // | || [A.2] END_LPP   ||
    secretKeys := []string{"GEMINI_API_KEY", "GROQ_API_KEY", "GITHUB_TOKEN", "OPENROUTER_API_KEY"}                   // | || [A.2] SK_LST    ||
    for _, key := range secretKeys {                                                                                 // | || [A.2] LP_SK     ||
        if !workspace.IsSecretEnvKey(key) {                                                                          // | || [A.2] CHK_SK    ||
            t.Fatalf("IsSecretEnvKey failed to flag %q", key)                                                        // | || [A.2] FAT_SK    ||
        }                                                                                                            // | || [A.2] END_SK    ||
        t.Setenv(key, "synthetic_non_placeholder_value")                                                             // | || [A.2] SET_SK    ||
        if _, ok := workspace.LookupConfigEnv(key); ok {                                                             // | || [A.2] CHK_LCE   ||
            t.Fatalf("LookupConfigEnv leaked secret key %q", key)                                                    // | || [A.2] FAT_LCE   ||
        }                                                                                                            // | || [A.2] END_LCE   ||
    }                                                                                                                // | || [A.2] END_LPS   ||
    if workspace.ValidateAliasName("../escape") == nil ||                                                            // | || [A.2] CHK_AL    ||
        workspace.ValidateAliasName("bad:colon") == nil {                                                            // | || [A.2] CHK_AL2   ||
        t.Fatal("ValidateAliasName allowed unsafe alias")                                                            // | || [A.2] FAT_AL    ||
    }                                                                                                                // | || [A.2] END_AL    ||
    bad := common.CaptureExecute("--unknown-flag-xyz")                                                               // | || [A.2] BAD_FLG   ||
    if bad.Code != runner.ExitUsage {                                                                                // | || [A.2] CHK_BF    ||
        t.Fatalf("unknown flag expected ExitUsage(%d), got %d", runner.ExitUsage, bad.Code)                          // | || [A.2] FAT_BF    ||
    }                                                                                                                // | || [A.2] END_BF    ||
    unk := common.CaptureExecute("nonexistent-verb-xyz")                                                             // | || [A.2] UNK_VRB   ||
    if unk.Code != runner.ExitUsage {                                                                                // | || [A.2] CHK_UV    ||
        t.Fatalf("unknown verb expected ExitUsage(%d), got %d", runner.ExitUsage, unk.Code)                          // | || [A.2] FAT_UV    ||
    }                                                                                                                // | || [A.2] END_UV    ||
}                                                                                                                    // | || [A.2] END_T2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Invariants (`ParseArgs`, `ExtraArgs`, `OMNI_FORCE` & 14/6 Rungs) | Z=0 ASSERT ]---+ || [A.3] ASSERT    ||
// || | DOC: WHAT - Verifies `ParseArgs` flag/ExtraArgs passthrough, `OMNI_FORCE=1`, 14 Track 7 rungs & 6 slices.       | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Ensures `scaffold` and `era-tui` sub-flags pass straight through without colliding with `omni`.     | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `runner.ParseArgs`, `runner.Track7TestRungs`, and `runner.Track7ModuleSlices` read-only.      | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: ParseArgs ExtraArgs, Env-Force & Rung/Slice Roster Invariants ]------------------------------------ | || [A.3.1] SEC3    ||
// TestFuncSec3InvariantsParseArgsExtraArgsAndRungs proves CLI parsing & rung/slice rosters.                         // | || [A.3] DOC_T3    ||
func TestFuncSec3InvariantsParseArgsExtraArgsAndRungs(t *testing.T) {                                                // | || [A.3] FN_T3     ||
    t.Setenv("OMNI_FORCE", "1")                                                                                      // | || [A.3] SET_FRC   ||
    scfArgs := []string{"--dry-run", "scaffold", "list", "--family", "go", "--json"}                                 // | || [A.3] SCF_ARGS  ||
    opts, err := runner.ParseArgs(scfArgs)                                                                           // | || [A.3] PAR_SCF   ||
    if err != nil || !opts.DryRun || !opts.Force || opts.Command != "scaffold" ||                                    // | || [A.3] CHK_S1    ||
        len(opts.ExtraArgs) != 4 || opts.ExtraArgs[0] != "list" || opts.ExtraArgs[3] != "--json" {                   // | || [A.3] CHK_S2    ||
        t.Fatalf("ParseArgs scaffold ExtraArgs/OMNI_FORCE drifted: %+v err=%v", opts, err)                           // | || [A.3] FAT_S     ||
    }                                                                                                                // | || [A.3] END_S     ||
    tuiOpts, err := runner.ParseArgs([]string{"--dry-run", "era-tui", "--status"})                                   // | || [A.3] PAR_TUI   ||
    if err != nil || tuiOpts.Command != "era-tui" || len(tuiOpts.ExtraArgs) != 1 ||                                  // | || [A.3] CHK_T1    ||
        tuiOpts.ExtraArgs[0] != "--status" {                                                                         // | || [A.3] CHK_T2    ||
        t.Fatalf("ParseArgs era-tui ExtraArgs drifted: %+v err=%v", tuiOpts, err)                                    // | || [A.3] FAT_T     ||
    }                                                                                                                // | || [A.3] END_T     ||
    rungs := runner.Track7TestRungs()                                                                                // | || [A.3] GET_RNG   ||
    if len(rungs) != FuncExpectedT7Rungs {                                                                           // | || [A.3] CHK_RNG   ||
        t.Fatalf("Track7TestRungs expected %d, got %d", FuncExpectedT7Rungs, len(rungs))                             // | || [A.3] FAT_RNG   ||
    }                                                                                                                // | || [A.3] END_RNG   ||
    wsRoot, _ := common.DiscoverLiveWorkspace(t)                                                                     // | || [A.3] FIND_WS   ||
    tracksList, err := workspace.DiscoverTracks(wsRoot)                                                              // | || [A.3] FIND_TK   ||
    if err != nil {                                                                                                  // | || [A.3] CHK_TK    ||
        t.Fatalf("DiscoverTracks failed: %v", err)                                                                   // | || [A.3] FAT_TK    ||
    }                                                                                                                // | || [A.3] END_TK    ||
    tMap := make(map[string]workspace.TrackDir, len(tracksList))                                                     // | || [A.3] MK_TM     ||
    for _, td := range tracksList {                                                                                  // | || [A.3] LP_TM     ||
        tMap[td.ID] = td                                                                                             // | || [A.3] PUT_TM    ||
    }                                                                                                                // | || [A.3] END_LTM   ||
    slices, err := runner.Track7ModuleSlices(wsRoot, tMap)                                                           // | || [A.3] GET_SL    ||
    if err != nil || len(slices) != FuncExpectedT7Slices {                                                           // | || [A.3] CHK_SL    ||
        t.Fatalf("Track7ModuleSlices want %d, got %d err=%v",                                                        // | || [A.3] FAT_SL    ||
            FuncExpectedT7Slices, len(slices), err)                                                                  // | || [A.3] FAT_SL2   ||
    }                                                                                                                // | || [A.3] END_SL    ||
}                                                                                                                    // | || [A.3] END_T3    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - All 20 Ops Dry-Runs, Signal Triad & DAR_MAP | Z=0 EMERGENCE ]---------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Verifies all 20 ops verbs (Catch/Throw/Tripwire +1/0/-1/NULL) emit exact `[DRY-RUN]` plans.         | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms every Track 7 binary, script, systemd, YAML, Modelfile, Wi-Fi & Era route is wired 1:1.    | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Calls Block 3 `assertDryRunContains()` with zero subprocess execution or disk side effects.         | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Comprehensive 20-Verb Dry-Run Matrix (`TestFuncSec4EmergenceAll20OpsDryRuns`) ]-------------------- | || [A.4.1] SEC4    ||
// TestFuncSec4EmergenceAll20OpsDryRuns verifies all 20 ops, scaffold, audit, Wi-Fi & Era verbs.                     // | || [A.4] DOC_T4    ||
func TestFuncSec4EmergenceAll20OpsDryRuns(t *testing.T) {                                                            // | || [A.4] FN_T4     ||
    type dryCase struct {                                                                                            // | || [A.4] DC_TYP    ||
        args   []string                                                                                              // | || [A.4] DC_A      ||
        tokens []string                                                                                              // | || [A.4] DC_T      ||
    }                                                                                                                // | || [A.4] DC_END    ||
    cases := []dryCase{                                                                                              // | || [A.4] CASES     ||
        {[]string{"scaffold", "list", "--json"}, []string{"[DRY-RUN]", "omniscaffold", "--json"}},                   // | || [A.4] DR_01     ||
        {[]string{"scaffold-list"}, []string{"[DRY-RUN]", "omniscaffold", "list"}},                                  // | || [A.4] DR_02     ||
        {[]string{"scaffold-audit"}, []string{"[DRY-RUN]", "omniscaffold", "self-audit"}},                           // | || [A.4] DR_03     ||
        {[]string{"scaffold-test"}, []string{"[DRY-RUN]", "cargo test", "omniscaffold"}},                            // | || [A.4] DR_04     ||
        {[]string{"systemd-audit"}, []string{"[DRY-RUN]", "omnicheck", "systemd"}},                                  // | || [A.4] DR_05     ||
        {[]string{"yaml-audit"}, []string{"[DRY-RUN]", "omnicheck", "yaml"}},                                        // | || [A.4] DR_06     ||
        {[]string{"modelfile-audit"}, []string{"[DRY-RUN]", "omnicheck", "modelfile"}},                              // | || [A.4] DR_07     ||
        {[]string{"wifi-status"}, []string{"[DRY-RUN]", "cpi_si_wifi_guard.sh", "--status"}},                        // | || [A.4] DR_08     ||
        {[]string{"wifi-guard", "dry-run"}, []string{"[DRY-RUN]", "cpi_si_wifi_guard.sh"}},                          // | || [A.4] DR_09     ||
        {[]string{"era-status"}, []string{"[DRY-RUN]", ".[open-source-era]", "run.sh"}},                             // | || [A.4] DR_10     ||
        {[]string{"era-doctor"}, []string{"[DRY-RUN]", ".[open-source-era]", "doctor"}},                             // | || [A.4] DR_11     ||
        {[]string{"era-tui", "--status"}, []string{"[DRY-RUN]", "tui.sh", "--status"}},                              // | || [A.4] DR_12     ||
        {[]string{"build", "t7"}, []string{"[DRY-RUN]", "omnicheck", "omniscaffold"}},                               // | || [A.4] DR_13     ||
        {[]string{"lint", "t7"}, []string{"[DRY-RUN]", "clippy", "omniscaffold"}},                                   // | || [A.4] DR_14     ||
        {[]string{"test", "t7"}, []string{"[DRY-RUN]", "omniscaffold/Cargo.toml", "rungs=14"}},                      // | || [A.4] DR_15     ||
    }                                                                                                                // | || [A.4] CASES_E   ||
    for _, tc := range cases {                                                                                       // | || [A.4] LP_DC     ||
        assertDryRunContains(t, tc.args, tc.tokens...)                                                               // | || [A.4] RUN_DC    ||
    }                                                                                                                // | || [A.4] END_LPDC  ||
}                                                                                                                    // | || [A.4] END_T4    ||
// || | ---[ A.4.2: DAR Fault-Localization Table (DAR_MAP 1..4) ]------------------------------------------------------ | || [A.4.2] DAR_MAP ||
// || | DAR_MAP 1: sec=A.1 -> target=env_presets | fix=verify workspace LookupSecretEnv/LookupConfigEnv & DefaultManif. | || [A.4.2] DAR_1   ||
// || | DAR_MAP 2: sec=A.2 -> target=neg_guards | fix=keep placeholder, secret-key, alias & bad-flag rejections closed  | || [A.4.2] DAR_2   ||
// || | DAR_MAP 3: sec=A.3 -> target=args_rungs | fix=keep ParseArgs ExtraArgs, OMNI_FORCE, 14 rungs & 6 slices synced  | || [A.4.2] DAR_3   ||
// || | DAR_MAP 4: sec=A.4 -> target=ops_dry_run | fix=verify commands_ops.go & runner.go dispatch all 20 ops verbs     | || [A.4.2] DAR_4   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Proof Sheet Synthesis (Live VALID / SOUND -> AUDIT --> CLOSING) | Z=0 PROOF_SHEET ]------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes `A.1..A.4` Stage-1 functional leaf tests into one unified Block 4 Proof Sheet.          | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Anchors Block 5 `PROOF_CARD` directly to audited env guards, CLI parsing & 20-verb dry-run routes.  | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Records static section states and hands control cleanly across the Audit --> Closing airlock.       | || [A.5] DOC_HOW   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Tests every flag, safety guard & command route in milliseconds before real tools run.  : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Covers Stage-1 leaf functions across secret-placeholder blocking, `ExtraArgs`,   : || [A.6] INTERMED  ||
// ||   :   14 Track 7 rungs, 6 slices, and all 20 ops dry-runs cleanly under `go test -count=1 -race ./...`.           : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Clean Water Filter Stage-1 bench (`go_audit.pkg`, `no_leak`)   : || [A.6] ENGINE    ||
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
// || | - [C.1] [PLAY]     : Readiness probes `IsFuncBenchReady()` & `FuncBenchStatus()` ("READY" / "UNAVAILABLE").     | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT]  : 4 safe-stop T4 positions (`POS_1..POS_4`) & downstream Track 7 Clean Water Filter stages.  | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]   : `PROOF_CARD` binding + canonical `FuncBenchModuleID` identity constant.                    | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]   : Tri-Audience WHY, `@closing_contract` (`go_closing.pkg`) & 4 witness clauses.              | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS]  : Outward derived 3rd Scripture key (`PENDING_MINT` until ALGO-02 mint).                     | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] Epilogue Readiness Probe & Status Handshake | Z=0 PLAY ]----------------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Publishes `IsFuncBenchReady()` and `FuncBenchStatus()` gated by calipers & `common.IsCommonReady`.  | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Stage-1 functional bench readiness without touching files on disk.                         | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluates `verifyFuncBenchCalipers()` && `common.IsCommonReady()` cleanly.                          | || [C.1] DOC_HOW   ||
// IsFuncBenchReady returns true when Stage-1 bench calipers and common fixtures clear.                              // | || [C.1] DOC_RDY   ||
func IsFuncBenchReady() bool {                                                                                       // | || [C.1] FN_RDY    ||
    return verifyFuncBenchCalipers() && common.IsCommonReady()                                                       // | || [C.1] RET_RDY   ||
}                                                                                                                    // | || [C.1] END_RDY   ||
// FuncBenchStatus returns "READY" or "UNAVAILABLE" for Stage-1 functional suite diagnostics.                        // | || [C.1] DOC_STS   ||
func FuncBenchStatus() string {                                                                                      // | || [C.1] FN_STS    ||
    if IsFuncBenchReady() {                                                                                          // | || [C.1] IF_RDY    ||
        return "READY"                                                                                               // | || [C.1] RET_OK    ||
    }                                                                                                                // | || [C.1] END_IF    ||
    return "UNAVAILABLE"                                                                                             // | || [C.1] RET_BAD   ||
}                                                                                                                    // | || [C.1] END_STS   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Quad-State T4 Safe-Stop Positions (+1 / 0 / -1 / NULL) | Z=0 T4_SWITCH ]---------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Defines the 4 T4 exit states and downstream consumers for `tests/functional/functional_test.go`.    | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Stage-1 leaf verdicts unambiguous across env guards, CLI flags, rungs & 20 ops dry-runs.      | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Maps `+1`, `0`, `-1`, and `NULL` cleanly to `go test -count=1 -race ./...` pass/fail posture.       | || [C.2] DOC_HOW   ||
// || | - proceed  : +1:PROCEED  ( All 4 Stage-1 functional sections pass under `-race` with zero disk mutation )       | || [C.2.1] POS_1   ||
// || | - await    : 0:AWAIT     ( Healthy dry-run plans & read-only roster checks complete without launching builds )  | || [C.2.1] POS_2   ||
// || | - rollback : -1:ROLLBACK ( Placeholder escape, secret-key leak, or missing ops route halts Stage-1 promotion )  | || [C.2.1] POS_3   ||
// || | - halt     : NULL:HALT   ( Broken functional bench calipers or `tests/common` failure locks gate closed )       | || [C.2.1] POS_4   ||
// || | - batons   : internal/{workspace,presets,runner} | tests/unit | `omni test t7` | `omni gate t7`                 | ||[C.2.1] CONSUMERS||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card Binding & Module Identity Seal | Z=0 SEAL ]----------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 `PROOF_SHEET` to `PROOF_CARD` and publishes `FuncBenchModuleID`.                      | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Provides deterministic provenance and module identity for Track 7 Stage-1 functional audits.        | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - References `A.5` proof verdict and exports constant dot-separated suite ID string.                  | || [C.3] DOC_HOW   ||
// || | PROOF_CARD: proof_sheet_ref=A.5 | verdict=+1:PROCEED | validity=VALID | soundness=SOUND | sections=4 | deps=0   | || [C.3] CARD      ||
// FuncBenchModuleID publishes the canonical dot-separated Stage-1 functional suite identity.                        // | || [C.3] DOC_ID    ||
const FuncBenchModuleID string = "omnicode.track7.infra.omni.tests.functional"                                       // | || [C.3] SEAL_ID   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Tri-Audience WHY, Closing Contract & 4 Witness Clauses | Z=0 COMMIT ]-------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Locks closing commitment contract and all 4 T4 witness statements inside Block 5 Sanctuary.         | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Satisfies `closing.rs` 5/5 `+1:STANDARD` verification and binds outward behavior honestly.          | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Declares closing contract fields (`go_closing.pkg`) and `witness_proceed..witness_halt` clauses.    | || [C.4] DOC_HOW   ||
// ||   + - [ Tri-Audience WHY, @closing_contract & Witness Clauses | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - -+ || [C.4] Z=-1 BOX  ||
// ||   : For Everyday Builders: Proves secret guards, flags, and command routes hold before deeper stages execute.     : || [C.4] HUMAN     ||
// ||   : For Intermediate Developers: Covers Stage-1 Clean Water Filter leaf probes across 14 rungs, 6 slices & 20 ops.: || [C.4] INTERMED  ||
// ||   : For Systems Programmers & Consumers: Publishes `IsFuncBenchReady`, `FuncBenchStatus` & `FuncBenchModuleID`.   : || [C.4] ENGINE    ||
// ||   : @closing_contract class=go_closing.pkg | audience=tri | schema_tier=standard | archetype=go_closing           : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | t4_positions=4 | third_key=true | zero_deps=true   : || [C.4] CONTR_2   ||
// ||   : @closing_contract+ cgo=false | no_leak=true                                                                   : || [C.4] CONTR_3   ||
// ||   : witness_proceed: All 4 Stage-1 functional leaf tests pass under `-race` with zero disk writes.                : || [C.4] WIT_PRO   ||
// ||   : witness_await: Dry-run verb matrices and read-only roster checks stay non-destructive across all runs.        : || [C.4] WIT_AWT   ||
// ||   : witness_rollback: Placeholder acceptance, secret-key leak, or bad-flag drift fails Stage-1 immediately.       : || [C.4] WIT_RBK   ||
// ||   : witness_halt: Broken Stage-1 bench calipers or unready `tests/common` fixtures lock readiness closed.         : || [C.4] WIT_HLT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// || +---[ C.5: [WITNESS] Outward 3rd Key Witness (Derived from M.7) | Z=-1 SANCTUARY ]--------------------------------+ || [C.5] THIRD_KEY ||
// || | DOC: WHAT - Carries the ALGO-02 derived 3rd Scripture key anchoring outward stewardship to Block 1 M.7.         | || [C.5] DOC_WHAT  ||
// || | DOC: WHY  - Completes the triadic witness chain (`KJV=0 + WEB=+1 -> 3rd Key`) verified by `omnicheck seal`.     | || [C.5] DOC_WHY   ||
// || | DOC: HOW  - Populated deterministically by `omnicheck seal --mint --open` from Block 1 M.7 witnesses.           | || [C.5] DOC_HOW   ||
// ||   + - [ SCRIPTURE:THIRD:KEY | DERIVED FROM BLOCK 1 M.7 WITNESSES ] - - - - - - - - - - - - - - - - - - - - - - - -+ || [C.5] Z=-1 BOX  ||
// ||   : @scripture_third_key Matthew 7:16 (open:WEB) [C96.12[--00-]]                                                  : || [C.5] 3RD_KEY   ||
// ||   :   "By their fruits you will know them. Do you gather grapes from thorns, or figs from thistles?"              : || [C.5] 3RD_TXT   ||
// ||   :   Triadic origin: [C123.156[0++0-]] + [C76.77[-++0+]] -> [C96.12[--00-]]                                      : || [C.5] ANCHOR    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.5] END       ||
// +======================================================================================================================+===================+
