// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Host-RAM-Elastic Concurrency Governor  | [Z:+1] METADATA || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, chassis, scale, directional seams & invariants.    | || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Tri-Audience Purpose  : Everyday Builder, Intermediate Dev & Senior/CPI-SI RAM-elastic guarantees. | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 7> : {Toolchain, Validation, Ops & Publishing}/infra/omni/internal/runner/concurrency.go  | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track7.infra.omni.runner.concurrency                                                    | || [M.2] ID        ||
// || | @group         track7.infra.omni                                                                                | || [M.2] GROUP     ||
// || | @layer         Track 7 Layer 3 - Toolchain Autonomic Nervous System Conductor                                   | || [M.2] LAYER     ||
// || | @archetype     go_pkg | operational | std_only | zero_deps | cgo_disabled | tier_1_working                      | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> <governor> [ go_runner_concurrency ] | Option A 143+1 LF = 144 B                        | || [M.2] ONTOLOGY  ||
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
// || | @role          Probe Host RAM Headroom, Cap Horizontal Worker Pools & Run Baton-Staged `omni analyze t0`        | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; 5/5 +1:STANDARD Target)                                       | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | Go 1.26.8 stdlib-only | CGO_ENABLED=0 | static_binary                                | || [M.5] PROFILE   ||
// || | @scale         O(1) /proc/meminfo probe + bounded pool O(N/J) across 17 gcc -fanalyzer & 19 clang-tidy suites   | || [M.5] SCALE     ||
// || | @format        go_vault_package                                                                                 | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-trit <=> Option A 143+1 LF = 144 B                                 | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=16 | IDEAL=64 | MAX=256                                                     | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain lang:go pkg:runner concurrency:ram_elastic cgo:false zero_deps:true             | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: /proc/meminfo + runner.go | out: commands_ext.go + tests/unit/concurrency_test.go            | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; 80 banner).    | || [M.6] INVAR 1   ||
// || |                2. Never cross DefaultDesktopRAMReserveMiB (3072 MiB); explicit `-j` overrides clamp to RAM cap. | || [M.6] INVAR 2   ||
// || |                3. Vertical stage batons run strictly sequential: Stage 1 gcc -fanalyzer clears before Stage 2.  | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Psalms 74:17                                                                                   : || [KJV 0] ANCHOR  ||
// ||   :   "Thou hast set all the borders of the earth: thou hast made summer and winter." [C61.242[+++++]]            : || [KJV 0] TXT     ||
// ||   : @scripture_web Psalms 147:14                                                                                  : || [WEB +1] LIGHT  ||
// ||   :   "He makes peace in your borders. He fills you with the finest of the wheat." [C67.88[0--+0]]                : || [WEB +1] TXT    ||
// ||   :   Coordinates: [C61.242[+++++]] (Psalms 74:17) | [C67.88[0--+0]] (Psalms 147:14) dual-witness anchor          : || [M.7] ANCHOR    ||
// ||   : @principle     Firm memory borders let parallel workers move swiftly in peace without starving the host.      : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:ef65f1d5059300787141d653:5657ecca1fedd3739e511b0af93251c790ef60b2c5479712      : || [SEAL] ALGO-02  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Measures free host RAM before builds, tests, and static analysis so parallel jobs    : || [M.8] HUMAN     ||
// ||   :     speed up work safely without freezing or crashing your desktop IDE.                                       : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Implements `ProbeHostHeadroom`, `ComputeLadderJobs`, `RunBoundedPool` &        : || [M.8] INTERMED  ||
// ||   :     baton-staged 17-suite `gcc -fanalyzer` -> 19-suite `clang-tidy` sweeps with explicit `-j` RAM clamping.   : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Enforces baton-staged horizontal worker pools bounded by live         : || [M.8] ENGINE    ||
// ||   :     `(MemAvailable - 3072 MiB) / perWorkerMiB`, interleaving heavy/light TUs for `gcc -fanalyzer` Stage 1.    : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=go_metadata.pkg | modules=10 | tags=24 | seal=V2 | zero_deps=true | no_leak=true : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard                                                       : || [M.9] CONTR_2   ||
// ||   : Identity, 3072 MiB desktop reserve & ALGO-02 witness locked; yielding Static Hemisphere X to Block 2 Opening. : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | RAM BUDGETS, HEADROOM & PINS     | [Z:+1] OPENING  || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Imports | O.2 Budgets | O.3 Geometry Pins | O.4 Corridor/Types | O.5..6 Gate    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Concurrency Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]---------------+ || [REQ] O.0 INDEX ||
// || | - [class]  go_opening.pkg : Sibling `package runner` file governing RAM-elastic parallelism & `analyze t0`.     | || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] Package & Imports  : Pure Go 1.26 stdlib (`os/exec`, `runtime`, `sync/atomic`, `time`) only.   | || [O.0] ITEM_1    ||
// || | - [O.2]    [REQ] RAM & Worker Pins  : Empirically calibrated MiB/worker budgets & 3072 MiB desktop reserve.     | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Geometry & Rev     : Immutable Rev 5, suite quotas (17 Stage 1 / 19 Stage 2) & ladder pins.    | || [O.0] ITEM_3    ||
// || | - [O.4]    Corridor & Headroom POD  : MIN=16 / IDEAL=64 / MAX=256 corridor + `HostHeadroom` telemetry struct.   | || [O.0] ITEM_4    ||
// || | - [O.5..6] Tri-Aud & Intake Gate    : Everyday + Intermediate + Senior/CPI-SI model & `@intake_posture` gate.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Package Identity & Pure Go Stdlib Imports | Z=0 THRESHOLD ]--------------------------------------------+ || [REQ] O.1 IMPORT||
// || | DOC: WHAT - Joins `package runner` with pure Go stdlib I/O, exec, runtime, sync, atomic, string & timing pkgs.  | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees zero third-party modules and `CGO_ENABLED=0` static builds across every analyzer run.    | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Imports only standard library packages without pulling external concurrency or parsing frameworks.  | || [O.1] DOC_HOW   ||
package runner                                                                                                       // | || [O.1] PKG_DECL  ||
import (                                                                                                             // | || [O.1] IMP_OPEN  ||
    "bytes"                                                                                                          // | || [O.1] STD_BYT   ||
    "errors"                                                                                                         // | || [O.1] STD_ERR   ||
    "fmt"                                                                                                            // | || [O.1] STD_FMT   ||
    "os"                                                                                                             // | || [O.1] STD_OS    ||
    "os/exec"                                                                                                        // | || [O.1] STD_EXEC  ||
    "path/filepath"                                                                                                  // | || [O.1] STD_PATH  ||
    "runtime"                                                                                                        // | || [O.1] STD_RT    ||
    "strconv"                                                                                                        // | || [O.1] STD_SCV   ||
    "strings"                                                                                                        // | || [O.1] STD_STR   ||
    "sync"                                                                                                           // | || [O.1] STD_SYNC  ||
    "sync/atomic"                                                                                                    // | || [O.1] STD_ATOM  ||
    "time"                                                                                                           // | || [O.1] STD_TIME  ||
)                                                                                                                    // | || [O.1] IMP_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Empirically Calibrated Host RAM Reserve & Per-Worker Budgets | Z=0 BUDGETS ]---------------------------+ || [O.2] BUDGETS   ||
// || | DOC: WHAT - Locks desktop RAM reserve (3072 MiB) and measured per-worker MiB & max-slot caps for 4 job lanes.   | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Measured `gcc -fanalyzer` peaked at 3.73 GiB/TU vs `clang-tidy` at 235 MiB; budgets stop OOM loops. | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Declares exported constants read by `ComputeLadderJobs()`, `ProbeHostHeadroomFrom()` & unit tests.  | || [O.2] DOC_HOW   ||
const (                                                                                                              // | || [O.2] B_BEG     ||
    DefaultDesktopRAMReserveMiB int = 3072                                                                           // | || [O.2] RSV_3072  ||
    BuildWorkerRAMMiB           int = 384                                                                            // | || [O.2] BLD_384   ||
    BuildMaxWorkers             int = 10                                                                             // | || [O.2] BLD_MAX   ||
    CTestWorkerRAMMiB           int = 64                                                                             // | || [O.2] CT_64     ||
    CTestMaxWorkers             int = 10                                                                             // | || [O.2] CT_MAX    ||
    AnalyzeWorkerRAMMiB         int = 3584                                                                           // | || [O.2] AN_3584   ||
    AnalyzeMaxWorkers           int = 3                                                                              // | || [O.2] AN_MAX    ||
    TidyWorkerRAMMiB            int = 512                                                                            // | || [O.2] TD_512    ||
    TidyMaxWorkers              int = 4                                                                              // | || [O.2] TD_MAX    ||
)                                                                                                                    // | || [O.2] B_END     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Option A Geometry & Analyzer Stage Quota Pins | Z=0 PINS ]-----------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Pins Rev 5, Stage 1 floor suite count (17), Stage 2 total C suite count (19) & bit/trit symmetry.   | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives Block 4 `VerifyConcurrencyCalipers()` exact compile-time anchors for drift detection.         | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Declares exported uint32 constants matching sibling `runner.go` & `commands_ext.go` Rev 5 pins.     | || [O.3] DOC_HOW   ||
const (                                                                                                              // | || [O.3] P_BEG     ||
    ConcurrencyInterfaceRev uint32 = 5                                                                               // | || [O.3] REV5      ||
    AnalyzeStage1SuiteCount uint32 = 17                                                                              // | || [O.3] STG1_17   ||
    AnalyzeStage2SuiteCount uint32 = 19                                                                              // | || [O.3] STG2_19   ||
    ConcurrencyWordMinBits  uint32 = 16                                                                              // | || [O.3] BIT_MIN   ||
    ConcurrencyTritMinLanes uint32 = 8                                                                               // | || [O.3] TRT_MIN   ||
)                                                                                                                    // | || [O.3] P_END     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Elastic Fallback Corridor & HostHeadroom Telemetry POD | Z=0 ENVELOPE ]--------------------------------+ || [O.4] ENVELOPE  ||
// || | DOC: WHAT - Declares MIN=16/IDEAL=64/MAX=256 corridor bounds and `HostHeadroom` live telemetry snapshot struct. | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps headroom telemetry explicit, testable under mock `RootFS`, and uniform with sibling runners.  | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Defines immutable corridor constants plus the zero-allocation `HostHeadroom` value type.            | || [O.4] DOC_HOW   ||
const (                                                                                                              // | || [O.4] E_BEG     ||
    ConcurrencyFallbackMinCap uint32 = 16                                                                            // | || [O.4] MIN=16    ||
    ConcurrencyIdealCap       uint32 = 64                                                                            // | || [O.4] IDEAL=64  ||
    ConcurrencyMaxCap         uint32 = 256                                                                           // | || [O.4] MAX=256   ||
)                                                                                                                    // | || [O.4] E_END     ||
// HostHeadroom records passive host RAM headroom and computed elastic worker ceilings per lane.                     // | || [O.4] DOC_HH    ||
type HostHeadroom struct {                                                                                           // | || [O.4] TYPE_HH   ||
    Available       bool                                                                                             // | || [O.4] HH_AVL    ||
    MemTotalMiB     int                                                                                              // | || [O.4] HH_TOT    ||
    MemAvailableMiB int                                                                                              // | || [O.4] HH_MEM    ||
    ReserveMiB      int                                                                                              // | || [O.4] HH_RSV    ||
    CPUCount        int                                                                                              // | || [O.4] HH_CPU    ||
    OverrideJobs    int                                                                                              // | || [O.4] HH_OVR    ||
    BuildJobs       int                                                                                              // | || [O.4] HH_BLD    ||
    CTestJobs       int                                                                                              // | || [O.4] HH_CT     ||
    AnalyzeJobs     int                                                                                              // | || [O.4] HH_AN     ||
    TidyJobs        int                                                                                              // | || [O.4] HH_TD     ||
    Posture         StatusCode                                                                                       // | || [O.4] HH_POS    ||
}                                                                                                                    // | || [O.4] HH_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Sets safe RAM budgets upfront so `omni` runs multiple workers only when memory allows. : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Pins 3072 MiB desktop reserve, 4 per-lane RAM budgets, 17/19 analyzer suite      : || [O.5] INTERMED  ||
// ||   :   counts, and `HostHeadroom` PODs cleanly inside Block 2 before Block 3 probes `/proc/meminfo`.               : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Separates vertical stage batons (strictly sequential) from horizontal   : || [O.5] ENGINE    ||
// ||   :   worker pools bounded by live `/proc/meminfo` above the 3072 MiB desktop floor before Block 3 launches work. : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=go_opening.pkg | archetype=operational | zero_deps=true | cgo=false | wx_safe=true      : || [O.6] POSTURE   ||
// ||   : @intake_posture+ python=false | width_ceiling=143 | record_bytes=144 | no_leak=true | audience=tri            : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ schema_tier=standard                                                                         : || [O.6] POSTURE2  ||
// ||   : Equilibrium Confirmed: Reserve=3072 MiB, calibrated worker budgets & `HostHeadroom` locked ahead of Block 3.  : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Headroom Probe, Pool & Analyzer Stages   | [Z:+1] BODY     || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org | [B.1] Headroom & Budgets | [B.2] Bounded Pool & `cmdAnalyze` | [B.3] WHY & Contract       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart & Elastic Execution Flow (class=go_pkg | B.0->B.1..B.3) | Z=0 NAVIGATION MAP ]------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   RAM Probe & Math : `ComputeLadderJobs()`, `ProbeHostHeadroomFrom()`, `FormatSummary()`.      | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Pool & Analyze   : `RunBoundedPool()` + baton-staged 2-phase `cmdAnalyze()` (`gcc` -> `tidy`)| || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   WHY & Contract   : Desktop RAM protection & fail-closed stage baton contract to Block 4.     | || [B.0] ITEM_3    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Passive `/proc/meminfo` Headroom Probe & Elastic Job Math | Z=0 HEADROOM ]--------------------+ || [B.1] HEADROOM  ||
// || | DOC: WHAT - Parses `/proc/meminfo`, computes RAM-bounded worker ceilings, and clamps explicit `-j` overrides.   | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents OOM cascades on 16 GiB desktops while scaling smoothly on larger or tighter hosts.         | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Uses pure Go stdlib string parsing on `RootFS/proc/meminfo` and integer division above 3072 MiB.    | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: `/proc/meminfo` Parser & Per-Ladder Budget Calculator ]-------------------------------------------- | || [B.1.1] PROBE   ||
func parseMemInfoKiB(line string) (int, bool) {                                                                      // | || [B.1.1] FN_PKB  ||
    fields := strings.Fields(line)                                                                                   // | || [B.1.1] FLDS    ||
    if len(fields) < 2 {                                                                                             // | || [B.1.1] CHK_LN  ||
        return 0, false                                                                                              // | || [B.1.1] RET_FL  ||
    }                                                                                                                // | || [B.1.1] END_LN  ||
    val, err := strconv.Atoi(fields[1])                                                                              // | || [B.1.1] ATOI    ||
    if err != nil || val < 0 {                                                                                       // | || [B.1.1] CHK_AE  ||
        return 0, false                                                                                              // | || [B.1.1] RET_AE  ||
    }                                                                                                                // | || [B.1.1] END_AE  ||
    return val / 1024, true                                                                                          // | || [B.1.1] RET_MB  ||
}                                                                                                                    // | || [B.1.1] END_PKB ||
func readProcMemInfoMiB(path string) (int, int, bool) {                                                              // | || [B.1.1] FN_RMI  ||
    raw, err := os.ReadFile(path)                                                                                    // | || [B.1.1] RD_MI   ||
    if err != nil {                                                                                                  // | || [B.1.1] CHK_RE  ||
        return 0, 0, false                                                                                           // | || [B.1.1] RET_RE  ||
    }                                                                                                                // | || [B.1.1] END_RE  ||
    totalMiB, availMiB := 0, 0                                                                                       // | || [B.1.1] INI_MB  ||
    hasTotal, hasAvail := false, false                                                                               // | || [B.1.1] INI_OK  ||
    for _, line := range strings.Split(string(raw), "\n") {                                                          // | || [B.1.1] LP_MI   ||
        if strings.HasPrefix(line, "MemTotal:") {                                                                    // | || [B.1.1] IF_TOT  ||
            totalMiB, hasTotal = parseMemInfoKiB(line)                                                               // | || [B.1.1] PR_TOT  ||
        } else if strings.HasPrefix(line, "MemAvailable:") {                                                         // | || [B.1.1] IF_AVL  ||
            availMiB, hasAvail = parseMemInfoKiB(line)                                                               // | || [B.1.1] PR_AVL  ||
        }                                                                                                            // | || [B.1.1] END_IF  ||
    }                                                                                                                // | || [B.1.1] END_LP  ||
    if !hasTotal || !hasAvail || totalMiB <= 0 {                                                                     // | || [B.1.1] CHK_OK  ||
        return 0, 0, false                                                                                           // | || [B.1.1] RET_BAD ||
    }                                                                                                                // | || [B.1.1] END_OK  ||
    return totalMiB, availMiB, true                                                                                  // | || [B.1.1] RET_OK  ||
}                                                                                                                    // | || [B.1.1] END_RMI ||
// ComputeLadderJobs computes safe horizontal concurrency bounded by RAM reserve & CPUs.                             // | || [B.1.1] DOC_CLJ ||
func ComputeLadderJobs(                                                                                              // | || [B.1.1] FN_CLJ  ||
    memAvailMiB, reserveMiB, perWorkerMiB, maxWorkers, cpuCount int,                                                 // | || [B.1.1] FN_CLJ2 ||
) (int, StatusCode) {                                                                                                // | || [B.1.1] FN_CLJ3 ||
    if perWorkerMiB <= 0 {                                                                                           // | || [B.1.1] CHK_PW  ||
        return 1, StatusRollback                                                                                     // | || [B.1.1] RET_PW  ||
    }                                                                                                                // | || [B.1.1] END_PW  ||
    if maxWorkers < 1 {                                                                                              // | || [B.1.1] CHK_MW  ||
        maxWorkers = 1                                                                                               // | || [B.1.1] FIX_MW  ||
    }                                                                                                                // | || [B.1.1] END_MW  ||
    if cpuCount < 1 {                                                                                                // | || [B.1.1] CHK_CP  ||
        cpuCount = 1                                                                                                 // | || [B.1.1] FIX_CP  ||
    }                                                                                                                // | || [B.1.1] END_CP  ||
    if memAvailMiB <= 0 {                                                                                            // | || [B.1.1] CHK_MA  ||
        return 1, StatusAwait                                                                                        // | || [B.1.1] RET_MA  ||
    }                                                                                                                // | || [B.1.1] END_MA  ||
    usable := memAvailMiB - reserveMiB                                                                               // | || [B.1.1] USABLE  ||
    if usable < perWorkerMiB {                                                                                       // | || [B.1.1] CHK_US  ||
        return 1, StatusAwait                                                                                        // | || [B.1.1] RET_US  ||
    }                                                                                                                // | || [B.1.1] END_US  ||
    jobs := usable / perWorkerMiB                                                                                    // | || [B.1.1] DIV_JB  ||
    if jobs > cpuCount {                                                                                             // | || [B.1.1] CAP_CP  ||
        jobs = cpuCount                                                                                              // | || [B.1.1] SET_CP  ||
    }                                                                                                                // | || [B.1.1] END_CCP ||
    if jobs > maxWorkers {                                                                                           // | || [B.1.1] CAP_MW  ||
        jobs = maxWorkers                                                                                            // | || [B.1.1] SET_MW  ||
    }                                                                                                                // | || [B.1.1] END_CMW ||
    if jobs < 1 {                                                                                                    // | || [B.1.1] FLR_1   ||
        jobs = 1                                                                                                     // | || [B.1.1] SET_1   ||
    }                                                                                                                // | || [B.1.1] END_F1  ||
    return jobs, StatusProceed                                                                                       // | || [B.1.1] RET_JB  ||
}                                                                                                                    // | || [B.1.1] END_CLJ ||
func clampJobOverride(computed, overrideJobs int) int {                                                              // | || [B.1.1] FN_CLO  ||
    if computed < 1 {                                                                                                // | || [B.1.1] CHK_C1  ||
        computed = 1                                                                                                 // | || [B.1.1] FIX_C1  ||
    }                                                                                                                // | || [B.1.1] END_C1  ||
    if overrideJobs > 0 && overrideJobs < computed {                                                                 // | || [B.1.1] IF_LOW  ||
        return overrideJobs                                                                                          // | || [B.1.1] RET_LOW ||
    }                                                                                                                // | || [B.1.1] END_LOW ||
    return computed                                                                                                  // | || [B.1.1] RET_CAP ||
}                                                                                                                    // | || [B.1.1] END_CLO ||
// || | ---[ B.1.2: HostHeadroom Snapshot Probers & Status Formatter ]------------------------------------------------- | || [B.1.2] SNAP    ||
// ProbeHostHeadroomFrom inspects rootFS/proc/meminfo and computes RAM-safe elastic worker caps.                     // | || [B.1.2] DOC_PHF ||
func ProbeHostHeadroomFrom(rootFS string, cpuCount, overrideJobs int) HostHeadroom {                                 // | || [B.1.2] FN_PHF  ||
    if cpuCount < 1 {                                                                                                // | || [B.1.2] FIX_CPU ||
        cpuCount = 1                                                                                                 // | || [B.1.2] SET_CPU ||
    }                                                                                                                // | || [B.1.2] END_CPU ||
    h := HostHeadroom{                                                                                               // | || [B.1.2] INI_HH  ||
        ReserveMiB: DefaultDesktopRAMReserveMiB, CPUCount: cpuCount, OverrideJobs: overrideJobs,                     // | || [B.1.2] INI_H1  ||
        BuildJobs: 1, CTestJobs: 1, AnalyzeJobs: 1, TidyJobs: 1, Posture: StatusAwait,                               // | || [B.1.2] INI_H2  ||
    }                                                                                                                // | || [B.1.2] INI_HE  ||
    base := strings.TrimSpace(rootFS)                                                                                // | || [B.1.2] BASE_FS ||
    if base == "" {                                                                                                  // | || [B.1.2] IF_EMP  ||
        if runtime.GOOS != "linux" {                                                                                 // | || [B.1.2] NON_LNX ||
            return h                                                                                                 // | || [B.1.2] RET_NL  ||
        }                                                                                                            // | || [B.1.2] END_NL  ||
        base = "/"                                                                                                   // | || [B.1.2] DEF_RT  ||
    }                                                                                                                // | || [B.1.2] END_EMP ||
    tot, avail, ok := readProcMemInfoMiB(filepath.Join(base, "proc", "meminfo"))                                     // | || [B.1.2] RD_PROC ||
    if !ok {                                                                                                         // | || [B.1.2] CHK_OK  ||
        return h                                                                                                     // | || [B.1.2] RET_NOK ||
    }                                                                                                                // | || [B.1.2] END_OK  ||
    h.Available = true                                                                                               // | || [B.1.2] SET_AV  ||
    h.MemTotalMiB = tot                                                                                              // | || [B.1.2] SET_TT  ||
    h.MemAvailableMiB = avail                                                                                        // | || [B.1.2] SET_MA  ||
    bJobs, bSt := ComputeLadderJobs(                                                                                 // | || [B.1.2] CMP_BLD ||
        avail, h.ReserveMiB, BuildWorkerRAMMiB, BuildMaxWorkers, cpuCount)                                           // | || [B.1.2] CMP_BL2 ||
    cJobs, cSt := ComputeLadderJobs(                                                                                 // | || [B.1.2] CMP_CT  ||
        avail, h.ReserveMiB, CTestWorkerRAMMiB, CTestMaxWorkers, cpuCount)                                           // | || [B.1.2] CMP_CT2 ||
    aJobs, aSt := ComputeLadderJobs(                                                                                 // | || [B.1.2] CMP_AN  ||
        avail, h.ReserveMiB, AnalyzeWorkerRAMMiB, AnalyzeMaxWorkers, cpuCount)                                       // | || [B.1.2] CMP_AN2 ||
    tJobs, tSt := ComputeLadderJobs(                                                                                 // | || [B.1.2] CMP_TD  ||
        avail, h.ReserveMiB, TidyWorkerRAMMiB, TidyMaxWorkers, cpuCount)                                             // | || [B.1.2] CMP_TD2 ||
    h.BuildJobs = clampJobOverride(bJobs, overrideJobs)                                                              // | || [B.1.2] CLM_BLD ||
    h.CTestJobs = clampJobOverride(cJobs, overrideJobs)                                                              // | || [B.1.2] CLM_CT  ||
    h.AnalyzeJobs = clampJobOverride(aJobs, overrideJobs)                                                            // | || [B.1.2] CLM_AN  ||
    h.TidyJobs = clampJobOverride(tJobs, overrideJobs)                                                               // | || [B.1.2] CLM_TD  ||
    if bSt == StatusProceed && cSt == StatusProceed &&                                                               // | || [B.1.2] CHK_PR  ||
        aSt == StatusProceed && tSt == StatusProceed {                                                               // | || [B.1.2] CHK_PR2 ||
        h.Posture = StatusProceed                                                                                    // | || [B.1.2] POS_PR  ||
    }                                                                                                                // | || [B.1.2] END_PR  ||
    return h                                                                                                         // | || [B.1.2] RET_HH  ||
}                                                                                                                    // | || [B.1.2] END_PHF ||
// ProbeHostHeadroom probes live host `/proc/meminfo` using runtime.NumCPU().                                        // | || [B.1.2] DOC_PH  ||
func ProbeHostHeadroom(overrideJobs int) HostHeadroom {                                                              // | || [B.1.2] FN_PH   ||
    return ProbeHostHeadroomFrom("", runtime.NumCPU(), overrideJobs)                                                 // | || [B.1.2] RET_PH  ||
}                                                                                                                    // | || [B.1.2] END_PH  ||
// FormatSummary renders a concise single-line headroom and worker cap telemetry card.                               // | || [B.1.2] DOC_FS  ||
func (h HostHeadroom) FormatSummary() string {                                                                       // | || [B.1.2] FN_FS   ||
    posture := "0:AWAIT"                                                                                             // | || [B.1.2] POS_0   ||
    if h.Posture == StatusProceed {                                                                                  // | || [B.1.2] IF_PR   ||
        posture = "+1:PROCEED"                                                                                       // | || [B.1.2] POS_1   ||
    }                                                                                                                // | || [B.1.2] END_PR  ||
    if !h.Available {                                                                                                // | || [B.1.2] IF_UNAV ||
        return fmt.Sprintf("unavailable (fail-safe j=1, reserve=%dMiB) [%s]", h.ReserveMiB, posture)                 // | || [B.1.2] RET_UN  ||
    }                                                                                                                // | || [B.1.2] END_UN  ||
    return fmt.Sprintf(                                                                                              // | || [B.1.2] RET_F0  ||
        "avail=%dMiB/%dMiB reserve=%dMiB jobs(build=%d ctest=%d analyze=%d tidy=%d) [%s]",                           // | || [B.1.2] RET_F1  ||
        h.MemAvailableMiB, h.MemTotalMiB, h.ReserveMiB,                                                              // | || [B.1.2] RET_F2  ||
        h.BuildJobs, h.CTestJobs, h.AnalyzeJobs, h.TidyJobs, posture)                                                // | || [B.1.2] RET_F3  ||
}                                                                                                                    // | || [B.1.2] END_FS  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Bounded Worker Pool & Baton-Staged `omni analyze t0` | Z=0 ANALYZE ]------------------------+ || [B.2] ANALYZE   ||
// || | DOC: WHAT - Runs deterministic race-safe horizontal pools & 2-stage Track 0 static analysis (`gcc` -> `tidy`).  | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Stage 1 (`gcc -fanalyzer`) and Stage 2 (`clang-tidy`) strictly separated by a fail-closed gate| || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Interleaves heavy/light floor TUs in Stage 1 (`-c -o /dev/null`) then sweeps all 15 TUs in Stage 2. | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Deterministic Fail-Closed Bounded Worker Pool (`RunBoundedPool`) ]--------------------------------- | || [B.2.1] POOL    ||
// RunBoundedPool executes fn over items with <= workers concurrency and deterministic index order.                  // | || [B.2.1] DOC_RBP ||
func RunBoundedPool(                                                                                                 // | || [B.2.1] FN_RBP1 ||
    workers int, items []string, fn func(idx int, item string) (string, error),                                      // | || [B.2.1] FN_RBP2 ||
) ([]string, error) {                                                                                                // | || [B.2.1] FN_RBP3 ||
    n := len(items)                                                                                                  // | || [B.2.1] N_ITM   ||
    if n == 0 {                                                                                                      // | || [B.2.1] CHK_EMP ||
        return nil, nil                                                                                              // | || [B.2.1] RET_EMP ||
    }                                                                                                                // | || [B.2.1] END_EMP ||
    if workers < 1 {                                                                                                 // | || [B.2.1] FIX_W1  ||
        workers = 1                                                                                                  // | || [B.2.1] SET_W1  ||
    }                                                                                                                // | || [B.2.1] END_W1  ||
    if workers > n {                                                                                                 // | || [B.2.1] CAP_WN  ||
        workers = n                                                                                                  // | || [B.2.1] SET_WN  ||
    }                                                                                                                // | || [B.2.1] END_WN  ||
    outputs := make([]string, n)                                                                                     // | || [B.2.1] MK_OUT  ||
    errs := make([]error, n)                                                                                         // | || [B.2.1] MK_ERR  ||
    var nextIdx atomic.Int64                                                                                         // | || [B.2.1] AT_IDX  ||
    var failed atomic.Bool                                                                                           // | || [B.2.1] AT_FAIL ||
    var wg sync.WaitGroup                                                                                            // | || [B.2.1] WG      ||
    for w := 0; w < workers; w++ {                                                                                   // | || [B.2.1] LP_WRK  ||
        wg.Add(1)                                                                                                    // | || [B.2.1] WG_ADD  ||
        go func() {                                                                                                  // | || [B.2.1] GO_WRK  ||
            defer wg.Done()                                                                                          // | || [B.2.1] WG_DN   ||
            for {                                                                                                    // | || [B.2.1] LP_ITM  ||
                if failed.Load() {                                                                                   // | || [B.2.1] CHK_FL  ||
                    return                                                                                           // | || [B.2.1] STP_FL  ||
                }                                                                                                    // | || [B.2.1] END_FL  ||
                i := int(nextIdx.Add(1) - 1)                                                                         // | || [B.2.1] POP_I   ||
                if i >= n {                                                                                          // | || [B.2.1] CHK_DN  ||
                    return                                                                                           // | || [B.2.1] STP_DN  ||
                }                                                                                                    // | || [B.2.1] END_DN  ||
                out, err := fn(i, items[i])                                                                          // | || [B.2.1] CALL_FN ||
                outputs[i] = out                                                                                     // | || [B.2.1] SET_OUT ||
                if err != nil {                                                                                      // | || [B.2.1] CHK_ER  ||
                    errs[i] = err                                                                                    // | || [B.2.1] SET_ER  ||
                    failed.Store(true)                                                                               // | || [B.2.1] MRK_FL  ||
                    return                                                                                           // | || [B.2.1] STP_ER  ||
                }                                                                                                    // | || [B.2.1] END_ER  ||
            }                                                                                                        // | || [B.2.1] END_LPI ||
        }()                                                                                                          // | || [B.2.1] END_GO  ||
    }                                                                                                                // | || [B.2.1] END_LPW ||
    wg.Wait()                                                                                                        // | || [B.2.1] WG_WT   ||
    for i := 0; i < n; i++ {                                                                                         // | || [B.2.1] LP_ERR  ||
        if errs[i] != nil {                                                                                          // | || [B.2.1] HIT_ER  ||
            return outputs, errs[i]                                                                                  // | || [B.2.1] RET_ER  ||
        }                                                                                                            // | || [B.2.1] END_HER ||
    }                                                                                                                // | || [B.2.1] END_LPE ||
    return outputs, nil                                                                                              // | || [B.2.1] RET_OK  ||
}                                                                                                                    // | || [B.2.1] END_RBP ||
// || | ---[ B.2.2: Interleaved Track 0 Analyzer Suite Lists & Baton-Staged `cmdAnalyze()` ]--------------------------- | || [B.2.2] CMD_AN  ||
func track0Stage1Suites() []string {                                                                                 // | || [B.2.2] FN_S1S  ||
    return []string{                                                                                                 // | || [B.2.2] S1_OPEN ||
        "prelude/c_prelude_test.c",                                                                                  // | || [B.2.2] S1_01   ||
        "time/c_time_test.c",                                                                                        // | || [B.2.2] S1_02   ||
        "scan/c_scan_test.c",                                                                                        // | || [B.2.2] S1_03   ||
        "integrity/c_integrity_test.c",                                                                              // | || [B.2.2] S1_04   ||
        "trit/c_trit_test.c",                                                                                        // | || [B.2.2] S1_05   ||
        "sentinels/c_sentinels_test.c",                                                                              // | || [B.2.2] S1_06   ||
        "std/c_std_test.c",                                                                                          // | || [B.2.2] S1_07   ||
        "vault/c_vault_test.c",                                                                                      // | || [B.2.2] S1_07B  ||
        "chassis/c_chassis_test.c",                                                                                  // | || [B.2.2] S1_08   ||
        "registers/c_registers_test.c",                                                                              // | || [B.2.2] S1_09   ||
        "isa/c_isa_test.c",                                                                                          // | || [B.2.2] S1_09B  ||
        "capabilities/c_capabilities_test.c",                                                                        // | || [B.2.2] S1_10   ||
        "fs/c_fs_test.c",                                                                                            // | || [B.2.2] S1_11   ||
        "landmarks/c_landmarks_test.c",                                                                              // | || [B.2.2] S1_11B  ||
        "embodiment/c_embodiment_test.c",                                                                            // | || [B.2.2] S1_12   ||
        "sabbath/c_sabbath_test.c",                                                                                  // | || [B.2.2] S1_13   ||
        "quarantine/c_quarantine_test.c",                                                                            // | || [B.2.2] S1_14   ||
    }                                                                                                                // | || [B.2.2] S1_END  ||
}                                                                                                                    // | || [B.2.2] END_S1S ||
func track0Stage2Suites() []string {                                                                                 // | || [B.2.2] FN_S2S  ||
    base := track0Stage1Suites()                                                                                     // | || [B.2.2] S2_BASE ||
    return append(base,                                                                                              // | || [B.2.2] S2_APP1 ||
        "orchestrator/c_bedrock_orchestrator_test.c",                                                                // | || [B.2.2] S2_12   ||
        "readers/c_dual_reader_parity.c",                                                                            // | || [B.2.2] S2_13   ||
    )                                                                                                                // | || [B.2.2] S2_END  ||
}                                                                                                                    // | || [B.2.2] END_S2S ||
func clangTidyAnalyzerChecks() string {                                                                              // | || [B.2.2] FN_CHK  ||
    return "-*,clang-analyzer-*," +                                                                                  // | || [B.2.2] CHK_1   ||
        "-clang-analyzer-security.insecureAPI.DeprecatedOrUnsafeBufferHandling," +                                   // | || [B.2.2] CHK_2   ||
        "-clang-analyzer-optin.core.EnumCastOutOfRange"                                                              // | || [B.2.2] CHK_3   ||
}                                                                                                                    // | || [B.2.2] END_CHK ||
func resolveAnalyzerBin(candidates ...string) string {                                                               // | || [B.2.2] FN_RBN  ||
    for _, name := range candidates {                                                                                // | || [B.2.2] LP_BIN  ||
        if p, err := exec.LookPath(name); err == nil && p != "" {                                                    // | || [B.2.2] LKP_BIN ||
            return name                                                                                              // | || [B.2.2] RET_BIN ||
        }                                                                                                            // | || [B.2.2] END_LKP ||
    }                                                                                                                // | || [B.2.2] END_LPB ||
    return ""                                                                                                        // | || [B.2.2] RET_NIL ||
}                                                                                                                    // | || [B.2.2] END_RBN ||
func (c *Context) runBufferedTool(bin string, args []string) (string, time.Duration, error) {                        // | || [B.2.2] FN_RBT  ||
    start := time.Now()                                                                                              // | || [B.2.2] T_START ||
    cmd := exec.Command(bin, args...)                                                                                // | || [B.2.2] MK_CMD  ||
    cmd.Dir = c.Root                                                                                                 // | || [B.2.2] SET_DIR ||
    cmd.Env = c.withTargetEnv(nil)                                                                                   // | || [B.2.2] SET_ENV ||
    var buf bytes.Buffer                                                                                             // | || [B.2.2] MK_BUF  ||
    cmd.Stdout = &buf                                                                                                // | || [B.2.2] SET_OUT ||
    cmd.Stderr = &buf                                                                                                // | || [B.2.2] SET_ERR ||
    err := cmd.Run()                                                                                                 // | || [B.2.2] DO_RUN  ||
    return buf.String(), time.Since(start), err                                                                      // | || [B.2.2] RET_RBT ||
}                                                                                                                    // | || [B.2.2] END_RBT ||
func (c *Context) flushPoolLines(lines []string) {                                                                   // | || [B.2.2] FN_FPL  ||
    for _, ln := range lines {                                                                                       // | || [B.2.2] LP_FPL  ||
        if ln != "" {                                                                                                // | || [B.2.2] CHK_LN  ||
            _, _ = fmt.Fprint(c.Out, ln)                                                                             // | || [B.2.2] PRT_LN  ||
        }                                                                                                            // | || [B.2.2] END_LN  ||
    }                                                                                                                // | || [B.2.2] END_LPF ||
}                                                                                                                    // | || [B.2.2] END_FPL ||
func (c *Context) cmdAnalyze() error {                                                                               // | || [B.2.2] FN_AN   ||
    tid := "t0"                                                                                                      // | || [B.2.2] AN_DEF  ||
    if c.Opts.Target != "" && c.Opts.Target != "all" {                                                               // | || [B.2.2] IF_TGT  ||
        tid = c.Opts.Target                                                                                          // | || [B.2.2] SET_TGT ||
    }                                                                                                                // | || [B.2.2] END_TGT ||
    if tid != "t0" && tid != "track0" && tid != "0" {                                                                // | || [B.2.2] CHK_T0  ||
        return fmt.Errorf("analyze currently supports t0, got %q", tid)                                              // | || [B.2.2] ERR_T0  ||
    }                                                                                                                // | || [B.2.2] END_CT0 ||
    _, td, err := c.track0Pair()                                                                                     // | || [B.2.2] GET_T0  ||
    if err != nil {                                                                                                  // | || [B.2.2] CHK_T0E ||
        return err                                                                                                   // | || [B.2.2] RET_T0E ||
    }                                                                                                                // | || [B.2.2] END_T0E ||
    incDir := filepath.Join(td.AbsPath, "include")                                                                   // | || [B.2.2] INC_DIR ||
    unitRoot := filepath.Join(td.AbsPath, "tests", "unit", "bedrock")                                                // | || [B.2.2] UNT_DIR ||
    gccBin := resolveAnalyzerBin("gcc-15", "gcc")                                                                    // | || [B.2.2] RES_GCC ||
    if gccBin == "" {                                                                                                // | || [B.2.2] CHK_GCC ||
        if !c.Opts.DryRun {                                                                                          // | || [B.2.2] LIVE_NG ||
            return errors.New("analyze stage1 requires gcc-15 or gcc in PATH")                                       // | || [B.2.2] ERR_NG  ||
        }                                                                                                            // | || [B.2.2] END_LNG ||
        gccBin = "gcc-15"                                                                                            // | || [B.2.2] DRY_GCC ||
    }                                                                                                                // | || [B.2.2] END_GCC ||
    h1 := ProbeHostHeadroom(c.Opts.Jobs)                                                                             // | || [B.2.2] PRB_H1  ||
    var dag *Track0DAG                                                                                               // | || [B.2.2] AN_DAG  ||
    var ldg *BatonLedger                                                                                             // | || [B.2.2] AN_LDG  ||
    if !c.Opts.DryRun {                                                                                              // | || [B.2.2] LD_LIVE ||
        d, dErr := BuildTrack0DAG(td.AbsPath)                                                                        // | || [B.2.2] DO_DAG  ||
        if dErr != nil {                                                                                             // | || [B.2.2] CHK_DAG ||
            return dErr                                                                                              // | || [B.2.2] RET_DAG ||
        }                                                                                                            // | || [B.2.2] END_DAG ||
        dag = d                                                                                                      // | || [B.2.2] SET_DAG ||
        ldg = LoadBatonLedger(c.Root)                                                                                // | || [B.2.2] DO_LDG  ||
    }                                                                                                                // | || [B.2.2] END_LV  ||
    lblFilter := strings.TrimSpace(c.Opts.Label)                                                                     // | || [B.2.2] LBL_FLT ||
    filterSuites := func(raw []string) []string {                                                                    // | || [B.2.2] FN_FLT  ||
        if lblFilter == "" {                                                                                         // | || [B.2.2] NO_FLT  ||
            return raw                                                                                               // | || [B.2.2] RET_RAW ||
        }                                                                                                            // | || [B.2.2] END_NF  ||
        var out []string                                                                                             // | || [B.2.2] SL_FLT  ||
        for _, r := range raw {                                                                                      // | || [B.2.2] LP_FLT  ||
            if strings.Contains(r, lblFilter) {                                                                      // | || [B.2.2] HIT_FLT ||
                out = append(out, r)                                                                                 // | || [B.2.2] ADD_FLT ||
            }                                                                                                        // | || [B.2.2] END_HF  ||
        }                                                                                                            // | || [B.2.2] END_LF  ||
        return out                                                                                                   // | || [B.2.2] RET_FLT ||
    }                                                                                                                // | || [B.2.2] END_FN  ||
    s1Rels := filterSuites(track0Stage1Suites())                                                                     // | || [B.2.2] S1_RELS ||
    s1Paths := make([]string, len(s1Rels))                                                                           // | || [B.2.2] S1_PTHS ||
    for i, r := range s1Rels {                                                                                       // | || [B.2.2] LP_S1P  ||
        s1Paths[i] = filepath.Join(unitRoot, filepath.FromSlash(r))                                                  // | || [B.2.2] MK_S1P  ||
    }                                                                                                                // | || [B.2.2] END_S1P ||
    _, _ = fmt.Fprintf(c.Out,                                                                                        // | || [B.2.2] PRT_S1H ||
        "OMNI [analyze t0] Stage 1/2: %s -fanalyzer (%d floors, j=%d, avail=%dMiB, rsv=%dMiB)\n",                    // | || [B.2.2] PRT_S1A ||
        gccBin, len(s1Paths), h1.AnalyzeJobs, h1.MemAvailableMiB, h1.ReserveMiB)                                     // | || [B.2.2] PRT_S1B ||
    var s1Baton, s1Live atomic.Int64                                                                                 // | || [B.2.2] S1_CNT  ||
    s1ToolSig := "stage1:" + gccBin + ":-std=c23:-fanalyzer:-Wall:-Wextra:-Wpedantic:-Werror"                        // | || [B.2.2] S1_SIG  ||
    s1Fn := func(idx int, src string) (string, error) {                                                              // | || [B.2.2] RUN_S1  ||
        args := []string{                                                                                            // | || [B.2.2] S1_A0   ||
            "-std=c23", "-fanalyzer", "-Wall", "-Wextra", "-Wpedantic", "-Werror",                                   // | || [B.2.2] S1_A1   ||
            "-c", "-o", os.DevNull, "-I", incDir, src,                                                               // | || [B.2.2] S1_A2   ||
        }                                                                                                            // | || [B.2.2] S1_AE   ||
        if c.Opts.DryRun {                                                                                           // | || [B.2.2] S1_DRY  ||
            return fmt.Sprintf("[DRY-RUN] [S1 %02d/%02d] %s %s\n",                                                   // | || [B.2.2] S1_DR1  ||
                idx+1, len(s1Paths), gccBin, strings.Join(args, " ")), nil                                           // | || [B.2.2] S1_DR2  ||
        }                                                                                                            // | || [B.2.2] END_S1D ||
        base := filepath.Base(src)                                                                                   // | || [B.2.2] S1_BASE ||
        bKey := "t0:s1:" + s1Rels[idx]                                                                               // | || [B.2.2] S1_BKEY ||
        unitRel := "tests/unit/bedrock/" + s1Rels[idx]                                                               // | || [B.2.2] S1_UREL ||
        dig, dErr := TUClosureSemanticDigest(dag, unitRel, s1ToolSig)                                                // | || [B.2.2] S1_DIG  ||
        if dErr == nil && ldg != nil {                                                                               // | || [B.2.2] S1_CHK  ||
            if hit, reu, lim := ldg.CheckAndTouch(bKey, dig, c.Opts.Force); hit {                                    // | || [B.2.2] S1_HIT  ||
                s1Baton.Add(1)                                                                                       // | || [B.2.2] S1_INC  ||
                return fmt.Sprintf("  [S1 %02d/%02d BATON] %-32s (0ms %d/%d)\n",                                     // | || [B.2.2] S1_BM1  ||
                    idx+1, len(s1Paths), base, reu, lim), nil                                                        // | || [B.2.2] S1_BM2  ||
            }                                                                                                        // | || [B.2.2] END_S1H ||
        }                                                                                                            // | || [B.2.2] END_S1C ||
        out, dur, rErr := c.runBufferedTool(gccBin, args)                                                            // | || [B.2.2] S1_EXEC ||
        if rErr != nil {                                                                                             // | || [B.2.2] S1_ERR  ||
            msg := fmt.Sprintf("  [S1 %02d/%02d FAIL] %-32s (%dms)\n%s",                                             // | || [B.2.2] S1_FM1  ||
                idx+1, len(s1Paths), base, dur.Milliseconds(), out)                                                  // | || [B.2.2] S1_FM2  ||
            return msg, fmt.Errorf("stage1 gcc -fanalyzer failed on %s: %w", base, rErr)                             // | || [B.2.2] S1_FRET ||
        }                                                                                                            // | || [B.2.2] END_S1E ||
        s1Live.Add(1)                                                                                                // | || [B.2.2] S1_LV   ||
        if dErr == nil && ldg != nil {                                                                               // | || [B.2.2] S1_MNT  ||
            ldg.Mint(bKey, dig, "semantic", dur.Milliseconds())                                                      // | || [B.2.2] DO_S1M  ||
        }                                                                                                            // | || [B.2.2] END_S1M ||
        return fmt.Sprintf("  [S1 %02d/%02d OK  ] %-32s (%dms)\n",                                                   // | || [B.2.2] S1_OK1  ||
            idx+1, len(s1Paths), base, dur.Milliseconds()), nil                                                      // | || [B.2.2] S1_OK2  ||
    }                                                                                                                // | || [B.2.2] END_S1F ||
    s1Out, s1Err := RunBoundedPool(h1.AnalyzeJobs, s1Paths, s1Fn)                                                    // | || [B.2.2] END_RS1 ||
    c.flushPoolLines(s1Out)                                                                                          // | || [B.2.2] FLS_S1  ||
    if ldg != nil {                                                                                                  // | || [B.2.2] SV_S1L  ||
        _ = ldg.Save()                                                                                               // | || [B.2.2] DO_SV1  ||
    }                                                                                                                // | || [B.2.2] END_SV1 ||
    if s1Err != nil {                                                                                                // | || [B.2.2] CHK_S1E ||
        return s1Err                                                                                                 // | || [B.2.2] RET_S1E ||
    }                                                                                                                // | || [B.2.2] END_CS1 ||
    h2 := ProbeHostHeadroom(c.Opts.Jobs)                                                                             // | || [B.2.2] PRB_H2  ||
    s2Rels := filterSuites(track0Stage2Suites())                                                                     // | || [B.2.2] S2_RELS ||
    s2Paths := make([]string, len(s2Rels))                                                                           // | || [B.2.2] S2_PTHS ||
    for i, r := range s2Rels {                                                                                       // | || [B.2.2] LP_S2P  ||
        s2Paths[i] = filepath.Join(unitRoot, filepath.FromSlash(r))                                                  // | || [B.2.2] MK_S2P  ||
    }                                                                                                                // | || [B.2.2] END_S2P ||
    tidyBin := resolveAnalyzerBin("clang-tidy-21", "clang-tidy")                                                     // | || [B.2.2] RES_TDY ||
    tidyRan, tidyJobs := 0, 0                                                                                        // | || [B.2.2] TDY_CNT ||
    var s2Baton, s2Live atomic.Int64                                                                                 // | || [B.2.2] S2_CNT  ||
    if c.Opts.NoTools || (!c.Opts.DryRun && tidyBin == "") {                                                         // | || [B.2.2] SKP_TDY ||
        _, _ = fmt.Fprintln(c.Out, "OMNI [analyze t0] Stage 2/2: clang-tidy [0:AWAIT skipped]")                      // | || [B.2.2] PRT_SKP ||
    } else {                                                                                                         // | || [B.2.2] DO_TDY  ||
        if tidyBin == "" {                                                                                           // | || [B.2.2] DRY_TDY ||
            tidyBin = "clang-tidy-21"                                                                                // | || [B.2.2] SET_DTY ||
        }                                                                                                            // | || [B.2.2] END_DTY ||
        tidyJobs = h2.TidyJobs                                                                                       // | || [B.2.2] SET_TJ  ||
        checks := clangTidyAnalyzerChecks()                                                                          // | || [B.2.2] GET_CHK ||
        s2ToolSig := "stage2:" + tidyBin + ":" + checks + ":-std=c23"                                                // | || [B.2.2] S2_SIG  ||
        _, _ = fmt.Fprintf(c.Out,                                                                                    // | || [B.2.2] PRT_S2H ||
            "OMNI [analyze t0] Stage 2/2: %s (%d suites, j=%d, avail=%dMiB, rsv=%dMiB)\n",                           // | || [B.2.2] PRT_S2A ||
            tidyBin, len(s2Paths), tidyJobs, h2.MemAvailableMiB, h2.ReserveMiB)                                      // | || [B.2.2] PRT_S2B ||
        s2Fn := func(idx int, src string) (string, error) {                                                          // | || [B.2.2] RUN_S2  ||
            args := []string{                                                                                        // | || [B.2.2] S2_A0   ||
                "--quiet", "-checks=" + checks, "-warnings-as-errors=*", src,                                        // | || [B.2.2] S2_A1   ||
                "--", "-std=c23", "-I", incDir,                                                                      // | || [B.2.2] S2_A2   ||
            }                                                                                                        // | || [B.2.2] S2_AE   ||
            if c.Opts.DryRun {                                                                                       // | || [B.2.2] S2_DRY  ||
                return fmt.Sprintf("[DRY-RUN] [S2 %02d/%02d] %s %s\n",                                               // | || [B.2.2] S2_DR1  ||
                    idx+1, len(s2Paths), tidyBin, strings.Join(args, " ")), nil                                      // | || [B.2.2] S2_DR2  ||
            }                                                                                                        // | || [B.2.2] END_S2D ||
            base := filepath.Base(src)                                                                               // | || [B.2.2] S2_BASE ||
            bKey := "t0:s2:" + s2Rels[idx]                                                                           // | || [B.2.2] S2_BKEY ||
            unitRel := "tests/unit/bedrock/" + s2Rels[idx]                                                           // | || [B.2.2] S2_UREL ||
            dig, dErr := TUClosureSemanticDigest(dag, unitRel, s2ToolSig)                                            // | || [B.2.2] S2_DIG  ||
            if dErr == nil && ldg != nil {                                                                           // | || [B.2.2] S2_CHK  ||
                if hit, reu, lim := ldg.CheckAndTouch(bKey, dig, c.Opts.Force); hit {                                // | || [B.2.2] S2_HIT  ||
                    s2Baton.Add(1)                                                                                   // | || [B.2.2] S2_INC  ||
                    return fmt.Sprintf("  [S2 %02d/%02d BATON] %-32s (0ms %d/%d)\n",                                 // | || [B.2.2] S2_BM1  ||
                        idx+1, len(s2Paths), base, reu, lim), nil                                                    // | || [B.2.2] S2_BM2  ||
                }                                                                                                    // | || [B.2.2] END_S2H ||
            }                                                                                                        // | || [B.2.2] END_S2C ||
            out, dur, rErr := c.runBufferedTool(tidyBin, args)                                                       // | || [B.2.2] S2_EXEC ||
            if rErr != nil {                                                                                         // | || [B.2.2] S2_ERR  ||
                msg := fmt.Sprintf("  [S2 %02d/%02d FAIL] %-32s (%dms)\n%s",                                         // | || [B.2.2] S2_FM1  ||
                    idx+1, len(s2Paths), base, dur.Milliseconds(), out)                                              // | || [B.2.2] S2_FM2  ||
                return msg, fmt.Errorf("stage2 clang-tidy failed on %s: %w", base, rErr)                             // | || [B.2.2] S2_FRET ||
            }                                                                                                        // | || [B.2.2] END_S2E ||
            s2Live.Add(1)                                                                                            // | || [B.2.2] S2_LV   ||
            if dErr == nil && ldg != nil {                                                                           // | || [B.2.2] S2_MNT  ||
                ldg.Mint(bKey, dig, "semantic", dur.Milliseconds())                                                  // | || [B.2.2] DO_S2M  ||
            }                                                                                                        // | || [B.2.2] END_S2M ||
            return fmt.Sprintf("  [S2 %02d/%02d OK  ] %-32s (%dms)\n",                                               // | || [B.2.2] S2_OK1  ||
                idx+1, len(s2Paths), base, dur.Milliseconds()), nil                                                  // | || [B.2.2] S2_OK2  ||
        }                                                                                                            // | || [B.2.2] END_S2F ||
        s2Out, s2Err := RunBoundedPool(tidyJobs, s2Paths, s2Fn)                                                      // | || [B.2.2] END_RS2 ||
        c.flushPoolLines(s2Out)                                                                                      // | || [B.2.2] FLS_S2  ||
        if ldg != nil {                                                                                              // | || [B.2.2] SV_S2L  ||
            _ = ldg.Save()                                                                                           // | || [B.2.2] DO_SV2  ||
        }                                                                                                            // | || [B.2.2] END_SV2 ||
        if s2Err != nil {                                                                                            // | || [B.2.2] CHK_S2E ||
            return s2Err                                                                                             // | || [B.2.2] RET_S2E ||
        }                                                                                                            // | || [B.2.2] END_CS2 ||
        tidyRan = len(s2Paths)                                                                                       // | || [B.2.2] SET_TRN ||
    }                                                                                                                // | || [B.2.2] END_TDY ||
    hf := ProbeHostHeadroom(c.Opts.Jobs)                                                                             // | || [B.2.2] PRB_HF  ||
    _, _ = fmt.Fprintf(c.Out,                                                                                        // | || [B.2.2] PRT_V1  ||
        "OMNI [analyze t0] stage1_gcc=%d/%d (j=%d live=%d baton=%d) "+                                               // | || [B.2.2] PRT_V2  ||
            "stage2_tidy=%d/%d (j=%d live=%d baton=%d) "+                                                            // | || [B.2.2] PRT_V3  ||
            "mem_avail=%dMiB reserve=%dMiB VERDICT: +1:PROCEED\n",                                                   // | || [B.2.2] PRT_V3B ||
        len(s1Paths), len(s1Paths), h1.AnalyzeJobs, s1Live.Load(), s1Baton.Load(),                                   // | || [B.2.2] PRT_V4  ||
        tidyRan, len(s2Paths), tidyJobs, s2Live.Load(), s2Baton.Load(),                                              // | || [B.2.2] PRT_V4B ||
        hf.MemAvailableMiB, hf.ReserveMiB)                                                                           // | || [B.2.2] PRT_V5  ||
    return nil                                                                                                       // | || [B.2.2] RET_AN  ||
}                                                                                                                    // | || [B.2.2] END_AN  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// ||   + - [ B.3: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.3] Z=-1 BOX  ||
// ||   : For Everyday Builders: Runs static analysis in two safe waves so `gcc -fanalyzer` and `clang-tidy` move fast  : || [B.3] HUMAN     ||
// ||   :   without ever overwhelming desktop memory or garbling terminal output.                                       : || [B.3] HUMAN+    ||
// ||   : For Intermediate Developers: Parses `/proc/meminfo` headroom above 3072 MiB to bound horizontal worker pools  : || [B.3] INTERMED  ||
// ||   :   across 17 Stage-1 GCC suites and 19 Stage-2 `clang-tidy` suites with deterministic baton reuse.             : || [B.3] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep `go_body.pkg` RAM-elastic concurrency governor (`CGO_ENABLED=0`: || [B.3] ENGINE    ||
// ||   :   and atomic fail-closed pool ordering) yielding cleanly to Block 4 Cell-Level DAR verification.              : || [B.3] ENGINE+   ||
// ||   : @body_contract class=go_body.pkg | archetype=operational | cgo=false | zero_deps=true | stages=2              : || [B.3] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=4                            : || [B.3] CONTRACT+ ||
// ||   : Concurrency governor & analyzer baton sealed inside 143+1 cols; yielding cleanly to Block 4 Cell DAR Bench.   : || [B.3] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.3] FLOOR     ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Concurrency Bench      | [Z:+1] AUDIT    || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | A.1 Always | A.2 Never | A.3 Assert | A.4 Emerge+DAR | A.5 Proof | A.6 WHY             || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Concurrency Cell Bench (class=go_audit.pkg | A.0->A.1..A.6) | Z=0 BENCH ]-------------------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Always Pass  : `VerifyConcurrencyCalipers()` locks Rev 5, 3072 MiB reserve & stage quotas.   | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] Never Fail   : `ProbeConcurrencyLadder()` proves low/nominal/high RAM math & override clamps.| || [A.0] ITEM_2    ||
// || | - [A.3] [ASSERT]   Assertions   : `PreflightConcurrency()` locks calipers, math ladder & 17/19 suite manifests. | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   Triad & DAR  : `ConcurrencyTriadGate()` + `DAR_MAP 1..4` recovery coordinates.               | || [A.0] ITEM_4    ||
// || | - [A.5] [PROOF]    Proof Sheet  : Synthesized VALID / SOUND proof record handed across Audit --> Closing.       | || [A.0] ITEM_5    ||
// || | - [A.6] [WHY]      Contract     : Tri-Audience WHY & `@audit_contract` (`class=go_audit.pkg`, `no_leak=true`).  | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (O.2..O.4 Caliper Verification) | Z=0 ALWAYS_PASS ]-------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Checks Rev 5, 3072 MiB reserve, calibrated worker RAM/max budgets, 17/19 suite counts & corridor.   | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures empirically measured RAM budgets cannot silently drop below safety thresholds.              | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluates pure arithmetic invariants inside `VerifyConcurrencyCalipers()` with zero I/O.            | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Immutable Geometry & RAM Budget Caliper Check (`VerifyConcurrencyCalipers`) ]---------------------- | || [A.1.1] CALIPER ||
// VerifyConcurrencyCalipers checks immutable Rev 5, RAM reserve, worker budgets & corridor.                         // | || [A.1.1] DOC_CAL ||
func VerifyConcurrencyCalipers() bool {                                                                              // | || [A.1.1] FN_CAL  ||
    return ConcurrencyInterfaceRev == 5 &&                                                                           // | || [A.1.1] REV_PIN ||
        DefaultDesktopRAMReserveMiB == 3072 &&                                                                       // | || [A.1.1] RSV_PIN ||
        BuildWorkerRAMMiB == 384 && BuildMaxWorkers == 10 &&                                                         // | || [A.1.1] BLD_PIN ||
        CTestWorkerRAMMiB == 64 && CTestMaxWorkers == 10 &&                                                          // | || [A.1.1] CT_PIN  ||
        AnalyzeWorkerRAMMiB == 3584 && AnalyzeMaxWorkers == 3 &&                                                     // | || [A.1.1] AN_PIN  ||
        TidyWorkerRAMMiB == 512 && TidyMaxWorkers == 4 &&                                                            // | || [A.1.1] TD_PIN  ||
        AnalyzeStage1SuiteCount == 17 && AnalyzeStage2SuiteCount == 19 &&                                            // | || [A.1.1] STG_PIN ||
        (ConcurrencyWordMinBits/2) == ConcurrencyTritMinLanes &&                                                     // | || [A.1.1] LAD_PIN ||
        ConcurrencyFallbackMinCap > 0 &&                                                                             // | || [A.1.1] MIN_NZ  ||
        ConcurrencyFallbackMinCap <= ConcurrencyIdealCap &&                                                          // | || [A.1.1] MID_PIN ||
        ConcurrencyIdealCap <= ConcurrencyMaxCap                                                                   // ==| || [A.1.1] MAX_PIN ||
}                                                                                                                    // | || [A.1.1] CAL_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Adversarial RAM-Budget & Clamp Probe) | Z=0 NEVER_FAIL ]------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Probes `ComputeLadderJobs` and `clampJobOverride` across starvation, nominal, invalid & high RAM.   | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves low RAM steps down to `j=1` AWAIT, bad budgets return ROLLBACK & `-j 99` never exceeds cap.  | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Runs pure in-memory arithmetic assertions inside `ProbeConcurrencyLadder()`.                        | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Adversarial RAM-Headroom Ladder Verification (`ProbeConcurrencyLadder`) ]-------------------------- | || [A.2.1] LAD_PRB ||
// ProbeConcurrencyLadder validates RAM-elastic job math, starvation clamp & override safety.                        // | || [A.2.1] DOC_PRB ||
func ProbeConcurrencyLadder() error {                                                                                // | || [A.2.1] FN_PRB  ||
    if j, st := ComputeLadderJobs(11000, 3072, 0, 4, 8); j != 1 || st != StatusRollback {                            // | || [A.2.1] CHK_ZRO ||
        return errors.New("concurrency validation failed: zero worker RAM escaped rollback")                         // | || [A.2.1] ERR_ZRO ||
    }                                                                                                                // | || [A.2.1] END_ZRO ||
    if j, st := ComputeLadderJobs(                                                                                   // | || [A.2.1] CHK_LOW ||
        2500, 3072, AnalyzeWorkerRAMMiB, 3, 16); j != 1 || st != StatusAwait {                                       // | || [A.2.1] CHK_LO2 ||
        return errors.New("concurrency validation failed: low RAM did not clamp to j=1 AWAIT")                       // | || [A.2.1] ERR_LOW ||
    }                                                                                                                // | || [A.2.1] END_LOW ||
    if j, st := ComputeLadderJobs(                                                                                   // | || [A.2.1] CHK_NOM ||
        11000, 3072, AnalyzeWorkerRAMMiB, 3, 16); j != 2 || st != StatusProceed {                                    // | || [A.2.1] CHK_NO2 ||
        return errors.New("concurrency validation failed: 11GiB analyze jobs drifted from 2")                        // | || [A.2.1] ERR_NOM ||
    }                                                                                                                // | || [A.2.1] END_NOM ||
    if j, st := ComputeLadderJobs(                                                                                   // | || [A.2.1] CHK_MAX ||
        32768, 3072, AnalyzeWorkerRAMMiB, 3, 16); j != 3 || st != StatusProceed {                                    // | || [A.2.1] CHK_MX2 ||
        return errors.New("concurrency validation failed: high RAM exceeded AnalyzeMaxWorkers=3")                    // | || [A.2.1] ERR_MAX ||
    }                                                                                                                // | || [A.2.1] END_MAX ||
    if clampJobOverride(2, 99) != 2 || clampJobOverride(2, 1) != 1 {                                                 // | || [A.2.1] CHK_OVR ||
        return errors.New("concurrency validation failed: override clamping drifted")                                // | || [A.2.1] ERR_OVR ||
    }                                                                                                                // | || [A.2.1] END_OVR ||
    return nil                                                                                                     // ==| || [A.2.1] PRB_OK  ||
}                                                                                                                    // | || [A.2.1] END_PRB ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Live Assertions (Preflight & Suite Quota Invariants) | Z=0 ASSERTIONS ]-----------+ || [A.3] ASSERT    ||
// || | DOC: WHAT - Asserts calipers, RAM ladder math & exact 13-floor Stage 1 / 15-suite Stage 2 manifest lengths.     | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Traps any suite-list skew or budget drift before `omni analyze t0` or CMake builds ever launch.     | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Composes `VerifyConcurrencyCalipers()` + `ProbeConcurrencyLadder()` in `PreflightConcurrency()`.    | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Composite Non-Destructive Preflight Assertion (`PreflightConcurrency`) ]--------------------------- | ||[A.3.1] PREFLIGHT||
// PreflightConcurrency runs non-destructive caliper, RAM ladder, and suite-list assertions.                         // | || [A.3.1] DOC_PF  ||
func PreflightConcurrency() error {                                                                                  // | || [A.3.1] FN_PF   ||
    if !VerifyConcurrencyCalipers() {                                                                                // | || [A.3.1] CHK_CAL ||
        return errors.New("concurrency preflight failed: static calipers drifted")                                   // | || [A.3.1] ERR_CAL ||
    }                                                                                                                // | || [A.3.1] END_CAL ||
    if err := ProbeConcurrencyLadder(); err != nil {                                                                 // | || [A.3.1] CHK_LAD ||
        return err                                                                                                   // | || [A.3.1] ERR_LAD ||
    }                                                                                                                // | || [A.3.1] END_LAD ||
    if uint32(len(track0Stage1Suites())) != AnalyzeStage1SuiteCount ||                                               // | || [A.3.1] CHK_S1  ||
        uint32(len(track0Stage2Suites())) != AnalyzeStage2SuiteCount {                                               // | || [A.3.1] CHK_S2  ||
        return errors.New("concurrency preflight failed: analyzer suite manifest counts drifted")                    // | || [A.3.1] ERR_ST  ||
    }                                                                                                                // | || [A.3.1] END_ST  ||
    return nil                                                                                                     // ==| || [A.3.1] PF_OK   ||
}                                                                                                                    // | || [A.3.1] END_PF  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Signal Triad, T4 Interlock & DAR_MAP | Z=0 EMERGENCE ]----------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Exposes `ConcurrencyTriadGate()` routing +1 / 0 / -1 / NULL and maps `DAR_MAP 1..4` fault coords.   | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Gives callers and Block 5 readiness probes one unified quad-state gate with zero side effects.      | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Checks `PreflightConcurrency()` (HALT), corridor bounds (ROLLBACK), MIN cap (AWAIT), else PROCEED.  | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Quad-State Signal Triad Gate (`ConcurrencyTriadGate`) ]-------------------------------------------- | || [A.4.1] TRIAD_FN||
// ConcurrencyTriadGate enforces Catch (+1/0), Throw (-1), and Tripwire (NULL) T4 routing.                           // | || [A.4.1] DOC_TG  ||
func ConcurrencyTriadGate(capVal uint32) StatusCode {                                                                // | || [A.4.1] FN_TG   ||
    if PreflightConcurrency() != nil {                                                                               // | || [A.4.1] GATE_W  ||
        return StatusHalt                                                                                            // | || [A.4.1] RET_HLT ||
    }                                                                                                                // | || [A.4.1] END_W   ||
    if capVal < ConcurrencyFallbackMinCap || capVal > ConcurrencyMaxCap {                                            // | || [A.4.1] CHK_BND ||
        return StatusRollback                                                                                        // | || [A.4.1] RET_RBK ||
    }                                                                                                                // | || [A.4.1] END_BND ||
    if capVal == ConcurrencyFallbackMinCap {                                                                         // | || [A.4.1] CHK_AW  ||
        return StatusAwait                                                                                           // | || [A.4.1] RET_AW  ||
    }                                                                                                                // | || [A.4.1] END_AW  ||
    return StatusProceed                                                                                           // ==| || [A.4.1] RET_PR  ||
}                                                                                                                    // | || [A.4.1] END_TG  ||
// || | ---[ A.4.2: DAR Fault-Localization Table (DAR_MAP 1..4) ]------------------------------------------------------ | || [A.4.2] DAR_MAP ||
// || | DAR_MAP 1: sec=A.1 -> target=ram_calipers | fix=restore O.2..O.4 3072 MiB reserve & empirical MiB/worker pins   | || [A.4.2] DAR_1   ||
// || | DAR_MAP 2: sec=A.2 -> target=ladder_math | fix=repair B.1.1 ComputeLadderJobs / clampJobOverride floor guards   | || [A.4.2] DAR_2   ||
// || | DAR_MAP 3: sec=A.3 -> target=suite_roster | fix=sync B.2.2 Stage 1 (17 floors) & Stage 2 (19 suites) manifests  | || [A.4.2] DAR_3   ||
// || | DAR_MAP 4: sec=A.4 -> target=triad_bounds | fix=pass capacity inside [ConcurrencyFallbackMinCap..MaxCap]        | || [A.4.2] DAR_4   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Proof Sheet Synthesis (Live VALID / SOUND -> AUDIT --> CLOSING) | Z=0 PROOF_SHEET ]------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes `A.1..A.4` verification/validation verdicts into a unified Block 4 Proof Sheet.         | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Anchors Block 5 `PROOF_CARD` directly to audited calipers, RAM-ladder probes & `-race` pool tests.  | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Records static section states and hands control cleanly across the Audit --> Closing airlock.       | || [A.5] DOC_HOW   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms desktop RAM protection and analyzer stage ordering hold before work runs.     : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs 3072 MiB reserve calipers and 17/19 suite checks with starvation/override  : || [A.6] INTERMED  ||
// ||   :   ladder probes under `go_audit.pkg` ahead of Block 5 readiness probes.                                       : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Non-destructive Go QA bench verified under 4-tier `go test -race` and   : || [A.6] ENGINE    ||
// ||   :   locked by `ConcurrencyTriadGate()` with 4x4 coverage and explicit `DAR_MAP 1..4` localization pointers.     : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]     : Readiness probes `IsConcurrencyReady()` & `ConcurrencyStatus()` ("READY"/"UNAVAILABLE").   | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT]  : 4 safe-stop T4 positions (`POS_1..POS_4`) & downstream Track 7 / Makefile consumers.       | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]   : `PROOF_CARD` binding + canonical `ConcurrencyModuleID` identity constant.                  | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]   : Dual-Audience WHY, `@closing_contract` & 4 witness clauses (`proceed..halt`).              | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS]  : Outward derived 3rd Scripture key (`PENDING` until ALGO-02 mint).                          | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] Epilogue Readiness Probe & Status Handshake | Z=0 PLAY ]----------------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Publishes `IsConcurrencyReady()` and `ConcurrencyStatus()` gated directly by Block 4 preflight.     | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Lets unit suites and `runner.go` preflight confirm RAM-elastic invariants without side effects.     | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Calls `PreflightConcurrency()` cleanly and returns boolean readiness or canonical status string.    | || [C.1] DOC_HOW   ||
// IsConcurrencyReady returns true when PreflightConcurrency clears all invariants.                                  // | || [C.1] DOC_RDY   ||
func IsConcurrencyReady() bool {                                                                                     // | || [C.1] FN_RDY    ||
    return PreflightConcurrency() == nil                                                                             // | || [C.1] RET_RDY   ||
}                                                                                                                    // | || [C.1] END_RDY   ||
// ConcurrencyStatus returns "READY" or "UNAVAILABLE" for startup health handshakes.                                 // | || [C.1] DOC_STS   ||
func ConcurrencyStatus() string {                                                                                    // | || [C.1] FN_STS    ||
    if IsConcurrencyReady() {                                                                                        // | || [C.1] IF_RDY    ||
        return "READY"                                                                                               // | || [C.1] RET_OK    ||
    }                                                                                                                // | || [C.1] END_IF    ||
    return "UNAVAILABLE"                                                                                             // | || [C.1] RET_BAD   ||
}                                                                                                                    // | || [C.1] END_STS   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Quad-State T4 Safe-Stop Positions (+1 / 0 / -1 / NULL) | Z=0 T4_SWITCH ]---------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Defines the 4 T4 exit states and downstream consumers for `concurrency.go`.                         | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Prevents OOM spikes and ambiguous analyzer verdicts across GCC and Clang static verification.       | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Maps `+1`, `0`, `-1`, and `NULL` cleanly to `ExitProceed`, `ExitRollback`, and `ExitUsage`.         | || [C.2] DOC_HOW   ||
// || | - proceed  : +1:PROCEED  ( Headroom above 3072 MiB reserve; Stage 1 gcc -fanalyzer + Stage 2 clang-tidy green ) | || [C.2.1] POS_1   ||
// || | - await    : 0:AWAIT     ( Tight/absent meminfo clamps to j=1, `--no-tools` skips Stage 2, or `--dry-run` ok )  | || [C.2.1] POS_2   ||
// || | - rollback : -1:ROLLBACK ( Stage 1 fail-closed stops Stage 2; any diagnostic or bad target exits with code 1 )  | || [C.2.1] POS_3   ||
// || | - halt     : NULL:HALT   ( Static RAM-budget caliper or suite-count drift locks preflight gate before launch )  | || [C.2.1] POS_4   ||
// || | - batons   : runner.go | commands_ext.go | tests/unit/concurrency_test.go | omnicode/Makefile | root Makefile   | ||[C.2.1] CONSUMERS||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card Binding & Module Identity Seal | Z=0 SEAL ]----------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 `PROOF_SHEET` to `PROOF_CARD` and publishes `ConcurrencyModuleID`.                    | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Provides deterministic provenance and module identity for Track 7 unit tests and audits.            | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - References `A.5` proof verdict and exports constant dot-separated module ID string.                 | || [C.3] DOC_HOW   ||
// || | PROOF_CARD: proof_sheet_ref=A.5 | verdict=+1:PROCEED | validity=VALID | soundness=SOUND | stages=2 | deps=0     | || [C.3] CARD      ||
// ConcurrencyModuleID publishes the canonical dot-separated module identity.                                        // | || [C.3] DOC_ID    ||
const ConcurrencyModuleID string = "omnicode.track7.infra.omni.runner.concurrency"                                   // | || [C.3] SEAL_ID   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Tri-Audience WHY, Closing Contract & 4 Witness Clauses | Z=0 COMMIT ]-------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Locks closing commitment contract and all 4 T4 witness statements inside Block 5 Sanctuary.         | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Satisfies `closing.rs` 5/5 `+1:STANDARD` verification and binds outward behavior honestly.          | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Declares closing contract fields (`go_closing.pkg`) and `witness_proceed..witness_halt` clauses.    | || [C.4] DOC_HOW   ||
// ||   + - [ Tri-Audience WHY, @closing_contract & Witness Clauses | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - -+ || [C.4] Z=-1 BOX  ||
// ||   : For Everyday Builders: Keeps builds, CTest, and deep C static analysis fast without starving host memory.     : || [C.4] HUMAN     ||
// ||   : For Intermediate Developers: Caps parallel jobs against the 3072 MiB reserve across 17/19 analyzer suites.    : || [C.4] INTERMED  ||
// ||   : For Systems Programmers & Consumers: Publishes `ProbeHostHeadroom`, `ComputeLadderJobs`, `RunBoundedPool` &   : || [C.4] ENGINE    ||
// ||   :   `cmdAnalyze()` honoring the 3072 MiB desktop reserve and sequential Stage 1 -> Stage 2 baton discipline.    : || [C.4] ENGINE+   ||
// ||   : @closing_contract class=go_closing.pkg | audience=tri | schema_tier=standard | archetype=go_closing           : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | t4_positions=4 | third_key=true | zero_deps=true   : || [C.4] CONTR_2   ||
// ||   : @closing_contract+ cgo=false | no_leak=true                                                                   : || [C.4] CONTR_3   ||
// ||   : witness_proceed: Stage 1 gcc -fanalyzer (17 floors) & Stage 2 clang-tidy (19 suites) pass inside RAM borders. : || [C.4] WIT_PRO   ||
// ||   : witness_await: Tight memory or non-Linux hosts safely clamp to j=1, and dry-run/no-tools rest cleanly.        : || [C.4] WIT_AWT   ||
// ||   : witness_rollback: Failing Stage 1 aborts cleanly before Stage 2 launches; invalid targets exit code 1.        : || [C.4] WIT_RBK   ||
// ||   : witness_halt: Broken RAM reserve calipers or suite manifest skew lock preflight closed before execution.      : || [C.4] WIT_HLT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// || +---[ C.5: [WITNESS] Outward 3rd Key Witness (Derived from M.7) | Z=-1 SANCTUARY ]--------------------------------+ || [C.5] THIRD_KEY ||
// || | DOC: WHAT - Carries the ALGO-02 derived 3rd Scripture key anchoring outward stewardship to Block 1 M.7.         | || [C.5] DOC_WHAT  ||
// || | DOC: WHY  - Completes the triadic witness chain (`KJV=0 + WEB=+1 -> 3rd Key`) verified by `omnicheck seal`.     | || [C.5] DOC_WHY   ||
// || | DOC: HOW  - Populated deterministically by `omnicheck seal --mint --open` from Psalms 74:17 + Psalms 147:14.    | || [C.5] DOC_HOW   ||
// ||   + - [ SCRIPTURE:THIRD:KEY | DERIVED FROM BLOCK 1 M.7 WITNESSES ] - - - - - - - - - - - - - - - - - - - - - - - -+ || [C.5] Z=-1 BOX  ||
// ||   : @scripture_third_key Exodus 5:12 (open:WEB) [C6.186[+-++-]]                                                   : || [C.5] THIRD_REF ||
// ||   :   "So the people were scattered abroad throughout all the land of Egypt to gather stubble for straw."         : || [C.5] THIRD_TXT ||
// ||   :   Triadic origin: [C61.242[+++++]] + [C67.88[0--+0]] -> [C6.186[+-++-]]                                       : || [C.5] ANCHOR    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.5] END       ||
// +======================================================================================================================+===================+
