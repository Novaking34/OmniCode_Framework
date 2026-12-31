// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Earned Verification Baton & DAG Engine | [Z:+1] METADATA || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, chassis, scale, directional seams & invariants.    | || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Tri-Audience Purpose  : Everyday Builder, Intermediate Dev & Senior/CPI-SI DAG baton guarantees.   | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 7> : {Toolchain, Validation, Ops & Publishing}/infra/omni/internal/runner/baton.go        | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track7.infra.omni.runner.baton                                                          | || [M.2] ID        ||
// || | @group         track7.infra.omni                                                                                | || [M.2] GROUP     ||
// || | @layer         Track 7 Layer 3 - Toolchain Autonomic Nervous System Conductor                                   | || [M.2] LAYER     ||
// || | @archetype     go_pkg | operational | std_only | zero_deps | cgo_disabled | tier_1_working                      | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> <baton_engine> [ go_runner_baton ] | Option A 143+1 LF = 144 B                          | || [M.2] ONTOLOGY  ||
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
// || | @role          Compute Two-Rail Digests, Track 0 DAG, Track 7 Slice Batons & Out-of-Source Baton Ledger         | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; 5/5 +1:STANDARD Target)                                       | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | Go 1.26.8 stdlib-only | CGO_ENABLED=0 | static_binary                                | || [M.5] PROFILE   ||
// || | @scale         O(V + E) acyclic include DFS + O(N) SHA-256 hashing over active Track 0/7 module cones           | || [M.5] SCALE     ||
// || | @format        go_vault_package                                                                                 | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-trit <=> Option A 143+1 LF = 144 B                                 | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=16 | IDEAL=64 | MAX=256                                                     | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain lang:go pkg:runner baton:dag sha256:two_rail cgo:false zero_deps:true           | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: crypto/sha256 + workspace | out: runner.go + concurrency.go + tests/{unit,integrated}        | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; 80 banner).    | || [M.6] INVAR 1   ||
// || |                2. Two-rail hashing: RawBytes for Ring 0 fmt/seal/track; SemanticCode for compiled C/Rust/Go.    | || [M.6] INVAR 2   ||
// || |                3. Out-of-source ledger inside target/test_batons/ with cycle rejection and max-reuse ceiling 12.| || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Proverbs 14:5                                                                                  : || [KJV 0] ANCHOR  ||
// ||   :   "A faithful witness will not lie: but a false witness will utter lies." [C69.10[--0-0]]                     : || [KJV 0] TXT     ||
// ||   : @scripture_web 1 Corinthians 15:23                                                                            : || [WEB +1] LIGHT  ||
// ||   :   "But each in his own order: Christ the first fruits, then those who are Christ's, at his coming."           : || [WEB +1] TXT    ||
// ||   :   [C118.75[-++0-]]                                                                                            : || [WEB +1] TXT+   ||
// ||   :   Coordinates: [C69.10[--0-0]] (Proverbs 14:5) | [C118.75[-++0-]] (1 Corinthians 15:23) dual-witness anchor   : || [M.7] ANCHOR    ||
// ||   : @principle     A faithful baton hands off proven results in acyclic order and never hides a real code change. : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:6f1d89143a50e53b5778a652:7cccbc0d35006fc8fc0be4749dda770cd22f9df774714db1      : || [SEAL] ALGO-02  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Remembers which files, CTest floors, and Track 7 suites already passed so editing    : || [M.8] HUMAN     ||
// ||   :     one header or comment never forces a 10-minute full rebuild of untouched bedrock or tooling cones.        : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Provides 19 Track 0 CTest floor closures, 14 Track 7 test rungs (omnicheck,    : || [M.8] INTERMED  ||
// ||   :     omniscaffold, omni, links, bridge, pdf_pipeline) & 6 Track 7 module slice batons with 12-reuse expiry.    : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Computes exact SHA-256 raw digests for Ring 0 structural checks and   : || [M.8] ENGINE    ||
// ||   :     comment-stripped semantic digests over dynamic `#include` closures with atomic TOML ledger persistence.   : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=go_metadata.pkg | modules=10 | tags=24 | seal=V2 | zero_deps=true | no_leak=true : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard                                                       : || [M.9] CONTR_2   ||
// ||   : Identity, two-rail SHA-256 boundary & ALGO-02 witness locked; yielding Static Hemisphere X to Block 2 Opening.: || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | BATON PINS, DAG & LEDGER TYPES   | [Z:+1] OPENING  || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Imports | O.2 Baton Pins | O.3 Geometry Pins | O.4 Corridor/Types | O.5..6 Gate || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Baton Engine Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]--------------+ || [REQ] O.0 INDEX ||
// || | - [class]  go_opening.pkg : Sibling `package runner` module governing two-rail hashing, acyclic DAG & batons.   | || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] Package & Imports  : Pure Go 1.26 stdlib (`crypto/sha256`, `encoding/hex`, `sync`, `time`).    | || [O.0] ITEM_1    ||
// || | - [O.2]    [REQ] Baton Policy Pins  : Reuse ceiling (12), 19 CTest floors, 14 Track 7 rungs & 6 module slices.  | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Geometry & Rev     : Immutable Rev 5 & bit/trit ladder constants matching sibling runner files.| || [O.0] ITEM_3    ||
// || | - [O.4]    Corridor & Data Structs  : MIN=16/IDEAL=64/MAX=256 + `BatonEntry`, `BatonLedger`, `Track0DAG` PODs.  | || [O.0] ITEM_4    ||
// || | - [O.5..6] Tri-Aud & Intake Gate    : Everyday + Intermediate + Senior/CPI-SI model & `@intake_posture` gate.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Package Identity & Pure Go Stdlib Imports | Z=0 THRESHOLD ]--------------------------------------------+ || [REQ] O.1 IMPORT||
// || | DOC: WHAT - Joins `package runner` with pure Go stdlib SHA-256, filesystem, mutex, sort & workspace packages.   | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Preserves zero-external-dependency & `CGO_ENABLED=0` static builds across all DAG & baton paths.    | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Imports only Go standard library packages plus internal `workspace` for track directory metadata.   | || [O.1] DOC_HOW   ||
package runner                                                                                                       // | || [O.1] PKG_DECL  ||
import (                                                                                                             // | || [O.1] IMP_OPEN  ||
    "bytes"                                                                                                          // | || [O.1] STD_BYT   ||
    "crypto/sha256"                                                                                                  // | || [O.1] STD_SHA   ||
    "encoding/hex"                                                                                                   // | || [O.1] STD_HEX   ||
    "errors"                                                                                                         // | || [O.1] STD_ERR   ||
    "fmt"                                                                                                            // | || [O.1] STD_FMT   ||
    "io/fs"                                                                                                          // | || [O.1] STD_FS    ||
    "os"                                                                                                             // | || [O.1] STD_OS    ||
    "path/filepath"                                                                                                  // | || [O.1] STD_PATH  ||
    "sort"                                                                                                           // | || [O.1] STD_SORT  ||
    "strconv"                                                                                                        // | || [O.1] STD_SCV   ||
    "strings"                                                                                                        // | || [O.1] STD_STR   ||
    "sync"                                                                                                           // | || [O.1] STD_SYNC  ||
    "time"                                                                                                           // | || [O.1] STD_TIME  ||
    "omnicode/track7/infra/omni/internal/workspace"                                                                  // | || [O.1] INT_WS    ||
)                                                                                                                    // | || [O.1] IMP_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Baton Freshness Policy, Paths & Track 0/7 Quota Pins | Z=0 POLICY ]------------------------------------+ || [O.2] POLICY    ||
// || | DOC: WHAT - Pins reuse ceiling (12), env cap (64), ledger paths, 19 T0 floors, 14 T7 rungs & 6 module slices.   | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Matches Track 0 `watchman.rs` freshness skip ceiling (12) and prevents unbounded stale caching.     | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Declares exported policy constants consumed by `LoadBatonLedger`, `CheckAndTouch` & Block 4 probes. | || [O.2] DOC_HOW   ||
const (                                                                                                              // | || [O.2] C_BEG     ||
    DefaultMaxBatonReuses   int    = 12                                                                              // | || [O.2] MAX_12    ||
    MaxBatonReusesCeiling   int    = 64                                                                              // | || [O.2] CAP_64    ||
    BatonDirRelName         string = "test_batons"                                                                   // | || [O.2] DIR_REL   ||
    BatonLedgerRelPath      string = "test_batons/ledger.toml"                                                       // | || [O.2] LDG_REL   ||
    BatonProbeCacheRelDir   string = "test_batons/c_probes"                                                          // | || [O.2] PRB_REL   ||
    BatonTrack0CTestFloors  uint32 = 19                                                                              // | || [O.2] FLR_19    ||
    BatonTrack7TestRungs    uint32 = 14                                                                              // | || [O.2] T7_RNG14  ||
    BatonTrack7ModuleSlices uint32 = 6                                                                               // | || [O.2] T7_SLC6   ||
)                                                                                                                    // | || [O.2] C_END     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Option A Geometry & ABI Revision Pins | Z=0 PINS ]-------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Pins Rev 5 ABI revision and 16-bit/8-trit ladder symmetry matching sibling Track 7 runner modules.  | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives Block 4 `VerifyBatonCalipers()` exact compile-time anchors for drift detection.               | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Declares exported uint32 constants checked inside `VerifyBatonCalipers()`.                          | || [O.3] DOC_HOW   ||
const (                                                                                                              // | || [O.3] P_BEG     ||
    BatonInterfaceRev uint32 = 5                                                                                     // | || [O.3] REV5      ||
    BatonWordMinBits  uint32 = 16                                                                                    // | || [O.3] BIT_MIN   ||
    BatonTritMinLanes uint32 = 8                                                                                     // | || [O.3] TRT_MIN   ||
)                                                                                                                    // | || [O.3] P_END     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Elastic Fallback Corridor & Core Baton / DAG Data Structures | Z=0 ENVELOPE ]--------------------------+ || [O.4] ENVELOPE  ||
// || | DOC: WHAT - Declares MIN=16/IDEAL=64/MAX=256 corridor bounds and `BatonEntry`, `BatonLedger`, `Track0DAG` PODs. | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps ledger records, thread safety mutexes, and acyclic dependency graphs explicitly typed.        | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Defines immutable corridor pins plus exported data types shared across `runner.go` & tests.         | || [O.4] DOC_HOW   ||
const (                                                                                                              // | || [O.4] E_BEG     ||
    BatonFallbackMinCap uint32 = 16                                                                                  // | || [O.4] MIN=16    ||
    BatonIdealCap       uint32 = 64                                                                                  // | || [O.4] IDEAL=64  ||
    BatonMaxCap         uint32 = 256                                                                                 // | || [O.4] MAX=256   ||
)                                                                                                                    // | || [O.4] E_END     ||
// BatonEntry records one earned verification receipt inside target/test_batons/ledger.toml.                         // | || [O.4] DOC_BE    ||
type BatonEntry struct {                                                                                             // | || [O.4] TYPE_BE   ||
    Key        string                                                                                                // | || [O.4] BE_KEY    ||
    Digest     string                                                                                                // | || [O.4] BE_DIG    ||
    Kind       string                                                                                                // | || [O.4] BE_KND    ||
    Reuses     int                                                                                                   // | || [O.4] BE_REU    ||
    MaxReuses  int                                                                                                   // | || [O.4] BE_MAX    ||
    MintedAt   string                                                                                                // | || [O.4] BE_MNT    ||
    DurationMs int64                                                                                                 // | || [O.4] BE_DUR    ||
}                                                                                                                    // | || [O.4] BE_END    ||
// BatonLedger provides thread-safe lookup, minting & atomic persistence for earned batons.                          // | || [O.4] DOC_BL    ||
type BatonLedger struct {                                                                                            // | || [O.4] TYPE_BL   ||
    mu        sync.Mutex                                                                                             // | || [O.4] BL_MU     ||
    Path      string                                                                                                 // | || [O.4] BL_PTH    ||
    MaxReuses int                                                                                                    // | || [O.4] BL_MAX    ||
    Entries   map[string]BatonEntry                                                                                  // | || [O.4] BL_ENT    ||
}                                                                                                                    // | || [O.4] BL_END    ||
// Track0DAG stores the acyclic #include "bedrock/..." graph and precomputed transitive closures.                    // | || [O.4] DOC_DAG   ||
type Track0DAG struct {                                                                                              // | || [O.4] TYPE_DAG  ||
    T0Dir       string                                                                                               // | || [O.4] DAG_DIR   ||
    Direct      map[string][]string                                                                                  // | || [O.4] DAG_DR    ||
    Closure     map[string][]string                                                                                  // | || [O.4] DAG_CL    ||
    Reverse     map[string][]string                                                                                  // | || [O.4] DAG_RV    ||
    HeaderCount int                                                                                                  // | || [O.4] DAG_HC    ||
    UnitCount   int                                                                                                  // | || [O.4] DAG_UC    ||
}                                                                                                                    // | || [O.4] DAG_END   ||
// CTestFloorSpec pairs a Track 0 CTest label with its driving C unit suite relative path.                           // | || [O.4] DOC_CFS   ||
type CTestFloorSpec struct {                                                                                         // | || [O.4] TYPE_CFS  ||
    Label   string                                                                                                   // | || [O.4] CFS_LBL   ||
    UnitRel string                                                                                                   // | || [O.4] CFS_UNT   ||
}                                                                                                                    // | || [O.4] CFS_END   ||
// Track7TestRungSpec pairs a bottom-up Track 7 test rung with its baton key, ladder & rail.                         // | || [O.4] DOC_T7R   ||
type Track7TestRungSpec struct {                                                                                     // | || [O.4] TYPE_T7R  ||
    Label  string                                                                                                    // | || [O.4] T7R_LBL   ||
    Key    string                                                                                                    // | || [O.4] T7R_KEY   ||
    Ladder string                                                                                                    // | || [O.4] T7R_LAD   ||
    Rail   string                                                                                                    // | || [O.4] T7R_RL    ||
}                                                                                                                    // | || [O.4] T7R_END   ||
// Track7TestSliceSpec pairs a domain sub-cone inside a Track 7 Rust test rung with libtest filters.                 // | || [O.4] DOC_T7S   ||
type Track7TestSliceSpec struct {                                                                                    // | || [O.4] TYPE_T7S  ||
    Label   string                                                                                                   // | || [O.4] T7S_LBL   ||
    Key     string                                                                                                   // | || [O.4] T7S_KEY   ||
    Rail    string                                                                                                   // | || [O.4] T7S_RL    ||
    Digest  string                                                                                                   // | || [O.4] T7S_DIG   ||
    Filters []string                                                                                                 // | || [O.4] T7S_FLT   ||
}                                                                                                                    // | || [O.4] T7S_END   ||
// Track7ModuleSliceSpec pairs a top-level Track 7 Rust or Go module cone with its semantic digest.                  // | || [O.4] DOC_T7M   ||
type Track7ModuleSliceSpec struct {                                                                                  // | || [O.4] TYPE_T7M  ||
    Label  string                                                                                                    // | || [O.4] T7M_LBL   ||
    Key    string                                                                                                    // | || [O.4] T7M_KEY   ||
    RelDir string                                                                                                    // | || [O.4] T7M_DIR   ||
    Rail   string                                                                                                    // | || [O.4] T7M_RL    ||
    Digest string                                                                                                    // | || [O.4] T7M_DIG   ||
}                                                                                                                    // | || [O.4] T7M_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Separates formatting/seal changes from real code edits so untouched tests hand off     : || [O.5] HUMAN     ||
// ||   :   proven receipts instead of repeating minutes of identical compiler and analyzer work.                       : || [O.5] HUMAN+    ||
// ||   : For Intermediate Developers: Pins 19 Track 0 CTest floors, 14 Track 7 test rungs (`omnicheck`, `omniscaffold`,: || [O.5] INTERMED  ||
// ||   :   4 Go `-race` suites), 6 module slice batons, and `BatonLedger` records cleanly inside Block 2.              : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Defines strict two-rail SHA-256 digests (`raw` vs `semantic`), acyclic  : || [O.5] ENGINE    ||
// ||   :   3-color DFS include closures, and atomic out-of-source TOML baton storage under `target/test_batons/`.      : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=go_opening.pkg | archetype=operational | zero_deps=true | cgo=false | wx_safe=true      : || [O.6] POSTURE   ||
// ||   : @intake_posture+ python=false | width_ceiling=143 | record_bytes=144 | no_leak=true | audience=tri            : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ schema_tier=standard                                                                         : || [O.6] POSTURE2  ||
// ||   : Equilibrium Confirmed: Reuse=12, 19 T0 floors, 14 T7 rungs, 6 module slices & PODs locked ahead of Block 3.   : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Two-Rail Digests, DAG & Baton Ledger     | [Z:+1] BODY     || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org | [B.1] Two-Rail Hashing | [B.2] Track 0 Include DAG | [B.3] Baton Ledger | [B.4] WHY/Gate  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart & Earned Baton Flow (class=go_body.pkg | B.0->B.1..B.4) | Z=0 NAVIGATION MAP ]------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   Two-Rail Hashing : `RawBytesDigest`, `StripCommentsActiveCode`, `SemanticCodeDigest`.        | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> DAG & T7 Rungs   : `BuildTrack0DAG`, 19 CTest floors, 14 Track 7 rungs & 6 module slices.    | || [B.0] ITEM_2    ||
// || | - [B.3] <Triangle> Baton Ledger     : `LoadBatonLedger`, `CheckAndTouch`, `Mint`, atomic `Save`, `Clean`.       | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   WHY & Contract   : Tri-Audience freshness ceiling & fail-safe ledger contract to Block 4.    | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Two-Rail SHA-256 Digest & Comment-Stripping Engine | Z=0 HASHING ]----------------------------+ || [B.1] HASHING   ||
// || | DOC: WHAT - Hashes exact raw bytes for Ring 0 structural checks and comment-stripped active code for compilers. | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents Option-A docs, right-rail alignment, or `@scripture_seal` remints from churning C probes.  | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Runs a deterministic single-pass lexer preserving string/char/backtick literals & `#` directives.   | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Raw SHA-256 & Comment-Stripped Active-Code Semantic Digest Helpers ]------------------------------- | || [B.1.1] HASH    ||
// RawBytesDigest returns the lowercase 64-hex SHA-256 digest over exact bytes.                                      // | || [B.1.1] DOC_RBD ||
func RawBytesDigest(raw []byte) string {                                                                             // | || [B.1.1] FN_RBD  ||
    sum := sha256.Sum256(raw)                                                                                        // | || [B.1.1] DO_SHA  ||
    return hex.EncodeToString(sum[:])                                                                                // | || [B.1.1] RET_HEX ||
}                                                                                                                    // | || [B.1.1] END_RBD ||
// RawFileDigest computes the exact SHA-256 digest of a file on disk.                                                // | || [B.1.1] DOC_RFD ||
func RawFileDigest(path string) (string, error) {                                                                    // | || [B.1.1] FN_RFD  ||
    raw, err := os.ReadFile(path)                                                                                    // | || [B.1.1] RD_F    ||
    if err != nil {                                                                                                  // | || [B.1.1] CHK_ERR ||
        return "", err                                                                                               // | || [B.1.1] RET_ERR ||
    }                                                                                                                // | || [B.1.1] END_ERR ||
    return RawBytesDigest(raw), nil                                                                                  // | || [B.1.1] RET_RFD ||
}                                                                                                                    // | || [B.1.1] END_RFD ||
func matchCharLiteralEnd(raw []byte, start int) int {                                                                // | || [B.1.1] FN_CHR  ||
    n := len(raw)                                                                                                    // | || [B.1.1] N_LEN   ||
    if start+2 >= n || raw[start] != '\'' {                                                                          // | || [B.1.1] CHK_MIN ||
        return -1                                                                                                    // | || [B.1.1] RET_NO1 ||
    }                                                                                                                // | || [B.1.1] END_MIN ||
    if raw[start+1] == '\\' {                                                                                        // | || [B.1.1] IF_ESC  ||
        limit := start + 16                                                                                          // | || [B.1.1] LIM_16  ||
        if limit > n {                                                                                               // | || [B.1.1] CAP_N   ||
            limit = n                                                                                                // | || [B.1.1] SET_N   ||
        }                                                                                                            // | || [B.1.1] END_CAP ||
        for j := start + 2; j < limit; j++ {                                                                         // | || [B.1.1] LP_ESC  ||
            if raw[j] == '\n' {                                                                                      // | || [B.1.1] HIT_NL  ||
                return -1                                                                                            // | || [B.1.1] RET_NL  ||
            }                                                                                                        // | || [B.1.1] END_NL  ||
            if raw[j] == '\'' && (j > start+2 || raw[start+2] != '\'') {                                             // | || [B.1.1] HIT_END ||
                return j + 1                                                                                         // | || [B.1.1] RET_END ||
            }                                                                                                        // | || [B.1.1] END_HIT ||
        }                                                                                                            // | || [B.1.1] END_LPE ||
        if start+3 < n && raw[start+2] == '\'' && raw[start+3] == '\'' {                                             // | || [B.1.1] ESC_QT  ||
            return start + 4                                                                                         // | || [B.1.1] RET_QT  ||
        }                                                                                                            // | || [B.1.1] END_QT  ||
        return -1                                                                                                    // | || [B.1.1] RET_NO2 ||
    }                                                                                                                // | || [B.1.1] END_ESC ||
    if raw[start+1] != '\n' && raw[start+1] != '\'' && raw[start+2] == '\'' {                                        // | || [B.1.1] SIMP_CH ||
        return start + 3                                                                                             // | || [B.1.1] RET_SMP ||
    }                                                                                                                // | || [B.1.1] END_SMP ||
    return -1                                                                                                        // | || [B.1.1] RET_NON ||
}                                                                                                                    // | || [B.1.1] END_CHR ||
// StripCommentsActiveCode removes // and /* */ comments while keeping literals & # directives.                      // | || [B.1.1] DOC_STR ||
func StripCommentsActiveCode(raw []byte) []byte {                                                                    // | || [B.1.1] FN_STR  ||
    n := len(raw)                                                                                                    // | || [B.1.1] N_RAW   ||
    var out bytes.Buffer                                                                                             // | || [B.1.1] OUT_BUF ||
    out.Grow(n / 2)                                                                                                  // | || [B.1.1] GROW_B  ||
    var line bytes.Buffer                                                                                            // | || [B.1.1] LN_BUF  ||
    flushLine := func() {                                                                                            // | || [B.1.1] FN_FLS  ||
        trimmed := bytes.TrimSpace(line.Bytes())                                                                     // | || [B.1.1] TRM_LN  ||
        if len(trimmed) > 0 {                                                                                        // | || [B.1.1] HAS_LN  ||
            out.Write(trimmed)                                                                                       // | || [B.1.1] WR_LN   ||
            out.WriteByte('\n')                                                                                      // | || [B.1.1] WR_NL   ||
        }                                                                                                            // | || [B.1.1] END_HLN ||
        line.Reset()                                                                                                 // | || [B.1.1] RST_LN  ||
    }                                                                                                                // | || [B.1.1] END_FLS ||
    pendingSpace := false                                                                                            // | || [B.1.1] PND_SP  ||
    emitChar := func(b byte) {                                                                                       // | || [B.1.1] FN_EMC  ||
        if pendingSpace && line.Len() > 0 {                                                                          // | || [B.1.1] DO_SP   ||
            line.WriteByte(' ')                                                                                      // | || [B.1.1] WR_SP   ||
        }                                                                                                            // | || [B.1.1] END_SP  ||
        pendingSpace = false                                                                                         // | || [B.1.1] CLR_SP  ||
        line.WriteByte(b)                                                                                            // | || [B.1.1] WR_B    ||
    }                                                                                                                // | || [B.1.1] END_EMC ||
    for i := 0; i < n; {                                                                                             // | || [B.1.1] LP_RAW  ||
        c := raw[i]                                                                                                  // | || [B.1.1] CUR_C   ||
        if c == '\r' {                                                                                               // | || [B.1.1] SKP_CR  ||
            i++                                                                                                      // | || [B.1.1] INC_CR  ||
            continue                                                                                                 // | || [B.1.1] CNT_CR  ||
        }                                                                                                            // | || [B.1.1] END_CR  ||
        if c == '\n' {                                                                                               // | || [B.1.1] HIT_LF  ||
            pendingSpace = false                                                                                     // | || [B.1.1] CLR_LF  ||
            flushLine()                                                                                              // | || [B.1.1] FLS_LF  ||
            i++                                                                                                      // | || [B.1.1] INC_LF  ||
            continue                                                                                                 // | || [B.1.1] CNT_LF  ||
        }                                                                                                            // | || [B.1.1] END_LF  ||
        if c == ' ' || c == '\t' {                                                                                   // | || [B.1.1] HIT_WS  ||
            pendingSpace = true                                                                                      // | || [B.1.1] MRK_WS  ||
            i++                                                                                                      // | || [B.1.1] INC_WS  ||
            continue                                                                                                 // | || [B.1.1] CNT_WS  ||
        }                                                                                                            // | || [B.1.1] END_WS  ||
        if c == '/' && i+1 < n && raw[i+1] == '/' {                                                                  // | || [B.1.1] LN_CMT  ||
            i += 2                                                                                                   // | || [B.1.1] SKP_SL  ||
            for i < n && raw[i] != '\n' {                                                                            // | || [B.1.1] LP_LCMT ||
                i++                                                                                                  // | || [B.1.1] INC_LC  ||
            }                                                                                                        // | || [B.1.1] END_LC  ||
            continue                                                                                                 // | || [B.1.1] CNT_LC  ||
        }                                                                                                            // | || [B.1.1] END_LCM ||
        if c == '/' && i+1 < n && raw[i+1] == '*' {                                                                  // | || [B.1.1] BLK_CMT ||
            i += 2                                                                                                   // | || [B.1.1] SKP_BC  ||
            for i+1 < n && !(raw[i] == '*' && raw[i+1] == '/') {                                                     // | || [B.1.1] LP_BCMT ||
                if raw[i] == '\n' {                                                                                  // | || [B.1.1] BC_LF   ||
                    pendingSpace = false                                                                             // | || [B.1.1] BC_CLR  ||
                    flushLine()                                                                                      // | || [B.1.1] BC_FLS  ||
                }                                                                                                    // | || [B.1.1] END_BLF ||
                i++                                                                                                  // | || [B.1.1] INC_BC  ||
            }                                                                                                        // | || [B.1.1] END_LBC ||
            if i+1 < n {                                                                                             // | || [B.1.1] CLS_BC  ||
                i += 2                                                                                               // | || [B.1.1] SKP_CE  ||
            } else {                                                                                                 // | || [B.1.1] EOF_BC  ||
                i = n                                                                                                // | || [B.1.1] SET_EOF ||
            }                                                                                                        // | || [B.1.1] END_CBC ||
            pendingSpace = true                                                                                      // | || [B.1.1] SP_BC   ||
            continue                                                                                                 // | || [B.1.1] CNT_BC  ||
        }                                                                                                            // | || [B.1.1] END_BCM ||
        if c == '"' {                                                                                                // | || [B.1.1] STR_LIT ||
            emitChar('"')                                                                                            // | || [B.1.1] EM_Q1   ||
            i++                                                                                                      // | || [B.1.1] INC_Q1  ||
            for i < n {                                                                                              // | || [B.1.1] LP_STR  ||
                ch := raw[i]                                                                                         // | || [B.1.1] STR_CH  ||
                line.WriteByte(ch)                                                                                   // | || [B.1.1] WR_SCH  ||
                i++                                                                                                  // | || [B.1.1] INC_SCH ||
                if ch == '\\' && i < n {                                                                             // | || [B.1.1] STR_ESC ||
                    line.WriteByte(raw[i])                                                                           // | || [B.1.1] WR_SES  ||
                    i++                                                                                              // | || [B.1.1] INC_SES ||
                    continue                                                                                         // | || [B.1.1] CNT_SES ||
                }                                                                                                    // | || [B.1.1] END_SES ||
                if ch == '"' || ch == '\n' {                                                                         // | || [B.1.1] STR_END ||
                    break                                                                                            // | || [B.1.1] BRK_STR ||
                }                                                                                                    // | || [B.1.1] END_STE ||
            }                                                                                                        // | || [B.1.1] END_LPS ||
            continue                                                                                                 // | || [B.1.1] CNT_STR ||
        }                                                                                                            // | || [B.1.1] END_STL ||
        if c == '`' {                                                                                                // | || [B.1.1] RAW_LIT ||
            emitChar('`')                                                                                            // | || [B.1.1] EM_BT   ||
            i++                                                                                                      // | || [B.1.1] INC_BT  ||
            for i < n {                                                                                              // | || [B.1.1] LP_BT   ||
                ch := raw[i]                                                                                         // | || [B.1.1] BT_CH   ||
                line.WriteByte(ch)                                                                                   // | || [B.1.1] WR_BT   ||
                i++                                                                                                  // | || [B.1.1] INC_BTC ||
                if ch == '`' {                                                                                       // | || [B.1.1] BT_END  ||
                    break                                                                                            // | || [B.1.1] BRK_BT  ||
                }                                                                                                    // | || [B.1.1] END_BTE ||
            }                                                                                                        // | || [B.1.1] END_LPB ||
            continue                                                                                                 // | || [B.1.1] CNT_BT  ||
        }                                                                                                            // | || [B.1.1] END_RAW ||
        if c == '\'' {                                                                                               // | || [B.1.1] CHR_LIT ||
            if end := matchCharLiteralEnd(raw, i); end > i {                                                         // | || [B.1.1] HAS_CHR ||
                if pendingSpace && line.Len() > 0 {                                                                  // | || [B.1.1] CHR_SP  ||
                    line.WriteByte(' ')                                                                              // | || [B.1.1] WR_CSP  ||
                }                                                                                                    // | || [B.1.1] END_CSP ||
                pendingSpace = false                                                                                 // | || [B.1.1] CLR_CSP ||
                line.Write(raw[i:end])                                                                               // | || [B.1.1] WR_CHR  ||
                i = end                                                                                              // | || [B.1.1] ADV_CHR ||
                continue                                                                                             // | || [B.1.1] CNT_CHR ||
            }                                                                                                        // | || [B.1.1] END_HCH ||
        }                                                                                                            // | || [B.1.1] END_CHL ||
        emitChar(c)                                                                                                  // | || [B.1.1] EM_ACT  ||
        i++                                                                                                          // | || [B.1.1] INC_ACT ||
    }                                                                                                                // | || [B.1.1] END_LPR ||
    flushLine()                                                                                                      // | || [B.1.1] FLS_END ||
    return out.Bytes()                                                                                               // | || [B.1.1] RET_OUT ||
}                                                                                                                    // | || [B.1.1] END_STR ||
// SemanticCodeDigest hashes active code tokens ignoring // and /* */ comments & blank lines.                        // | || [B.1.1] DOC_SCD ||
func SemanticCodeDigest(raw []byte) string {                                                                         // | || [B.1.1] FN_SCD  ||
    return RawBytesDigest(StripCommentsActiveCode(raw))                                                              // | || [B.1.1] RET_SCD ||
}                                                                                                                    // | || [B.1.1] END_SCD ||
// SemanticFileDigest reads path and computes its comment-stripped SemanticCodeDigest.                               // | || [B.1.1] DOC_SFD ||
func SemanticFileDigest(path string) (string, error) {                                                               // | || [B.1.1] FN_SFD  ||
    raw, err := os.ReadFile(path)                                                                                    // | || [B.1.1] RD_SF   ||
    if err != nil {                                                                                                  // | || [B.1.1] CHK_SFE ||
        return "", err                                                                                               // | || [B.1.1] RET_SFE ||
    }                                                                                                                // | || [B.1.1] END_SFE ||
    return SemanticCodeDigest(raw), nil                                                                              // | || [B.1.1] RET_SF  ||
}                                                                                                                    // | || [B.1.1] END_SFD ||
func isCodeSourceExt(path string) bool {                                                                             // | || [B.1.1] FN_CSE  ||
    ext := strings.ToLower(filepath.Ext(path))                                                                       // | || [B.1.1] EXT_LC  ||
    return ext == ".c" || ext == ".h" || ext == ".cpp" || ext == ".hpp" ||                                           // | || [B.1.1] EXT_1   ||
        ext == ".rs" || ext == ".go" || ext == ".s"                                                                  // | || [B.1.1] EXT_2   ||
}                                                                                                                    // | || [B.1.1] END_CSE ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Track 0 Acyclic Include DAG & Closure Digest Engine | Z=0 DAG ]-----------------------------+ || [B.2] DAG_ENG   ||
// || | DOC: WHAT - Parses `#include "bedrock/..."` edges, rejects cycles via 3-color DFS & hashes transitive closures. | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Pinpoints exactly which CTest floors and static-analyzer TUs depend on an edited bedrock header.    | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Strips comments before scanning includes, computes sorted closures & maps all 16 CTest floor labels.| || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Include Parser, Cycle-Checked DAG Builder & 16-Floor Closure Hashing ]----------------------------- | || [B.2.1] DAG     ||
// Track0CTestFloors returns the canonical 16 Track 0 CTest label groups and unit entrypoints.                       // | || [B.2.1] DOC_FLR ||
func Track0CTestFloors() []CTestFloorSpec {                                                                          // | || [B.2.1] FN_FLR  ||
    return []CTestFloorSpec{                                                                                         // | || [B.2.1] FLR_BEG ||
        {Label: "floor0_prelude", UnitRel: "tests/unit/bedrock/prelude/c_prelude_test.c"},                           // | || [B.2.1] F_00    ||
        {Label: "floor1_chassis", UnitRel: "tests/unit/bedrock/chassis/c_chassis_test.c"},                           // | || [B.2.1] F_01    ||
        {Label: "floor2_sentinels", UnitRel: "tests/unit/bedrock/sentinels/c_sentinels_test.c"},                     // | || [B.2.1] F_02    ||
        {Label: "floor2_scan", UnitRel: "tests/unit/bedrock/scan/c_scan_test.c"},                                    // | || [B.2.1] F_03    ||
        {Label: "floor2_trit", UnitRel: "tests/unit/bedrock/trit/c_trit_test.c"},                                    // | || [B.2.1] F_04    ||
        {Label: "floor2_integrity", UnitRel: "tests/unit/bedrock/integrity/c_integrity_test.c"},                     // | || [B.2.1] F_05    ||
        {Label: "floor2_time", UnitRel: "tests/unit/bedrock/time/c_time_test.c"},                                    // | || [B.2.1] F_06    ||
        {Label: "floor2_std", UnitRel: "tests/unit/bedrock/std/c_std_test.c"},                                       // | || [B.2.1] F_07    ||
        {Label: "floor2_vault", UnitRel: "tests/unit/bedrock/vault/c_vault_test.c"},                                 // | || [B.2.1] F_08    ||
        {Label: "floor3_registers", UnitRel: "tests/unit/bedrock/registers/c_registers_test.c"},                     // | || [B.2.1] F_09    ||
        {Label: "floor3_isa", UnitRel: "tests/unit/bedrock/isa/c_isa_test.c"},                                       // | || [B.2.1] F_10    ||
        {Label: "floor4_capabilities",                                                                               // | || [B.2.1] F_11    ||
            UnitRel: "tests/unit/bedrock/capabilities/c_capabilities_test.c"},                                       // | || [B.2.1] F_11B   ||
        {Label: "floor4_fs", UnitRel: "tests/unit/bedrock/fs/c_fs_test.c"},                                          // | || [B.2.1] F_12    ||
        {Label: "floor4_embodiment",                                                                                 // | || [B.2.1] F_12B   ||
            UnitRel: "tests/unit/bedrock/embodiment/c_embodiment_test.c"},                                           // | || [B.2.1] F_12C   ||
        {Label: "floor4_sabbath", UnitRel: "tests/unit/bedrock/sabbath/c_sabbath_test.c"},                           // | || [B.2.1] F_12D   ||
        {Label: "floor4_quarantine",                                                                                 // | || [B.2.1] F_12E   ||
            UnitRel: "tests/unit/bedrock/quarantine/c_quarantine_test.c"},                                           // | || [B.2.1] F_12F   ||
        {Label: "floor5_readers", UnitRel: "tests/unit/bedrock/readers/c_dual_reader_parity.c"},                     // | || [B.2.1] F_13    ||
        {Label: "floor6_orchestrator",                                                                               // | || [B.2.1] F_14    ||
            UnitRel: "tests/unit/bedrock/orchestrator/c_bedrock_orchestrator_test.c"},                               // | || [B.2.1] F_14B   ||
        {Label: "gen_config", UnitRel: ""},                                                                          // | || [B.2.1] F_15    ||
    }                                                                                                                // | || [B.2.1] FLR_END ||
}                                                                                                                    // | || [B.2.1] END_FLR ||
func parseBedrockIncludes(raw []byte) []string {                                                                     // | || [B.2.1] FN_PINC ||
    active := StripCommentsActiveCode(raw)                                                                           // | || [B.2.1] ACT_RAW ||
    seen := make(map[string]struct{})                                                                                // | || [B.2.1] MK_SEEN ||
    var deps []string                                                                                                // | || [B.2.1] SL_DEPS ||
    for _, line := range strings.Split(string(active), "\n") {                                                       // | || [B.2.1] LP_INC  ||
        t := strings.TrimSpace(line)                                                                                 // | || [B.2.1] TRM_L   ||
        if !strings.HasPrefix(t, "#") {                                                                              // | || [B.2.1] CHK_HSH ||
            continue                                                                                                 // | || [B.2.1] CNT_HSH ||
        }                                                                                                            // | || [B.2.1] END_HSH ||
        rest := strings.TrimSpace(strings.TrimPrefix(t, "#"))                                                        // | || [B.2.1] TRM_HSH ||
        if !strings.HasPrefix(rest, "include") {                                                                     // | || [B.2.1] CHK_INC ||
            continue                                                                                                 // | || [B.2.1] CNT_INC ||
        }                                                                                                            // | || [B.2.1] END_INC ||
        rest = strings.TrimSpace(strings.TrimPrefix(rest, "include"))                                                // | || [B.2.1] TRM_INC ||
        if !strings.HasPrefix(rest, "\"") {                                                                          // | || [B.2.1] CHK_QT  ||
            continue                                                                                                 // | || [B.2.1] CNT_QT  ||
        }                                                                                                            // | || [B.2.1] END_QT  ||
        end := strings.IndexByte(rest[1:], '"')                                                                      // | || [B.2.1] IDX_QT  ||
        if end <= 0 {                                                                                                // | || [B.2.1] CHK_END ||
            continue                                                                                                 // | || [B.2.1] CNT_END ||
        }                                                                                                            // | || [B.2.1] END_END ||
        inc := filepath.ToSlash(strings.TrimSpace(rest[1 : 1+end]))                                                  // | || [B.2.1] GET_INC ||
        if !strings.HasPrefix(inc, "bedrock/") {                                                                     // | || [B.2.1] CHK_BR  ||
            continue                                                                                                 // | || [B.2.1] CNT_BR  ||
        }                                                                                                            // | || [B.2.1] END_BR  ||
        rel := "include/" + inc                                                                                      // | || [B.2.1] MK_REL  ||
        if _, dup := seen[rel]; !dup {                                                                               // | || [B.2.1] CHK_DUP ||
            seen[rel] = struct{}{}                                                                                   // | || [B.2.1] MRK_DUP ||
            deps = append(deps, rel)                                                                                 // | || [B.2.1] ADD_DEP ||
        }                                                                                                            // | || [B.2.1] END_DUP ||
    }                                                                                                                // | || [B.2.1] END_LPI ||
    sort.Strings(deps)                                                                                               // | || [B.2.1] SRT_DEP ||
    return deps                                                                                                      // | || [B.2.1] RET_DEP ||
}                                                                                                                    // | || [B.2.1] END_PIN ||
// BuildIncludeDAGFromMap builds a cycle-checked include DAG from an in-memory file map.                             // | || [B.2.1] DOC_BMM ||
func BuildIncludeDAGFromMap(t0Dir string, files map[string][]byte) (*Track0DAG, error) {                             // | || [B.2.1] FN_BMM  ||
    dag := &Track0DAG{                                                                                               // | || [B.2.1] MK_DAG  ||
        T0Dir:   t0Dir,                                                                                              // | || [B.2.1] SET_DIR ||
        Direct:  make(map[string][]string, len(files)),                                                              // | || [B.2.1] MK_DR   ||
        Closure: make(map[string][]string, len(files)),                                                              // | || [B.2.1] MK_CL   ||
        Reverse: make(map[string][]string),                                                                          // | || [B.2.1] MK_RV   ||
    }                                                                                                                // | || [B.2.1] DAG_INI ||
    nodes := make([]string, 0, len(files))                                                                           // | || [B.2.1] MK_NOD  ||
    for k := range files {                                                                                           // | || [B.2.1] LP_NOD  ||
        nodes = append(nodes, k)                                                                                     // | || [B.2.1] ADD_NOD ||
        if strings.HasPrefix(k, "include/bedrock/") {                                                                // | || [B.2.1] CNT_HDR ||
            dag.HeaderCount++                                                                                        // | || [B.2.1] INC_HDR ||
        } else if strings.HasPrefix(k, "tests/unit/bedrock/") {                                                      // | || [B.2.1] CNT_UNT ||
            dag.UnitCount++                                                                                          // | || [B.2.1] INC_UNT ||
        }                                                                                                            // | || [B.2.1] END_CNT ||
    }                                                                                                                // | || [B.2.1] END_LPN ||
    sort.Strings(nodes)                                                                                              // | || [B.2.1] SRT_NOD ||
    for _, n := range nodes {                                                                                        // | || [B.2.1] LP_EDG  ||
        rawDeps := parseBedrockIncludes(files[n])                                                                    // | || [B.2.1] PRS_EDG ||
        var valid []string                                                                                           // | || [B.2.1] SL_VAL  ||
        for _, dep := range rawDeps {                                                                                // | || [B.2.1] LP_VAL  ||
            if _, exists := files[dep]; exists {                                                                     // | || [B.2.1] CHK_EX  ||
                valid = append(valid, dep)                                                                           // | || [B.2.1] ADD_VAL ||
            }                                                                                                        // | || [B.2.1] END_EX  ||
        }                                                                                                            // | || [B.2.1] END_LPV ||
        dag.Direct[n] = valid                                                                                        // | || [B.2.1] SET_DR  ||
    }                                                                                                                // | || [B.2.1] END_LPE ||
    color := make(map[string]uint8, len(nodes))                                                                      // | || [B.2.1] MK_COL  ||
    var dfs func(u string) error                                                                                     // | || [B.2.1] DCL_DFS ||
    dfs = func(u string) error {                                                                                     // | || [B.2.1] FN_DFS  ||
        color[u] = 1                                                                                                 // | || [B.2.1] MRK_VIS ||
        set := map[string]struct{}{u: {}}                                                                            // | || [B.2.1] MK_SET  ||
        for _, v := range dag.Direct[u] {                                                                            // | || [B.2.1] LP_CHLD ||
            if color[v] == 1 {                                                                                       // | || [B.2.1] HIT_CYC ||
                return fmt.Errorf("track0 include DAG cycle detected: %s -> %s", u, v)                               // | || [B.2.1] ERR_CYC ||
            }                                                                                                        // | || [B.2.1] END_CYC ||
            if color[v] == 0 {                                                                                       // | || [B.2.1] NOT_VIS ||
                if err := dfs(v); err != nil {                                                                       // | || [B.2.1] REC_DFS ||
                    return err                                                                                       // | || [B.2.1] RET_DFS ||
                }                                                                                                    // | || [B.2.1] END_REC ||
            }                                                                                                        // | || [B.2.1] END_NV  ||
            for _, c := range dag.Closure[v] {                                                                       // | || [B.2.1] LP_CLV  ||
                set[c] = struct{}{}                                                                                  // | || [B.2.1] ADD_CLV ||
            }                                                                                                        // | || [B.2.1] END_CLV ||
        }                                                                                                            // | || [B.2.1] END_LPC ||
        color[u] = 2                                                                                                 // | || [B.2.1] MRK_DN  ||
        cl := make([]string, 0, len(set))                                                                            // | || [B.2.1] SL_CL   ||
        for k := range set {                                                                                         // | || [B.2.1] LP_SET  ||
            cl = append(cl, k)                                                                                       // | || [B.2.1] ADD_CL  ||
        }                                                                                                            // | || [B.2.1] END_SET ||
        sort.Strings(cl)                                                                                             // | || [B.2.1] SRT_CL  ||
        dag.Closure[u] = cl                                                                                          // | || [B.2.1] SET_CL  ||
        return nil                                                                                                   // | || [B.2.1] DFS_OK  ||
    }                                                                                                                // | || [B.2.1] END_DFS ||
    for _, n := range nodes {                                                                                        // | || [B.2.1] LP_ALL  ||
        if color[n] == 0 {                                                                                           // | || [B.2.1] CHK_C0  ||
            if err := dfs(n); err != nil {                                                                           // | || [B.2.1] DO_DFS  ||
                return nil, err                                                                                      // | || [B.2.1] RET_CE  ||
            }                                                                                                        // | || [B.2.1] END_DD  ||
        }                                                                                                            // | || [B.2.1] END_C0  ||
    }                                                                                                                // | || [B.2.1] END_LPA ||
    revSet := make(map[string]map[string]struct{})                                                                   // | || [B.2.1] MK_RVS  ||
    for _, n := range nodes {                                                                                        // | || [B.2.1] LP_RV   ||
        for _, dep := range dag.Closure[n] {                                                                         // | || [B.2.1] LP_RVD  ||
            if dep == n {                                                                                            // | || [B.2.1] SKP_SLF ||
                continue                                                                                             // | || [B.2.1] CNT_SLF ||
            }                                                                                                        // | || [B.2.1] END_SLF ||
            if revSet[dep] == nil {                                                                                  // | || [B.2.1] INI_RV  ||
                revSet[dep] = make(map[string]struct{})                                                              // | || [B.2.1] MK_RVM  ||
            }                                                                                                        // | || [B.2.1] END_IRV ||
            revSet[dep][n] = struct{}{}                                                                              // | || [B.2.1] ADD_RV  ||
        }                                                                                                            // | || [B.2.1] END_LRD ||
    }                                                                                                                // | || [B.2.1] END_LRV ||
    for dep, m := range revSet {                                                                                     // | || [B.2.1] LP_SRT  ||
        sl := make([]string, 0, len(m))                                                                              // | || [B.2.1] SL_RV   ||
        for u := range m {                                                                                           // | || [B.2.1] LP_M    ||
            sl = append(sl, u)                                                                                       // | || [B.2.1] ADD_U   ||
        }                                                                                                            // | || [B.2.1] END_M   ||
        sort.Strings(sl)                                                                                             // | || [B.2.1] SRT_RV  ||
        dag.Reverse[dep] = sl                                                                                        // | || [B.2.1] SET_RV  ||
    }                                                                                                                // | || [B.2.1] END_SRT ||
    return dag, nil                                                                                                  // | || [B.2.1] RET_DAG ||
}                                                                                                                    // | || [B.2.1] END_BMM ||
// BuildTrack0DAG walks Track 0 include/bedrock and tests/unit/bedrock to construct its include DAG.                 // | || [B.2.1] DOC_BT0 ||
func BuildTrack0DAG(t0Dir string) (*Track0DAG, error) {                                                              // | || [B.2.1] FN_BT0  ||
    files := make(map[string][]byte)                                                                                 // | || [B.2.1] MK_FLS  ||
    walkSub := func(sub string) error {                                                                              // | || [B.2.1] FN_WSB  ||
        root := filepath.Join(t0Dir, filepath.FromSlash(sub))                                                        // | || [B.2.1] SUB_RT  ||
        if _, err := os.Stat(root); err != nil {                                                                     // | || [B.2.1] CHK_ST  ||
            return nil                                                                                               // | || [B.2.1] SKP_MS  ||
        }                                                                                                            // | || [B.2.1] END_ST  ||
        return filepath.WalkDir(root, func(p string, d fs.DirEntry, wErr error) error {                              // | || [B.2.1] DO_WLK  ||
            if wErr != nil || d.IsDir() {                                                                            // | || [B.2.1] CHK_WD  ||
                return wErr                                                                                          // | || [B.2.1] RET_WD  ||
            }                                                                                                        // | || [B.2.1] END_WD  ||
            ext := strings.ToLower(filepath.Ext(p))                                                                  // | || [B.2.1] GET_EX  ||
            if ext != ".h" && ext != ".c" && ext != ".cpp" && ext != ".hpp" {                                        // | || [B.2.1] FLT_EX  ||
                return nil                                                                                           // | || [B.2.1] SKP_EX  ||
            }                                                                                                        // | || [B.2.1] END_EX  ||
            info, iErr := d.Info()                                                                                   // | || [B.2.1] GET_IN  ||
            if iErr != nil || info.Size() == 0 {                                                                     // | || [B.2.1] SKP_0B  ||
                return nil                                                                                           // | || [B.2.1] RET_0B  ||
            }                                                                                                        // | || [B.2.1] END_0B  ||
            rel, rErr := filepath.Rel(t0Dir, p)                                                                      // | || [B.2.1] DO_REL  ||
            if rErr != nil {                                                                                         // | || [B.2.1] CHK_RL  ||
                return rErr                                                                                          // | || [B.2.1] RET_RL  ||
            }                                                                                                        // | || [B.2.1] END_RL  ||
            raw, rdErr := os.ReadFile(p)                                                                             // | || [B.2.1] RD_SRC  ||
            if rdErr != nil {                                                                                        // | || [B.2.1] CHK_RD  ||
                return rdErr                                                                                         // | || [B.2.1] RET_RD  ||
            }                                                                                                        // | || [B.2.1] END_RD  ||
            files[filepath.ToSlash(rel)] = raw                                                                       // | || [B.2.1] SET_FL  ||
            return nil                                                                                               // | || [B.2.1] WLK_OK  ||
        })                                                                                                           // | || [B.2.1] END_WLK ||
    }                                                                                                                // | || [B.2.1] END_WSB ||
    if err := walkSub("include/bedrock"); err != nil {                                                               // | || [B.2.1] WLK_INC ||
        return nil, err                                                                                              // | || [B.2.1] ERR_INC ||
    }                                                                                                                // | || [B.2.1] END_INC ||
    if err := walkSub("tests/unit/bedrock"); err != nil {                                                            // | || [B.2.1] WLK_UNT ||
        return nil, err                                                                                              // | || [B.2.1] ERR_UNT ||
    }                                                                                                                // | || [B.2.1] END_UNT ||
    return BuildIncludeDAGFromMap(t0Dir, files)                                                                      // | || [B.2.1] RET_BM  ||
}                                                                                                                    // | || [B.2.1] END_BT0 ||
// TUClosureSemanticDigest computes the semantic SHA-256 over a unit's full transitive closure.                      // | || [B.2.1] DOC_TUC ||
func TUClosureSemanticDigest(dag *Track0DAG, unitRel, toolSig string) (string, error) {                              // | || [B.2.1] FN_TUC  ||
    if dag == nil {                                                                                                  // | || [B.2.1] CHK_NIL ||
        return "", errors.New("nil Track0DAG")                                                                       // | || [B.2.1] ERR_NIL ||
    }                                                                                                                // | || [B.2.1] END_NIL ||
    rel := filepath.ToSlash(unitRel)                                                                                 // | || [B.2.1] NRM_REL ||
    closure, ok := dag.Closure[rel]                                                                                  // | || [B.2.1] GET_CL  ||
    if !ok || len(closure) == 0 {                                                                                    // | || [B.2.1] CHK_CL  ||
        return "", fmt.Errorf("unit %q absent from Track 0 DAG", rel)                                                // | || [B.2.1] ERR_CL  ||
    }                                                                                                                // | || [B.2.1] END_CL  ||
    h := sha256.New()                                                                                                // | || [B.2.1] MK_SHA  ||
    _, _ = fmt.Fprintf(h, "baton_tu_v1|%s\n", toolSig)                                                               // | || [B.2.1] WR_SIG  ||
    for _, dep := range closure {                                                                                    // | || [B.2.1] LP_CL   ||
        abs := filepath.Join(dag.T0Dir, filepath.FromSlash(dep))                                                     // | || [B.2.1] DEP_ABS ||
        d, err := SemanticFileDigest(abs)                                                                            // | || [B.2.1] SEM_DEP ||
        if err != nil {                                                                                              // | || [B.2.1] CHK_DE  ||
            return "", err                                                                                           // | || [B.2.1] RET_DE  ||
        }                                                                                                            // | || [B.2.1] END_DE  ||
        _, _ = fmt.Fprintf(h, "%s=%s\n", dep, d)                                                                     // | || [B.2.1] WR_DEP  ||
    }                                                                                                                // | || [B.2.1] END_LPC ||
    return hex.EncodeToString(h.Sum(nil)), nil                                                                       // | || [B.2.1] RET_HEX ||
}                                                                                                                    // | || [B.2.1] END_TUC ||
func hashDirRawSelected(dir string, exts map[string]bool) (string, error) {                                          // | || [B.2.1] FN_HDR  ||
    if _, err := os.Stat(dir); err != nil {                                                                          // | || [B.2.1] CHK_DS  ||
        return "missing", nil                                                                                        // | || [B.2.1] RET_MS  ||
    }                                                                                                                // | || [B.2.1] END_DS  ||
    var paths []string                                                                                               // | || [B.2.1] SL_PTH  ||
    err := filepath.WalkDir(dir, func(p string, d fs.DirEntry, wErr error) error {                                   // | || [B.2.1] WLK_D   ||
        if wErr != nil || d.IsDir() {                                                                                // | || [B.2.1] CHK_DD  ||
            return wErr                                                                                              // | || [B.2.1] RET_DD  ||
        }                                                                                                            // | || [B.2.1] END_DD  ||
        if exts != nil && !exts[strings.ToLower(filepath.Ext(p))] {                                                  // | || [B.2.1] FLT_E   ||
            return nil                                                                                               // | || [B.2.1] SKP_E   ||
        }                                                                                                            // | || [B.2.1] END_FE  ||
        paths = append(paths, p)                                                                                     // | || [B.2.1] ADD_P   ||
        return nil                                                                                                   // | || [B.2.1] WLK_OK  ||
    })                                                                                                               // | || [B.2.1] END_WLK ||
    if err != nil {                                                                                                  // | || [B.2.1] CHK_WE  ||
        return "", err                                                                                               // | || [B.2.1] RET_WE  ||
    }                                                                                                                // | || [B.2.1] END_WE  ||
    sort.Strings(paths)                                                                                              // | || [B.2.1] SRT_P   ||
    h := sha256.New()                                                                                                // | || [B.2.1] MK_H    ||
    for _, p := range paths {                                                                                        // | || [B.2.1] LP_P    ||
        rel, _ := filepath.Rel(dir, p)                                                                               // | || [B.2.1] REL_P   ||
        d, rErr := RawFileDigest(p)                                                                                  // | || [B.2.1] RAW_P   ||
        if rErr != nil {                                                                                             // | || [B.2.1] CHK_RP  ||
            return "", rErr                                                                                          // | || [B.2.1] RET_RP  ||
        }                                                                                                            // | || [B.2.1] END_RP  ||
        _, _ = fmt.Fprintf(h, "%s=%s\n", filepath.ToSlash(rel), d)                                                   // | || [B.2.1] WR_P    ||
    }                                                                                                                // | || [B.2.1] END_LPP ||
    return hex.EncodeToString(h.Sum(nil)), nil                                                                       // | || [B.2.1] RET_H   ||
}                                                                                                                    // | || [B.2.1] END_HDR ||
// FloorClosureSemanticDigest computes the composite semantic+cmake digest for one CTest floor.                      // | || [B.2.1] DOC_FCS ||
func FloorClosureSemanticDigest(                                                                                     // | || [B.2.1] FN_FCS  ||
    wsRoot string, dag *Track0DAG, floor CTestFloorSpec, presetSig string,                                           // | || [B.2.1] FN_FCS2 ||
) (string, error) {                                                                                                  // | || [B.2.1] FN_FCS3 ||
    h := sha256.New()                                                                                                // | || [B.2.1] MK_FH   ||
    _, _ = fmt.Fprintf(h, "baton_floor_v1|%s|%s\n", floor.Label, presetSig)                                          // | || [B.2.1] WR_FSIG ||
    cmkExts := map[string]bool{".cmake": true}                                                                       // | || [B.2.1] EXT_CMK ||
    cmakeDig, err := hashDirRawSelected(filepath.Join(wsRoot, "cmake"), cmkExts)                                     // | || [B.2.1] H_CMK   ||
    if err != nil {                                                                                                  // | || [B.2.1] CHK_CMK ||
        return "", err                                                                                               // | || [B.2.1] RET_CMK ||
    }                                                                                                                // | || [B.2.1] END_CMK ||
    _, _ = fmt.Fprintf(h, "cmake=%s\n", cmakeDig)                                                                    // | || [B.2.1] WR_CMK  ||
    if cmkList, cErr := RawFileDigest(filepath.Join(dag.T0Dir, "CMakeLists.txt")); cErr == nil {                     // | || [B.2.1] H_CML   ||
        _, _ = fmt.Fprintf(h, "cmakelists=%s\n", cmkList)                                                            // | || [B.2.1] WR_CML  ||
    }                                                                                                                // | || [B.2.1] END_CML ||
    if floor.UnitRel != "" {                                                                                         // | || [B.2.1] HAS_UNT ||
        tuDig, tErr := TUClosureSemanticDigest(dag, floor.UnitRel, presetSig)                                        // | || [B.2.1] H_TU    ||
        if tErr != nil {                                                                                             // | || [B.2.1] CHK_TU  ||
            return "", tErr                                                                                          // | || [B.2.1] RET_TU  ||
        }                                                                                                            // | || [B.2.1] END_TU  ||
        _, _ = fmt.Fprintf(h, "tu=%s\n", tuDig)                                                                      // | || [B.2.1] WR_TU   ||
    }                                                                                                                // | || [B.2.1] END_UNT ||
    isDataFl := floor.Label == "floor5_readers" ||                                                                   // | || [B.2.1] DATA_F1 ||
        floor.Label == "floor6_orchestrator" || floor.Label == "gen_config"                                          // | || [B.2.1] DATA_F2 ||
    if isDataFl {                                                                                                    // | || [B.2.1] DATA_FL ||
        dataExts := map[string]bool{".toml": true, ".tablet": true, ".slate": true}                                  // | || [B.2.1] EXT_DT  ||
        cfgDig, cErr := hashDirRawSelected(filepath.Join(dag.T0Dir, "config"), dataExts)                             // | || [B.2.1] H_CFG   ||
        if cErr != nil {                                                                                             // | || [B.2.1] CHK_CFG ||
            return "", cErr                                                                                          // | || [B.2.1] RET_CFG ||
        }                                                                                                            // | || [B.2.1] END_CFG ||
        _, _ = fmt.Fprintf(h, "config=%s\n", cfgDig)                                                                 // | || [B.2.1] WR_CFG  ||
        if floor.Label == "floor5_readers" {                                                                         // | || [B.2.1] IF_RDR  ||
            datDig, dErr := hashDirRawSelected(filepath.Join(dag.T0Dir, "data"), dataExts)                           // | || [B.2.1] H_DAT   ||
            if dErr != nil {                                                                                         // | || [B.2.1] CHK_DAT ||
                return "", dErr                                                                                      // | || [B.2.1] RET_DAT ||
            }                                                                                                        // | || [B.2.1] END_DAT ||
            _, _ = fmt.Fprintf(h, "data=%s\n", datDig)                                                               // | || [B.2.1] WR_DAT  ||
        }                                                                                                            // | || [B.2.1] END_RDR ||
    }                                                                                                                // | || [B.2.1] END_DFL ||
    return hex.EncodeToString(h.Sum(nil)), nil                                                                       // | || [B.2.1] RET_FCS ||
}                                                                                                                    // | || [B.2.1] END_FCS ||
// TrackInputDigest computes a deterministic track-wide digest ("semantic" or "raw" rail).                           // | || [B.2.1] DOC_TID ||
func TrackInputDigest(                                                                                               // | || [B.2.1] FN_TID  ||
    wsRoot, tid string, td workspace.TrackDir, rail string, toolBin string,                                          // | || [B.2.1] FN_TID2 ||
) (string, error) {                                                                                                  // | || [B.2.1] FN_TID3 ||
    var paths []string                                                                                               // | || [B.2.1] SL_PTHS ||
    err := filepath.WalkDir(td.AbsPath, func(p string, d fs.DirEntry, wErr error) error {                            // | || [B.2.1] WLK_TRK ||
        if wErr != nil {                                                                                             // | || [B.2.1] CHK_WE  ||
            return wErr                                                                                              // | || [B.2.1] RET_WE  ||
        }                                                                                                            // | || [B.2.1] END_WE  ||
        if d.IsDir() {                                                                                               // | || [B.2.1] IF_DIR  ||
            name := d.Name()                                                                                         // | || [B.2.1] D_NAME  ||
            if isSkippedWalkDir(name) || strings.Contains(filepath.ToSlash(p), "/templates") {                       // | || [B.2.1] SKP_D   ||
                return filepath.SkipDir                                                                              // | || [B.2.1] DO_SKP  ||
            }                                                                                                        // | || [B.2.1] END_SKP ||
            return nil                                                                                               // | || [B.2.1] CONT_D  ||
        }                                                                                                            // | || [B.2.1] END_DIR ||
        paths = append(paths, p)                                                                                     // | || [B.2.1] ADD_P   ||
        return nil                                                                                                   // | || [B.2.1] WLK_OK  ||
    })                                                                                                               // | || [B.2.1] END_WLK ||
    if err != nil {                                                                                                  // | || [B.2.1] CHK_ERR ||
        return "", err                                                                                               // | || [B.2.1] RET_ERR ||
    }                                                                                                                // | || [B.2.1] END_ERR ||
    sort.Strings(paths)                                                                                              // | || [B.2.1] SRT_P   ||
    h := sha256.New()                                                                                                // | || [B.2.1] MK_SHA  ||
    _, _ = fmt.Fprintf(h, "baton_track_v1|%s|%s\n", tid, rail)                                                       // | || [B.2.1] WR_HDR  ||
    if toolBin != "" {                                                                                               // | || [B.2.1] HAS_BIN ||
        if bDig, bErr := RawFileDigest(toolBin); bErr == nil {                                                       // | || [B.2.1] ST_BIN  ||
            _, _ = fmt.Fprintf(h, "tool=%s\n", bDig)                                                                 // | || [B.2.1] WR_BIN  ||
        }                                                                                                            // | || [B.2.1] END_STB ||
    }                                                                                                                // | || [B.2.1] END_BIN ||
    if tid == "t0" {                                                                                                 // | || [B.2.1] IF_T0   ||
        cmkDig, cErr := hashDirRawSelected(filepath.Join(wsRoot, "cmake"), nil)                                      // | || [B.2.1] H_T0C   ||
        if cErr != nil {                                                                                             // | || [B.2.1] CHK_T0C ||
            return "", cErr                                                                                          // | || [B.2.1] RET_T0C ||
        }                                                                                                            // | || [B.2.1] END_T0C ||
        _, _ = fmt.Fprintf(h, "ws_cmake=%s\n", cmkDig)                                                               // | || [B.2.1] WR_T0C  ||
    }                                                                                                                // | || [B.2.1] END_T0  ||
    for _, p := range paths {                                                                                        // | || [B.2.1] LP_F    ||
        rel, _ := filepath.Rel(td.AbsPath, p)                                                                        // | || [B.2.1] REL_F   ||
        var dig string                                                                                               // | || [B.2.1] DIG_V   ||
        var fErr error                                                                                               // | || [B.2.1] ERR_V   ||
        if rail == "semantic" && isCodeSourceExt(p) {                                                                // | || [B.2.1] USE_SEM ||
            dig, fErr = SemanticFileDigest(p)                                                                        // | || [B.2.1] DO_SEM  ||
        } else {                                                                                                     // | || [B.2.1] USE_RAW ||
            dig, fErr = RawFileDigest(p)                                                                             // | || [B.2.1] DO_RAW  ||
        }                                                                                                            // | || [B.2.1] END_RL  ||
        if fErr != nil {                                                                                             // | || [B.2.1] CHK_FE  ||
            return "", fErr                                                                                          // | || [B.2.1] RET_FE  ||
        }                                                                                                            // | || [B.2.1] END_FE  ||
        _, _ = fmt.Fprintf(h, "%s=%s\n", filepath.ToSlash(rel), dig)                                                 // | || [B.2.1] WR_F    ||
    }                                                                                                                // | || [B.2.1] END_LPF ||
    return hex.EncodeToString(h.Sum(nil)), nil                                                                       // | || [B.2.1] RET_TID ||
}                                                                                                                    // | || [B.2.1] END_TID ||
func t7Rung(label, ladder, rail string) Track7TestRungSpec {                                                         // | || [B.2.2] FN_MKR  ||
    return Track7TestRungSpec{Label: label, Key: "t7:test:" + label, Ladder: ladder, Rail: rail}                     // | || [B.2.2] RET_MKR ||
}                                                                                                                    // | || [B.2.2] END_MKR ||
// Track7TestRungs returns the 14 ordered bottom-up Track 7 test rungs (Rust + Go ladders).                          // | || [B.2.2] DOC_T7R ||
func Track7TestRungs() []Track7TestRungSpec {                                                                        // | || [B.2.2] FN_T7R  ||
    return []Track7TestRungSpec{                                                                                     // | || [B.2.2] T7R_BEG ||
        t7Rung("rust_lib", "rust", "semantic"),                                                                      // | || [B.2.2] R_01    ||
        t7Rung("rust_bins", "rust", "semantic"),                                                                     // | || [B.2.2] R_02    ||
        t7Rung("rust_unit", "rust", "semantic"),                                                                     // | || [B.2.2] R_03    ||
        t7Rung("rust_functional", "rust", "semantic"),                                                               // | || [B.2.2] R_04    ||
        t7Rung("rust_integrated", "rust", "semantic"),                                                               // | || [B.2.2] R_05    ||
        t7Rung("rust_doc", "rust", "mixed"),                                                                         // | || [B.2.2] R_06    ||
        t7Rung("rust_sys_fast", "rust", "mixed"),                                                                    // | || [B.2.2] R_07    ||
        t7Rung("rust_sys_auditors", "rust", "mixed"),                                                                // | || [B.2.2] R_08    ||
        t7Rung("rust_scaffold", "rust", "mixed"),                                                                    // | || [B.2.2] R_09    ||
        t7Rung("go_vet", "go", "semantic"),                                                                          // | || [B.2.2] R_10    ||
        t7Rung("go_race", "go", "semantic"),                                                                         // | || [B.2.2] R_11    ||
        t7Rung("go_links_race", "go", "semantic"),                                                                   // | || [B.2.2] R_12    ||
        t7Rung("go_bridge_race", "go", "semantic"),                                                                  // | || [B.2.2] R_13    ||
        t7Rung("go_pdf_race", "go", "semantic"),                                                                     // | || [B.2.2] R_14    ||
    }                                                                                                                // | || [B.2.2] T7R_END ||
}                                                                                                                    // | || [B.2.2] END_T7R ||
func hashFileOpt(path, rail string) (string, error) {                                                                // | || [B.2.2] FN_HFO  ||
    if _, err := os.Stat(path); err != nil {                                                                         // | || [B.2.2] CHK_HFO ||
        return "missing", nil                                                                                        // | || [B.2.2] MS_HFO  ||
    }                                                                                                                // | || [B.2.2] END_HFO ||
    if rail == "semantic" && isCodeSourceExt(path) {                                                                 // | || [B.2.2] SEM_HFO ||
        return SemanticFileDigest(path)                                                                              // | || [B.2.2] RET_SFO ||
    }                                                                                                                // | || [B.2.2] END_SFO ||
    return RawFileDigest(path)                                                                                       // | || [B.2.2] RET_RFO ||
}                                                                                                                    // | || [B.2.2] END_FHO ||
func hashDirFiltered(                                                                                                // | || [B.2.2] FN_HDF  ||
    dir, rail string, exts map[string]bool, skipFn func(string) bool,                                                // | || [B.2.2] HDF_ARG ||
) (string, error) {                                                                                                  // | || [B.2.2] HDF_RET ||
    if _, err := os.Stat(dir); err != nil {                                                                          // | || [B.2.2] HDF_ST  ||
        return "missing", nil                                                                                        // | || [B.2.2] HDF_MS  ||
    }                                                                                                                // | || [B.2.2] END_HST ||
    var paths []string                                                                                               // | || [B.2.2] HDF_SL  ||
    err := filepath.WalkDir(dir, func(p string, d fs.DirEntry, wErr error) error {                                   // | || [B.2.2] HDF_WLK ||
        if wErr != nil {                                                                                             // | || [B.2.2] HDF_WE  ||
            return wErr                                                                                              // | || [B.2.2] RET_HWE ||
        }                                                                                                            // | || [B.2.2] END_HWE ||
        if d.IsDir() {                                                                                               // | || [B.2.2] HDF_DIR ||
            if isSkippedWalkDir(d.Name()) {                                                                          // | || [B.2.2] HDF_SKD ||
                return filepath.SkipDir                                                                              // | || [B.2.2] RET_SKD ||
            }                                                                                                        // | || [B.2.2] END_SKD ||
            return nil                                                                                               // | || [B.2.2] CNT_DIR ||
        }                                                                                                            // | || [B.2.2] END_DIR ||
        if exts != nil && !exts[strings.ToLower(filepath.Ext(p))] {                                                  // | || [B.2.2] HDF_EXT ||
            return nil                                                                                               // | || [B.2.2] SKP_EXT ||
        }                                                                                                            // | || [B.2.2] END_EXT ||
        rel, _ := filepath.Rel(dir, p)                                                                               // | || [B.2.2] HDF_REL ||
        if skipFn != nil && skipFn(filepath.ToSlash(rel)) {                                                          // | || [B.2.2] HDF_SKP ||
            return nil                                                                                               // | || [B.2.2] RET_SKP ||
        }                                                                                                            // | || [B.2.2] END_SKP ||
        paths = append(paths, p)                                                                                     // | || [B.2.2] ADD_HP  ||
        return nil                                                                                                   // | || [B.2.2] OK_WLK  ||
    })                                                                                                               // | || [B.2.2] END_WLK ||
    if err != nil {                                                                                                  // | || [B.2.2] CHK_ERR ||
        return "", err                                                                                               // | || [B.2.2] RET_ERR ||
    }                                                                                                                // | || [B.2.2] END_ERR ||
    sort.Strings(paths)                                                                                              // | || [B.2.2] SRT_HP  ||
    h := sha256.New()                                                                                                // | || [B.2.2] MK_HH   ||
    for _, p := range paths {                                                                                        // | || [B.2.2] LP_HP   ||
        rel, _ := filepath.Rel(dir, p)                                                                               // | || [B.2.2] GET_REL ||
        d, fErr := hashFileOpt(p, rail)                                                                              // | || [B.2.2] DO_HF   ||
        if fErr != nil {                                                                                             // | || [B.2.2] CHK_FE  ||
            return "", fErr                                                                                          // | || [B.2.2] RET_FE  ||
        }                                                                                                            // | || [B.2.2] END_FE  ||
        _, _ = fmt.Fprintf(h, "%s=%s\n", filepath.ToSlash(rel), d)                                                   // | || [B.2.2] WR_HP   ||
    }                                                                                                                // | || [B.2.2] END_LP  ||
    return hex.EncodeToString(h.Sum(nil)), nil                                                                       // | || [B.2.2] RET_HDF ||
}                                                                                                                    // | || [B.2.2] END_HDF ||
func isRustBinRel(rel string) bool {                                                                                 // | || [B.2.2] FN_RBIN ||
    return rel == "main.rs" || strings.HasPrefix(rel, "bin/")                                                        // | || [B.2.2] CHK_RBN ||
}                                                                                                                    // | || [B.2.2] END_RBN ||
func t7RustLibCone(wsRoot, t7Dir string) (string, error) {                                                           // | || [B.2.2] FN_RLC  ||
    valDir := filepath.Join(t7Dir, "validator")                                                                      // | || [B.2.2] VAL_DIR ||
    crateDir := filepath.Join(valDir, "omnicheck")                                                                   // | || [B.2.2] CRT_DIR ||
    rsExt := map[string]bool{".rs": true}                                                                            // | || [B.2.2] RS_EXT  ||
    cfgDig, err := hashFileOpt(filepath.Join(wsRoot, ".cargo", "config.toml"), "raw")                                // | || [B.2.2] CFG_DIG ||
    if err != nil {                                                                                                  // | || [B.2.2] CHK_CG  ||
        return "", err                                                                                               // | || [B.2.2] RET_CG  ||
    }                                                                                                                // | || [B.2.2] END_CG  ||
    manDig, err := hashFileOpt(filepath.Join(crateDir, "Cargo.toml"), "raw")                                         // | || [B.2.2] MAN_DIG ||
    if err != nil {                                                                                                  // | || [B.2.2] CHK_MN  ||
        return "", err                                                                                               // | || [B.2.2] RET_MN  ||
    }                                                                                                                // | || [B.2.2] END_MN  ||
    bldDig, err := hashFileOpt(filepath.Join(crateDir, "build.rs"), "semantic")                                      // | || [B.2.2] BLD_DIG ||
    if err != nil {                                                                                                  // | || [B.2.2] CHK_BL  ||
        return "", err                                                                                               // | || [B.2.2] RET_BL  ||
    }                                                                                                                // | || [B.2.2] END_BL  ||
    regDig, err := hashFileOpt(filepath.Join(crateDir, "src", "registry.toml"), "raw")                               // | || [B.2.2] REG_DIG ||
    if err != nil {                                                                                                  // | || [B.2.2] CHK_RG  ||
        return "", err                                                                                               // | || [B.2.2] RET_RG  ||
    }                                                                                                                // | || [B.2.2] END_RG  ||
    rulDig, err := hashDirFiltered(filepath.Join(valDir, "rules"), "raw", nil, nil)                                  // | || [B.2.2] RUL_DIG ||
    if err != nil {                                                                                                  // | || [B.2.2] CHK_RL  ||
        return "", err                                                                                               // | || [B.2.2] RET_RL  ||
    }                                                                                                                // | || [B.2.2] END_RL  ||
    tplDig, err := hashDirFiltered(filepath.Join(valDir, "templates"), "raw", nil, nil)                              // | || [B.2.2] TPL_DIG ||
    if err != nil {                                                                                                  // | || [B.2.2] CHK_TP  ||
        return "", err                                                                                               // | || [B.2.2] RET_TP  ||
    }                                                                                                                // | || [B.2.2] END_TP  ||
    srcDig, err := hashDirFiltered(filepath.Join(crateDir, "src"), "semantic", rsExt, isRustBinRel)                  // | || [B.2.2] SRC_DIG ||
    if err != nil {                                                                                                  // | || [B.2.2] CHK_SR  ||
        return "", err                                                                                               // | || [B.2.2] RET_SR  ||
    }                                                                                                                // | || [B.2.2] END_SR  ||
    h := sha256.New()                                                                                                // | || [B.2.2] MK_RLH  ||
    _, _ = fmt.Fprintf(h, "cfg=%s\nman=%s\nbld=%s\nreg=%s\nrul=%s\ntpl=%s\nsrc=%s\n",                                // | || [B.2.2] WR_RL1  ||
        cfgDig, manDig, bldDig, regDig, rulDig, tplDig, srcDig)                                                      // | || [B.2.2] WR_RL2  ||
    return hex.EncodeToString(h.Sum(nil)), nil                                                                       // | || [B.2.2] RET_RLC ||
}                                                                                                                    // | || [B.2.2] END_RLC ||
func t7RustBinsCone(wsRoot, t7Dir string) (string, error) {                                                          // | || [B.2.2] FN_RBC  ||
    libDig, err := t7RustLibCone(wsRoot, t7Dir)                                                                      // | || [B.2.2] GET_LIB ||
    if err != nil {                                                                                                  // | || [B.2.2] CHK_LB  ||
        return "", err                                                                                               // | || [B.2.2] RET_LB  ||
    }                                                                                                                // | || [B.2.2] END_LB  ||
    srcDir := filepath.Join(t7Dir, "validator", "omnicheck", "src")                                                  // | || [B.2.2] SRC_DIR ||
    rsExt := map[string]bool{".rs": true}                                                                            // | || [B.2.2] RS_EXT2 ||
    mainDig, err := hashFileOpt(filepath.Join(srcDir, "main.rs"), "semantic")                                        // | || [B.2.2] MN_DIG  ||
    if err != nil {                                                                                                  // | || [B.2.2] CHK_MND ||
        return "", err                                                                                               // | || [B.2.2] RET_MND ||
    }                                                                                                                // | || [B.2.2] END_MND ||
    binDig, err := hashDirFiltered(filepath.Join(srcDir, "bin"), "semantic", rsExt, nil)                             // | || [B.2.2] BIN_DIG ||
    if err != nil {                                                                                                  // | || [B.2.2] CHK_BN  ||
        return "", err                                                                                               // | || [B.2.2] RET_BN  ||
    }                                                                                                                // | || [B.2.2] END_BN  ||
    h := sha256.New()                                                                                                // | || [B.2.2] MK_RBH  ||
    _, _ = fmt.Fprintf(h, "lib=%s\nmain=%s\nbin=%s\n", libDig, mainDig, binDig)                                      // | || [B.2.2] WR_RB   ||
    return hex.EncodeToString(h.Sum(nil)), nil                                                                       // | || [B.2.2] RET_RBC ||
}                                                                                                                    // | || [B.2.2] END_RBC ||
func t7ScaffoldCone(wsRoot, t7Dir string) (string, error) {                                                          // | || [B.2.2] FN_SFC  ||
    valDir := filepath.Join(t7Dir, "validator")                                                                      // | || [B.2.2] SF_VAL  ||
    scfDir := filepath.Join(valDir, "omniscaffold")                                                                  // | || [B.2.2] SF_DIR  ||
    rsExt := map[string]bool{".rs": true}                                                                            // | || [B.2.2] SF_RS   ||
    libDig, err := t7RustLibCone(wsRoot, t7Dir)                                                                      // | || [B.2.2] SF_LIB  ||
    if err != nil {                                                                                                  // | || [B.2.2] CHK_SL  ||
        return "", err                                                                                               // | || [B.2.2] RET_SL  ||
    }                                                                                                                // | || [B.2.2] END_SL  ||
    manDig, err := hashFileOpt(filepath.Join(scfDir, "Cargo.toml"), "raw")                                           // | || [B.2.2] SF_MAN  ||
    if err != nil {                                                                                                  // | || [B.2.2] CHK_SM  ||
        return "", err                                                                                               // | || [B.2.2] RET_SM  ||
    }                                                                                                                // | || [B.2.2] END_SM  ||
    regDig, err := hashFileOpt(filepath.Join(scfDir, "src", "registry.toml"), "raw")                                 // | || [B.2.2] SF_REG  ||
    if err != nil {                                                                                                  // | || [B.2.2] CHK_SR  ||
        return "", err                                                                                               // | || [B.2.2] RET_SR  ||
    }                                                                                                                // | || [B.2.2] END_SR  ||
    srcDig, err := hashDirFiltered(filepath.Join(scfDir, "src"), "semantic", rsExt, nil)                             // | || [B.2.2] SF_SRC  ||
    if err != nil {                                                                                                  // | || [B.2.2] CHK_SS  ||
        return "", err                                                                                               // | || [B.2.2] RET_SS  ||
    }                                                                                                                // | || [B.2.2] END_SS  ||
    tstDig, err := hashDirFiltered(filepath.Join(scfDir, "tests"), "semantic", rsExt, nil)                           // | || [B.2.2] SF_TST  ||
    if err != nil {                                                                                                  // | || [B.2.2] CHK_ST  ||
        return "", err                                                                                               // | || [B.2.2] RET_ST  ||
    }                                                                                                                // | || [B.2.2] END_ST  ||
    h := sha256.New()                                                                                                // | || [B.2.2] MK_SFH  ||
    _, _ = fmt.Fprintf(h, "lib=%s\nman=%s\nreg=%s\nsrc=%s\ntst=%s\n",                                                // | || [B.2.2] WR_SF1  ||
        libDig, manDig, regDig, srcDig, tstDig)                                                                      // | || [B.2.2] WR_SF2  ||
    return hex.EncodeToString(h.Sum(nil)), nil                                                                       // | || [B.2.2] RET_SF  ||
}                                                                                                                    // | || [B.2.2] END_SFC ||
func t7GoModuleCone(t7Dir, relMod string) (string, error) {                                                          // | || [B.2.2] FN_GMC  ||
    goDir := filepath.Join(t7Dir, filepath.FromSlash(relMod))                                                        // | || [B.2.2] GM_DIR  ||
    goExt := map[string]bool{".go": true}                                                                            // | || [B.2.2] GM_EXT  ||
    modDig, err := hashFileOpt(filepath.Join(goDir, "go.mod"), "raw")                                                // | || [B.2.2] GM_MOD  ||
    if err != nil {                                                                                                  // | || [B.2.2] CHK_GM  ||
        return "", err                                                                                               // | || [B.2.2] RET_GM  ||
    }                                                                                                                // | || [B.2.2] END_GM  ||
    datDig, err := hashDirFiltered(filepath.Join(goDir, "data"), "raw", nil, nil)                                    // | || [B.2.2] GM_DAT  ||
    if err != nil {                                                                                                  // | || [B.2.2] CHK_GD  ||
        return "", err                                                                                               // | || [B.2.2] RET_GD  ||
    }                                                                                                                // | || [B.2.2] END_GD  ||
    cmdDig, err := hashDirFiltered(filepath.Join(goDir, "cmd"), "semantic", goExt, nil)                              // | || [B.2.2] GM_CMD  ||
    if err != nil {                                                                                                  // | || [B.2.2] CHK_GC  ||
        return "", err                                                                                               // | || [B.2.2] RET_GC  ||
    }                                                                                                                // | || [B.2.2] END_GC  ||
    intDig, err := hashDirFiltered(filepath.Join(goDir, "internal"), "semantic", goExt, nil)                         // | || [B.2.2] GM_INT  ||
    if err != nil {                                                                                                  // | || [B.2.2] CHK_GI  ||
        return "", err                                                                                               // | || [B.2.2] RET_GI  ||
    }                                                                                                                // | || [B.2.2] END_GI  ||
    tstDig, err := hashDirFiltered(filepath.Join(goDir, "tests"), "semantic", goExt, nil)                            // | || [B.2.2] GM_TST  ||
    if err != nil {                                                                                                  // | || [B.2.2] CHK_GT  ||
        return "", err                                                                                               // | || [B.2.2] RET_GT  ||
    }                                                                                                                // | || [B.2.2] END_GT  ||
    h := sha256.New()                                                                                                // | || [B.2.2] MK_GMH  ||
    _, _ = fmt.Fprintf(h, "rel=%s\nmod=%s\ndat=%s\ncmd=%s\nint=%s\ntst=%s\n",                                        // | || [B.2.2] WR_GM1  ||
        relMod, modDig, datDig, cmdDig, intDig, tstDig)                                                              // | || [B.2.2] WR_GM2  ||
    return hex.EncodeToString(h.Sum(nil)), nil                                                                       // | || [B.2.2] RET_GMC ||
}                                                                                                                    // | || [B.2.2] END_GMC ||
func t7GoCone(t7Dir string) (string, error) {                                                                        // | || [B.2.2] FN_GOC  ||
    return t7GoModuleCone(t7Dir, "infra/omni")                                                                       // | || [B.2.2] RET_GOC ||
}                                                                                                                    // | || [B.2.2] END_GOC ||
// Track7TestRungDigest computes the exact SHA-256 input-cone digest for one Track 7 test rung.                      // | || [B.2.2] DOC_TRD ||
func Track7TestRungDigest(                                                                                           // | || [B.2.2] FN_TRD  ||
    wsRoot string, tracks map[string]workspace.TrackDir, label string,                                               // | || [B.2.2] TRD_ARG ||
) (string, error) {                                                                                                  // | || [B.2.2] TRD_RET ||
    td7, ok := tracks["t7"]                                                                                          // | || [B.2.2] GET_T7  ||
    if !ok {                                                                                                         // | || [B.2.2] CHK_T7  ||
        return "", errors.New("track t7 unavailable for rung digest")                                                // | || [B.2.2] ERR_T7  ||
    }                                                                                                                // | || [B.2.2] END_T7  ||
    crateDir := filepath.Join(td7.AbsPath, "validator", "omnicheck")                                                 // | || [B.2.2] CRT_PTH ||
    testsDir := filepath.Join(crateDir, "tests")                                                                     // | || [B.2.2] TST_PTH ||
    rsExt := map[string]bool{".rs": true}                                                                            // | || [B.2.2] RS_MAP  ||
    h := sha256.New()                                                                                                // | || [B.2.2] MK_TRH  ||
    _, _ = fmt.Fprintf(h, "baton_t7_v1|%s\n", label)                                                                 // | || [B.2.2] WR_THDR ||
    switch label {                                                                                                   // | || [B.2.2] SW_LBL  ||
    case "rust_lib":                                                                                                 // | || [B.2.2] C_RLIB  ||
        d, err := t7RustLibCone(wsRoot, td7.AbsPath)                                                                 // | || [B.2.2] D_RLIB  ||
        if err != nil {                                                                                              // | || [B.2.2] E_RLIB  ||
            return "", err                                                                                           // | || [B.2.2] R_RLIB  ||
        }                                                                                                            // | || [B.2.2] X_RLIB  ||
        _, _ = fmt.Fprintf(h, "lib=%s\n", d)                                                                         // | || [B.2.2] W_RLIB  ||
    case "rust_doc":                                                                                                 // | || [B.2.2] C_RDOC  ||
        libD, err := t7RustLibCone(wsRoot, td7.AbsPath)                                                              // | || [B.2.2] D_RD1   ||
        if err != nil {                                                                                              // | || [B.2.2] E_RD1   ||
            return "", err                                                                                           // | || [B.2.2] R_RD1   ||
        }                                                                                                            // | || [B.2.2] X_RD1   ||
        rawD, err := hashDirFiltered(filepath.Join(crateDir, "src"), "raw", rsExt, isRustBinRel)                     // | || [B.2.2] D_RD2   ||
        if err != nil {                                                                                              // | || [B.2.2] E_RD2   ||
            return "", err                                                                                           // | || [B.2.2] R_RD2   ||
        }                                                                                                            // | || [B.2.2] X_RD2   ||
        _, _ = fmt.Fprintf(h, "lib=%s\nraw_src=%s\n", libD, rawD)                                                    // | || [B.2.2] W_RDOC  ||
    case "rust_bins":                                                                                                // | || [B.2.2] C_RBIN  ||
        d, err := t7RustBinsCone(wsRoot, td7.AbsPath)                                                                // | || [B.2.2] D_RBIN  ||
        if err != nil {                                                                                              // | || [B.2.2] E_RBIN  ||
            return "", err                                                                                           // | || [B.2.2] R_RBIN  ||
        }                                                                                                            // | || [B.2.2] X_RBIN  ||
        _, _ = fmt.Fprintf(h, "bins=%s\n", d)                                                                        // | || [B.2.2] W_RBIN  ||
    case "rust_unit", "rust_functional", "rust_integrated":                                                          // | || [B.2.2] C_RTST  ||
        sub := strings.TrimPrefix(label, "rust_")                                                                    // | || [B.2.2] SUB_NM  ||
        libD, err := t7RustLibCone(wsRoot, td7.AbsPath)                                                              // | || [B.2.2] D_RT1   ||
        if err != nil {                                                                                              // | || [B.2.2] E_RT1   ||
            return "", err                                                                                           // | || [B.2.2] R_RT1   ||
        }                                                                                                            // | || [B.2.2] X_RT1   ||
        ldgDir := filepath.Join(td7.AbsPath, "validator", "ledger")                                                  // | || [B.2.2] D_RTLD  ||
        ldgD, err := hashDirFiltered(ldgDir, "raw", nil, nil)                                                        // | || [B.2.2] D_RTL   ||
        if err != nil {                                                                                              // | || [B.2.2] E_RTL   ||
            return "", err                                                                                           // | || [B.2.2] R_RTL   ||
        }                                                                                                            // | || [B.2.2] X_RTL   ||
        cmnD, err := hashDirFiltered(filepath.Join(testsDir, "common"), "semantic", rsExt, nil)                      // | || [B.2.2] D_RT2   ||
        if err != nil {                                                                                              // | || [B.2.2] E_RT2   ||
            return "", err                                                                                           // | || [B.2.2] R_RT2   ||
        }                                                                                                            // | || [B.2.2] X_RT2   ||
        subD, err := hashDirFiltered(filepath.Join(testsDir, sub), "semantic", rsExt, nil)                           // | || [B.2.2] D_RT3   ||
        if err != nil {                                                                                              // | || [B.2.2] E_RT3   ||
            return "", err                                                                                           // | || [B.2.2] R_RT3   ||
        }                                                                                                            // | || [B.2.2] X_RT3   ||
        _, _ = fmt.Fprintf(h, "lib=%s\nldg=%s\ncmn=%s\nsub=%s\n", libD, ldgD, cmnD, subD)                            // | || [B.2.2] W_RTST  ||
    case "rust_sys_fast":                                                                                            // | || [B.2.2] C_SYSF  ||
        binD, err := t7RustBinsCone(wsRoot, td7.AbsPath)                                                             // | || [B.2.2] D_SF1   ||
        if err != nil {                                                                                              // | || [B.2.2] E_SF1   ||
            return "", err                                                                                           // | || [B.2.2] R_SF1   ||
        }                                                                                                            // | || [B.2.2] X_SF1   ||
        crgD, err := hashDirFiltered(filepath.Join(wsRoot, ".cargo"), "raw", nil, nil)                               // | || [B.2.2] D_SFC   ||
        if err != nil {                                                                                              // | || [B.2.2] E_SFC   ||
            return "", err                                                                                           // | || [B.2.2] R_SFC   ||
        }                                                                                                            // | || [B.2.2] X_SFC   ||
        ldgDir := filepath.Join(td7.AbsPath, "validator", "ledger")                                                  // | || [B.2.2] D_SFLD  ||
        ldgD, err := hashDirFiltered(ldgDir, "raw", nil, nil)                                                        // | || [B.2.2] D_SFL   ||
        if err != nil {                                                                                              // | || [B.2.2] E_SFL   ||
            return "", err                                                                                           // | || [B.2.2] R_SFL   ||
        }                                                                                                            // | || [B.2.2] X_SFL   ||
        cmnD, err := hashDirFiltered(filepath.Join(testsDir, "common"), "semantic", rsExt, nil)                      // | || [B.2.2] D_SF2   ||
        if err != nil {                                                                                              // | || [B.2.2] E_SF2   ||
            return "", err                                                                                           // | || [B.2.2] R_SF2   ||
        }                                                                                                            // | || [B.2.2] X_SF2   ||
        skipAud := func(rel string) bool {                                                                           // | || [B.2.2] SK_AUD0 ||
            return rel == "auditors" || strings.HasPrefix(rel, "auditors/")                                          // | || [B.2.2] SK_AUD1 ||
        }                                                                                                            // | || [B.2.2] SK_AUDE ||
        sysD, err := hashDirFiltered(filepath.Join(testsDir, "system"), "semantic", rsExt, skipAud)                  // | || [B.2.2] D_SF3   ||
        if err != nil {                                                                                              // | || [B.2.2] E_SF3   ||
            return "", err                                                                                           // | || [B.2.2] R_SF3   ||
        }                                                                                                            // | || [B.2.2] X_SF3   ||
        _, _ = fmt.Fprintf(h, "bins=%s\ncrg=%s\nldg=%s\ncmn=%s\nsys=%s\n",                                           // | || [B.2.2] W_SF1   ||
            binD, crgD, ldgD, cmnD, sysD)                                                                            // | || [B.2.2] W_SF2   ||
    case "rust_sys_auditors":                                                                                        // | || [B.2.2] C_SYSA  ||
        binD, err := t7RustBinsCone(wsRoot, td7.AbsPath)                                                             // | || [B.2.2] D_SA1   ||
        if err != nil {                                                                                              // | || [B.2.2] E_SA1   ||
            return "", err                                                                                           // | || [B.2.2] R_SA1   ||
        }                                                                                                            // | || [B.2.2] X_SA1   ||
        cmnD, err := hashDirFiltered(filepath.Join(testsDir, "common"), "semantic", rsExt, nil)                      // | || [B.2.2] D_SA2   ||
        if err != nil {                                                                                              // | || [B.2.2] E_SA2   ||
            return "", err                                                                                           // | || [B.2.2] R_SA2   ||
        }                                                                                                            // | || [B.2.2] X_SA2   ||
        sysDir := filepath.Join(testsDir, "system")                                                                  // | || [B.2.2] SYA_DR  ||
        mnD, err := hashFileOpt(filepath.Join(sysDir, "main.rs"), "semantic")                                        // | || [B.2.2] D_SA3   ||
        if err != nil {                                                                                              // | || [B.2.2] E_SA3   ||
            return "", err                                                                                           // | || [B.2.2] R_SA3   ||
        }                                                                                                            // | || [B.2.2] X_SA3   ||
        audD, err := hashDirFiltered(filepath.Join(sysDir, "auditors"), "semantic", rsExt, nil)                      // | || [B.2.2] D_SA4   ||
        if err != nil {                                                                                              // | || [B.2.2] E_SA4   ||
            return "", err                                                                                           // | || [B.2.2] R_SA4   ||
        }                                                                                                            // | || [B.2.2] X_SA4   ||
        t7Raw, err := TrackInputDigest(wsRoot, "t7", td7, "raw", "")                                                 // | || [B.2.2] D_SA5   ||
        if err != nil {                                                                                              // | || [B.2.2] E_SA5   ||
            return "", err                                                                                           // | || [B.2.2] R_SA5   ||
        }                                                                                                            // | || [B.2.2] X_SA5   ||
        t0Raw := "absent"                                                                                            // | || [B.2.2] T0_DEF  ||
        if td0, hasT0 := tracks["t0"]; hasT0 {                                                                       // | || [B.2.2] HAS_T0  ||
            if d0, e0 := TrackInputDigest(wsRoot, "t0", td0, "raw", ""); e0 == nil {                                 // | || [B.2.2] D_SA6   ||
                t0Raw = d0                                                                                           // | || [B.2.2] SET_T0R ||
            }                                                                                                        // | || [B.2.2] END_D0  ||
        }                                                                                                            // | || [B.2.2] END_HT0 ||
        crgD, err := hashDirFiltered(filepath.Join(wsRoot, ".cargo"), "raw", nil, nil)                               // | || [B.2.2] D_SA7   ||
        if err != nil {                                                                                              // | || [B.2.2] E_SA7   ||
            return "", err                                                                                           // | || [B.2.2] R_SA7   ||
        }                                                                                                            // | || [B.2.2] X_SA7   ||
        rdmD, err := hashFileOpt(filepath.Join(wsRoot, "README.adoc"), "raw")                                        // | || [B.2.2] D_SA8   ||
        if err != nil {                                                                                              // | || [B.2.2] E_SA8   ||
            return "", err                                                                                           // | || [B.2.2] R_SA8   ||
        }                                                                                                            // | || [B.2.2] X_SA8   ||
        mkHubD, err := hashFileOpt(filepath.Join(wsRoot, "Makefile"), "raw")                                         // | || [B.2.2] D_SA9   ||
        if err != nil {                                                                                              // | || [B.2.2] E_SA9   ||
            return "", err                                                                                           // | || [B.2.2] R_SA9   ||
        }                                                                                                            // | || [B.2.2] X_SA9   ||
        mkRootD, err := hashFileOpt(filepath.Join(wsRoot, "..", "Makefile"), "raw")                                  // | || [B.2.2] D_SA10  ||
        if err != nil {                                                                                              // | || [B.2.2] E_SA10  ||
            return "", err                                                                                           // | || [B.2.2] R_SA10  ||
        }                                                                                                            // | || [B.2.2] X_SA10  ||
        _, _ = fmt.Fprintf(h,                                                                                        // | || [B.2.2] W_SA1   ||
            "bins=%s\ncmn=%s\nmn=%s\naud=%s\nt7=%s\nt0=%s\ncrg=%s\nrdm=%s\nmk=%s\nrmk=%s\n",                         // | || [B.2.2] W_SA1B  ||
            binD, cmnD, mnD, audD, t7Raw, t0Raw, crgD, rdmD, mkHubD, mkRootD)                                        // | || [B.2.2] W_SA2   ||
    case "rust_scaffold":                                                                                            // | || [B.2.2] C_SCF   ||
        sfD, err := t7ScaffoldCone(wsRoot, td7.AbsPath)                                                              // | || [B.2.2] D_SCF   ||
        if err != nil {                                                                                              // | || [B.2.2] E_SCF   ||
            return "", err                                                                                           // | || [B.2.2] R_SCF   ||
        }                                                                                                            // | || [B.2.2] X_SCF   ||
        _, _ = fmt.Fprintf(h, "scaffold=%s\n", sfD)                                                                  // | || [B.2.2] W_SCF   ||
    case "go_vet", "go_race":                                                                                        // | || [B.2.2] C_GO    ||
        goD, err := t7GoCone(td7.AbsPath)                                                                            // | || [B.2.2] D_GO    ||
        if err != nil {                                                                                              // | || [B.2.2] E_GO    ||
            return "", err                                                                                           // | || [B.2.2] R_GO    ||
        }                                                                                                            // | || [B.2.2] X_GO    ||
        _, _ = fmt.Fprintf(h, "go=%s\n", goD)                                                                        // | || [B.2.2] W_GO    ||
    case "go_links_race":                                                                                            // | || [B.2.2] C_GLK   ||
        glD, err := t7GoModuleCone(td7.AbsPath, "infra/links")                                                       // | || [B.2.2] D_GLK   ||
        if err != nil {                                                                                              // | || [B.2.2] E_GLK   ||
            return "", err                                                                                           // | || [B.2.2] R_GLK   ||
        }                                                                                                            // | || [B.2.2] X_GLK   ||
        _, _ = fmt.Fprintf(h, "links=%s\n", glD)                                                                     // | || [B.2.2] W_GLK   ||
    case "go_bridge_race":                                                                                           // | || [B.2.2] C_GBR   ||
        gbD, err := t7GoModuleCone(td7.AbsPath, "infra/bridge")                                                      // | || [B.2.2] D_GBR   ||
        if err != nil {                                                                                              // | || [B.2.2] E_GBR   ||
            return "", err                                                                                           // | || [B.2.2] R_GBR   ||
        }                                                                                                            // | || [B.2.2] X_GBR   ||
        _, _ = fmt.Fprintf(h, "bridge=%s\n", gbD)                                                                    // | || [B.2.2] W_GBR   ||
    case "go_pdf_race":                                                                                              // | || [B.2.2] C_GPDF  ||
        gpD, err := t7GoModuleCone(td7.AbsPath, "publishing/pdf_pipeline")                                           // | || [B.2.2] D_GPDF  ||
        if err != nil {                                                                                              // | || [B.2.2] E_GPDF  ||
            return "", err                                                                                           // | || [B.2.2] R_GPDF  ||
        }                                                                                                            // | || [B.2.2] X_GPDF  ||
        _, _ = fmt.Fprintf(h, "pdf=%s\n", gpD)                                                                       // | || [B.2.2] W_GPDF  ||
    default:                                                                                                         // | || [B.2.2] C_DEF   ||
        return "", fmt.Errorf("unknown Track 7 test rung %q", label)                                                 // | || [B.2.2] ERR_DEF ||
    }                                                                                                                // | || [B.2.2] END_SW  ||
    return hex.EncodeToString(h.Sum(nil)), nil                                                                       // | || [B.2.2] RET_TRD ||
}                                                                                                                    // | || [B.2.2] END_TRD ||
// Track7LintRungDigest computes the exact SHA-256 input-cone digest for one Track 7 lint rung.                      // | || [B.2.2] DOC_TLD ||
func Track7LintRungDigest(                                                                                           // | || [B.2.2] FN_TLD  ||
    wsRoot string, td7 workspace.TrackDir, label, toolBin string,                                                    // | || [B.2.2] TLD_ARG ||
) (string, error) {                                                                                                  // | || [B.2.2] TLD_RET ||
    if label == "go_vet" {                                                                                           // | || [B.2.2] IF_GV   ||
        return Track7TestRungDigest(wsRoot, map[string]workspace.TrackDir{"t7": td7}, "go_vet")                      // | || [B.2.2] SHR_GV  ||
    }                                                                                                                // | || [B.2.2] END_GV  ||
    h := sha256.New()                                                                                                // | || [B.2.2] MK_TLH  ||
    _, _ = fmt.Fprintf(h, "baton_t7_lint_v1|%s\n", label)                                                            // | || [B.2.2] WR_LHDR ||
    switch label {                                                                                                   // | || [B.2.2] SW_LLBL ||
    case "rust_clippy":                                                                                              // | || [B.2.2] C_CLP   ||
        binD, err := t7RustBinsCone(wsRoot, td7.AbsPath)                                                             // | || [B.2.2] D_CL1   ||
        if err != nil {                                                                                              // | || [B.2.2] E_CL1   ||
            return "", err                                                                                           // | || [B.2.2] R_CL1   ||
        }                                                                                                            // | || [B.2.2] X_CL1   ||
        rsExt := map[string]bool{".rs": true}                                                                        // | || [B.2.2] RS_CLP  ||
        tDir := filepath.Join(td7.AbsPath, "validator", "omnicheck", "tests")                                        // | || [B.2.2] T_DIR   ||
        tstD, err := hashDirFiltered(tDir, "semantic", rsExt, nil)                                                   // | || [B.2.2] D_CL2   ||
        if err != nil {                                                                                              // | || [B.2.2] E_CL2   ||
            return "", err                                                                                           // | || [B.2.2] R_CL2   ||
        }                                                                                                            // | || [B.2.2] X_CL2   ||
        _, _ = fmt.Fprintf(h, "bins=%s\ntests=%s\n", binD, tstD)                                                     // | || [B.2.2] W_CLP   ||
    case "rust_scaffold_clippy":                                                                                     // | || [B.2.2] C_SCLP  ||
        sfD, err := t7ScaffoldCone(wsRoot, td7.AbsPath)                                                              // | || [B.2.2] D_SCL   ||
        if err != nil {                                                                                              // | || [B.2.2] E_SCL   ||
            return "", err                                                                                           // | || [B.2.2] R_SCL   ||
        }                                                                                                            // | || [B.2.2] X_SCL   ||
        _, _ = fmt.Fprintf(h, "scaffold=%s\n", sfD)                                                                  // | || [B.2.2] W_SCLP  ||
    case "self_audit":                                                                                               // | || [B.2.2] C_SA    ||
        binD, err := t7RustBinsCone(wsRoot, td7.AbsPath)                                                             // | || [B.2.2] D_SL1   ||
        if err != nil {                                                                                              // | || [B.2.2] E_SL1   ||
            return "", err                                                                                           // | || [B.2.2] R_SL1   ||
        }                                                                                                            // | || [B.2.2] X_SL1   ||
        if toolBin != "" {                                                                                           // | || [B.2.2] HAS_TB  ||
            if bDig, bErr := RawFileDigest(toolBin); bErr == nil {                                                   // | || [B.2.2] ST_TB   ||
                _, _ = fmt.Fprintf(h, "tool=%s\n", bDig)                                                             // | || [B.2.2] WR_TB   ||
            }                                                                                                        // | || [B.2.2] END_STB ||
        }                                                                                                            // | || [B.2.2] END_TB  ||
        _, _ = fmt.Fprintf(h, "bins=%s\n", binD)                                                                     // | || [B.2.2] W_SA    ||
    case "scaffold_self_audit":                                                                                      // | || [B.2.2] C_SSA   ||
        sfD, err := t7ScaffoldCone(wsRoot, td7.AbsPath)                                                              // | || [B.2.2] D_SSA   ||
        if err != nil {                                                                                              // | || [B.2.2] E_SSA   ||
            return "", err                                                                                           // | || [B.2.2] R_SSA   ||
        }                                                                                                            // | || [B.2.2] X_SSA   ||
        if toolBin != "" {                                                                                           // | || [B.2.2] HAS_STB ||
            if bDig, bErr := RawFileDigest(toolBin); bErr == nil {                                                   // | || [B.2.2] ST_STB  ||
                _, _ = fmt.Fprintf(h, "tool=%s\n", bDig)                                                             // | || [B.2.2] WR_STB  ||
            }                                                                                                        // | || [B.2.2] END_SSB ||
        }                                                                                                            // | || [B.2.2] END_STB ||
        _, _ = fmt.Fprintf(h, "scaffold=%s\n", sfD)                                                                  // | || [B.2.2] W_SSA   ||
    default:                                                                                                         // | || [B.2.2] C_LDEF  ||
        return "", fmt.Errorf("unknown Track 7 lint rung %q", label)                                                 // | || [B.2.2] ERR_LDF ||
    }                                                                                                                // | || [B.2.2] END_LSW ||
    return hex.EncodeToString(h.Sum(nil)), nil                                                                       // | || [B.2.2] RET_TLD ||
}                                                                                                                    // | || [B.2.2] END_TLD ||
// Track7ModuleSlices returns 6 isolated top-level Track 7 Rust and Go module slice batons.                          // | || [B.2.2] DOC_TMS ||
func Track7ModuleSlices(                                                                                             // | || [B.2.2] FN_TMS  ||
    wsRoot string, tracks map[string]workspace.TrackDir,                                                             // | || [B.2.2] TMS_ARG ||
) ([]Track7ModuleSliceSpec, error) {                                                                                 // | || [B.2.2] TMS_RET ||
    td7, ok := tracks["t7"]                                                                                          // | || [B.2.2] TMS_T7  ||
    if !ok {                                                                                                         // | || [B.2.2] TMS_NT7 ||
        return nil, errors.New("track t7 unavailable for module slices")                                             // | || [B.2.2] TMS_ER7 ||
    }                                                                                                                // | || [B.2.2] TMS_E7E ||
    ocD, err := t7RustBinsCone(wsRoot, td7.AbsPath)                                                                  // | || [B.2.2] MS_OC   ||
    if err != nil {                                                                                                  // | || [B.2.2] MS_EOC  ||
        return nil, err                                                                                              // | || [B.2.2] MS_ROC  ||
    }                                                                                                                // | || [B.2.2] MS_XOC  ||
    sfD, err := t7ScaffoldCone(wsRoot, td7.AbsPath)                                                                  // | || [B.2.2] MS_SF   ||
    if err != nil {                                                                                                  // | || [B.2.2] MS_ESF  ||
        return nil, err                                                                                              // | || [B.2.2] MS_RSF  ||
    }                                                                                                                // | || [B.2.2] MS_XSF  ||
    lkD, err := t7GoModuleCone(td7.AbsPath, "infra/links")                                                           // | || [B.2.2] MS_LK   ||
    if err != nil {                                                                                                  // | || [B.2.2] MS_ELK  ||
        return nil, err                                                                                              // | || [B.2.2] MS_RLK  ||
    }                                                                                                                // | || [B.2.2] MS_XLK  ||
    brD, err := t7GoModuleCone(td7.AbsPath, "infra/bridge")                                                          // | || [B.2.2] MS_BR   ||
    if err != nil {                                                                                                  // | || [B.2.2] MS_EBR  ||
        return nil, err                                                                                              // | || [B.2.2] MS_RBR  ||
    }                                                                                                                // | || [B.2.2] MS_XBR  ||
    pdD, err := t7GoModuleCone(td7.AbsPath, "publishing/pdf_pipeline")                                               // | || [B.2.2] MS_PD   ||
    if err != nil {                                                                                                  // | || [B.2.2] MS_EPD  ||
        return nil, err                                                                                              // | || [B.2.2] MS_RPD  ||
    }                                                                                                                // | || [B.2.2] MS_XPD  ||
    omD, err := t7GoModuleCone(td7.AbsPath, "infra/omni")                                                            // | || [B.2.2] MS_OM   ||
    if err != nil {                                                                                                  // | || [B.2.2] MS_EOM  ||
        return nil, err                                                                                              // | || [B.2.2] MS_ROM  ||
    }                                                                                                                // | || [B.2.2] MS_XOM  ||
    mk := func(lbl, rel, dig string) Track7ModuleSliceSpec {                                                         // | || [B.2.2] MS_MK   ||
        return Track7ModuleSliceSpec{                                                                                // | || [B.2.2] MS_MK0  ||
            Label: lbl, Key: "t7:slice:" + lbl, RelDir: rel, Rail: "semantic", Digest: dig,                          // | || [B.2.2] MS_MK1  ||
        }                                                                                                            // | || [B.2.2] MS_MKE  ||
    }                                                                                                                // | || [B.2.2] END_MMK ||
    return []Track7ModuleSliceSpec{                                                                                  // | || [B.2.2] MS_OUT  ||
        mk("omnicheck", "validator/omnicheck", ocD),                                                                 // | || [B.2.2] MS_01   ||
        mk("omniscaffold", "validator/omniscaffold", sfD),                                                           // | || [B.2.2] MS_02   ||
        mk("links", "infra/links", lkD),                                                                             // | || [B.2.2] MS_03   ||
        mk("bridge", "infra/bridge", brD),                                                                           // | || [B.2.2] MS_04   ||
        mk("pdf_pipeline", "publishing/pdf_pipeline", pdD),                                                          // | || [B.2.2] MS_05   ||
        mk("omni", "infra/omni", omD),                                                                               // | || [B.2.2] MS_06   ||
    }, nil                                                                                                           // | || [B.2.2] END_MS  ||
}                                                                                                                    // | || [B.2.2] TMS_FIN ||
func t7CombineDigests(tag string, parts ...string) string {                                                          // | || [B.2.2] FN_CMB  ||
    h := sha256.New()                                                                                                // | || [B.2.2] CMB_SHA ||
    _, _ = fmt.Fprintf(h, "t7_slice_v1|%s\n", tag)                                                                   // | || [B.2.2] CMB_TAG ||
    for _, p := range parts {                                                                                        // | || [B.2.2] CMB_LP  ||
        _, _ = fmt.Fprintf(h, "%s\n", p)                                                                             // | || [B.2.2] CMB_WR  ||
    }                                                                                                                // | || [B.2.2] CMB_LPE ||
    return hex.EncodeToString(h.Sum(nil))                                                                            // | || [B.2.2] CMB_RET ||
}                                                                                                                    // | || [B.2.2] END_CMB ||
// Track7RungSlices computes 9 downward-DAG domain slices for sliceable Track 7 Rust test rungs.                     // | || [B.2.2] DOC_TRS ||
func Track7RungSlices(                                                                                               // | || [B.2.2] FN_TRS  ||
    wsRoot string, tracks map[string]workspace.TrackDir, rungLabel string,                                           // | || [B.2.2] TRS_ARG ||
) ([]Track7TestSliceSpec, error) {                                                                                   // | || [B.2.2] TRS_RET ||
    if rungLabel != "rust_lib" && rungLabel != "rust_unit" &&                                                        // | || [B.2.2] TRS_CK0 ||
        rungLabel != "rust_functional" && rungLabel != "rust_integrated" {                                           // | || [B.2.2] TRS_CK1 ||
        return nil, nil                                                                                              // | || [B.2.2] TRS_NIL ||
    }                                                                                                                // | || [B.2.2] TRS_CKE ||
    td7, ok := tracks["t7"]                                                                                          // | || [B.2.2] TRS_T7  ||
    if !ok {                                                                                                         // | || [B.2.2] TRS_NT7 ||
        return nil, errors.New("track t7 unavailable for rung slices")                                               // | || [B.2.2] TRS_ER7 ||
    }                                                                                                                // | || [B.2.2] TRS_E7E ||
    valDir := filepath.Join(td7.AbsPath, "validator")                                                                // | || [B.2.2] TRS_VAL ||
    crateDir := filepath.Join(valDir, "omnicheck")                                                                   // | || [B.2.2] TRS_CRT ||
    srcDir := filepath.Join(crateDir, "src")                                                                         // | || [B.2.2] TRS_SRC ||
    testsDir := filepath.Join(crateDir, "tests")                                                                     // | || [B.2.2] TRS_TST ||
    rsExt := map[string]bool{".rs": true}                                                                            // | || [B.2.2] TRS_RS  ||
    var firstErr error                                                                                               // | || [B.2.2] TRS_ERR ||
    hf := func(p, rail string) string {                                                                              // | || [B.2.2] TRS_HF  ||
        if firstErr != nil {                                                                                         // | || [B.2.2] HF_E0   ||
            return ""                                                                                                // | || [B.2.2] HF_E1   ||
        }                                                                                                            // | || [B.2.2] HF_EE   ||
        d, err := hashFileOpt(p, rail)                                                                               // | || [B.2.2] HF_DO   ||
        if err != nil {                                                                                              // | || [B.2.2] HF_CK   ||
            firstErr = err                                                                                           // | || [B.2.2] HF_SET  ||
        }                                                                                                            // | || [B.2.2] HF_CKE  ||
        return d                                                                                                     // | || [B.2.2] HF_RET  ||
    }                                                                                                                // | || [B.2.2] END_HF  ||
    hd := func(dir, rail string, exts map[string]bool, skip func(string) bool) string {                              // | || [B.2.2] TRS_HD  ||
        if firstErr != nil {                                                                                         // | || [B.2.2] HD_E0   ||
            return ""                                                                                                // | || [B.2.2] HD_E1   ||
        }                                                                                                            // | || [B.2.2] HD_EE   ||
        d, err := hashDirFiltered(dir, rail, exts, skip)                                                             // | || [B.2.2] HD_DO   ||
        if err != nil {                                                                                              // | || [B.2.2] HD_CK   ||
            firstErr = err                                                                                           // | || [B.2.2] HD_SET  ||
        }                                                                                                            // | || [B.2.2] HD_CKE  ||
        return d                                                                                                     // | || [B.2.2] HD_RET  ||
    }                                                                                                                // | || [B.2.2] END_HD  ||
    cfgBase := t7CombineDigests("cfg_base",                                                                          // | || [B.2.2] C_BASE0 ||
        hf(filepath.Join(wsRoot, ".cargo", "config.toml"), "raw"),                                                   // | || [B.2.2] C_BASE1 ||
        hf(filepath.Join(crateDir, "Cargo.toml"), "raw"),                                                            // | || [B.2.2] C_BASE2 ||
        hf(filepath.Join(crateDir, "build.rs"), "semantic"),                                                         // | || [B.2.2] C_BASE3 ||
        hf(filepath.Join(srcDir, "registry.toml"), "raw"))                                                           // | || [B.2.2] C_BASE4 ||
    cError := t7CombineDigests("error", cfgBase,                                                                     // | || [B.2.2] C_ERR0  ||
        hd(filepath.Join(srcDir, "error"), "semantic", rsExt, nil))                                                  // | || [B.2.2] C_ERR   ||
    cCommonCore := t7CombineDigests("common_core", cError,                                                           // | || [B.2.2] C_CC0   ||
        hd(filepath.Join(srcDir, "common"), "semantic", rsExt, nil),                                                 // | || [B.2.2] C_CC1   ||
        hf(filepath.Join(srcDir, "core.rs"), "semantic"))                                                            // | || [B.2.2] C_CC2   ||
    cRules := t7CombineDigests("rules", cCommonCore,                                                                 // | || [B.2.2] C_RUL0  ||
        hd(filepath.Join(srcDir, "rules"), "semantic", rsExt, nil),                                                  // | || [B.2.2] C_RUL1  ||
        hd(filepath.Join(valDir, "rules"), "raw", nil, nil))                                                         // | || [B.2.2] C_RUL2  ||
    cScripture := t7CombineDigests("scripture", cRules,                                                              // | || [B.2.2] C_SCR0  ||
        hd(filepath.Join(srcDir, "scripture"), "semantic", rsExt, nil))                                              // | || [B.2.2] C_SCR1  ||
    cFmt := t7CombineDigests("fmt", cRules,                                                                          // | || [B.2.2] C_FMT0  ||
        hd(filepath.Join(srcDir, "fmt"), "semantic", rsExt, nil),                                                    // | || [B.2.2] C_FMT1  ||
        hd(filepath.Join(valDir, "templates"), "raw", nil, nil))                                                     // | || [B.2.2] C_FMT2  ||
    audDir := filepath.Join(srcDir, "auditors")                                                                      // | || [B.2.2] AUD_DR  ||
    cFramework := t7CombineDigests("framework", cScripture,                                                          // | || [B.2.2] C_FW0   ||
        hd(filepath.Join(audDir, "framework"), "semantic", rsExt, nil))                                              // | || [B.2.2] C_FW1   ||
    cLanguages := t7CombineDigests("languages", cFramework, cFmt,                                                    // | || [B.2.2] C_LG0   ||
        hd(filepath.Join(audDir, "languages"), "semantic", rsExt, nil),                                              // | || [B.2.2] C_LG1   ||
        hf(filepath.Join(audDir, "mod.rs"), "semantic"))                                                             // | || [B.2.2] C_LG2   ||
    cTrack := t7CombineDigests("track", cLanguages,                                                                  // | || [B.2.2] C_TRK0  ||
        hd(filepath.Join(audDir, "track"), "semantic", rsExt, nil))                                                  // | || [B.2.2] C_TRK1  ||
    cCli := t7CombineDigests("cli", cTrack,                                                                          // | || [B.2.2] C_CLI0  ||
        hd(filepath.Join(srcDir, "cli"), "semantic", rsExt, nil))                                                    // | || [B.2.2] C_CLI1  ||
    cLib := t7CombineDigests("lib", cCli, hf(filepath.Join(srcDir, "lib.rs"), "semantic"))                           // | || [B.2.2] C_LIB   ||
    mk := func(lbl, dig string, flts ...string) Track7TestSliceSpec {                                                // | || [B.2.2] FN_MKS  ||
        return Track7TestSliceSpec{                                                                                  // | || [B.2.2] MKS_0   ||
            Label: lbl, Key: "t7:slice:" + rungLabel + ":" + lbl,                                                    // | || [B.2.2] MKS_1   ||
            Rail: "semantic", Digest: dig, Filters: flts,                                                            // | || [B.2.2] MKS_2   ||
        }                                                                                                            // | || [B.2.2] MKS_E   ||
    }                                                                                                                // | || [B.2.2] END_MKS ||
    if rungLabel == "rust_lib" {                                                                                     // | || [B.2.2] IF_RLB  ||
        if firstErr != nil {                                                                                         // | || [B.2.2] CHK_RE  ||
            return nil, firstErr                                                                                     // | || [B.2.2] RET_RE  ||
        }                                                                                                            // | || [B.2.2] END_RE  ||
        return []Track7TestSliceSpec{                                                                                // | || [B.2.2] RLB_SL  ||
            mk("error", cError, "error::"),                                                                          // | || [B.2.2] S_L1    ||
            mk("common_core", cCommonCore, "common::", "core::"),                                                    // | || [B.2.2] S_L2    ||
            mk("rules", cRules, "rules::"),                                                                          // | || [B.2.2] S_L3    ||
            mk("scripture", cScripture, "scripture::"),                                                              // | || [B.2.2] S_L4    ||
            mk("fmt", cFmt, "fmt::"),                                                                                // | || [B.2.2] S_L5    ||
            mk("framework", cFramework, "auditors::framework::"),                                                    // | || [B.2.2] S_L6    ||
            mk("languages", cLanguages, "auditors::languages::"),                                                    // | || [B.2.2] S_L7    ||
            mk("track", cTrack, "auditors::track::", "auditors::tests::"),                                           // | || [B.2.2] S_L8    ||
            mk("cli_lib", cLib, "cli::", "tests::test_lib_"),                                                        // | || [B.2.2] S_L9    ||
        }, nil                                                                                                       // | || [B.2.2] END_RLB ||
    }                                                                                                                // | || [B.2.2] END_ILB ||
    tier := strings.TrimPrefix(rungLabel, "rust_")                                                                   // | || [B.2.2] TIER_NM ||
    tierDir := filepath.Join(testsDir, tier)                                                                         // | || [B.2.2] TIER_DR ||
    cmnFilter, runFilter := "common_unit::", "test_unit_runner_"                                                     // | || [B.2.2] FLT_DEF ||
    if tier == "functional" {                                                                                        // | || [B.2.2] IF_FNC  ||
        cmnFilter, runFilter = "common_func::", "test_func_runner_"                                                  // | || [B.2.2] FLT_FNC ||
    } else if tier == "integrated" {                                                                                 // | || [B.2.2] IF_INT  ||
        cmnFilter, runFilter = "common_int::", "test_int_runner_"                                                    // | || [B.2.2] FLT_INT ||
    }                                                                                                                // | || [B.2.2] END_FLT ||
    tCommon := hd(filepath.Join(testsDir, "common"), "semantic", rsExt, nil)                                         // | || [B.2.2] T_CMN   ||
    tLedger := hd(filepath.Join(valDir, "ledger"), "raw", nil, nil)                                                  // | || [B.2.2] T_LDG   ||
    tDom := func(name string) string {                                                                               // | || [B.2.2] FN_TDOM ||
        return hd(filepath.Join(tierDir, name), "semantic", rsExt, nil)                                              // | || [B.2.2] DO_TDOM ||
    }                                                                                                                // | || [B.2.2] END_TD  ||
    tRunner := hd(tierDir, "semantic", rsExt, nil)                                                                   // | || [B.2.2] T_RUN   ||
    if firstErr != nil {                                                                                             // | || [B.2.2] CHK_TE  ||
        return nil, firstErr                                                                                         // | || [B.2.2] RET_TE  ||
    }                                                                                                                // | || [B.2.2] END_TE  ||
    return []Track7TestSliceSpec{                                                                                    // | || [B.2.2] TRT_SL  ||
        mk("error", t7CombineDigests(tier+":error",                                                                  // | || [B.2.2] S_T1A   ||
            cError, tCommon, tDom("error")), "error::"),                                                             // | || [B.2.2] S_T1    ||
        mk("common", t7CombineDigests(tier+":common",                                                                // | || [B.2.2] S_T2A   ||
            cCommonCore, tCommon, tDom("common")), cmnFilter),                                                       // | || [B.2.2] S_T2    ||
        mk("core", t7CombineDigests(tier+":core",                                                                    // | || [B.2.2] S_T3A   ||
            cCommonCore, tCommon, tDom("core")), "core::"),                                                          // | || [B.2.2] S_T3    ||
        mk("rules", t7CombineDigests(tier+":rules",                                                                  // | || [B.2.2] S_T4A   ||
            cRules, tCommon, tDom("rules")), "rules::"),                                                             // | || [B.2.2] S_T4    ||
        mk("scripture", t7CombineDigests(tier+":scripture",                                                          // | || [B.2.2] S_T5A   ||
            cScripture, tLedger, tCommon, tDom("scripture")), "scripture::"),                                        // | || [B.2.2] S_T5B   ||
        mk("fmt", t7CombineDigests(tier+":fmt",                                                                      // | || [B.2.2] S_T6A   ||
            cFmt, tCommon, tDom("fmt")), "fmt::"),                                                                   // | || [B.2.2] S_T6    ||
        mk("auditors", t7CombineDigests(tier+":auditors",                                                            // | || [B.2.2] S_T7A   ||
            cTrack, tCommon, tDom("auditors")), "auditors::"),                                                       // | || [B.2.2] S_T7    ||
        mk("cli", t7CombineDigests(tier+":cli",                                                                      // | || [B.2.2] S_T8A   ||
            cLib, tLedger, tCommon, tDom("cli")), "cli::"),                                                          // | || [B.2.2] S_T8    ||
        mk("runner", t7CombineDigests(tier+":runner",                                                                // | || [B.2.2] S_T9A   ||
            cLib, tLedger, tCommon, tRunner), runFilter),                                                            // | || [B.2.2] S_T9    ||
    }, nil                                                                                                           // | || [B.2.2] END_TRS ||
}                                                                                                                    // | || [B.2.2] TRS_FIN ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: <Triangle> Out-of-Source Baton Ledger Persistence & Freshness Guard | Z=0 LEDGER ]---------------------+ || [B.3] LEDGER    ||
// || | DOC: WHAT - Loads, checks, increments reuse counters, mints & atomically writes `target/test_batons/ledger.toml`| || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps earned verification receipts strictly out-of-source and enforces anti-stale freshness bounds. | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Parses deterministic TOML sections with mutex protection and atomic temp-file rename on `Save()`.   | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Freshness Ceiling Resolver, TOML Ledger Codec & Atomic Persistence ]------------------------------- | || [B.3.1] CODEC   ||
// ResolveMaxBatonReuses returns OMNI_BATON_MAX_REUSES clamped to [1..64], defaulting to 12.                         // | || [B.3.1] DOC_RMR ||
func ResolveMaxBatonReuses() int {                                                                                   // | || [B.3.1] FN_RMR  ||
    raw, ok := workspace.LookupConfigEnv("OMNI_BATON_MAX_REUSES")                                                    // | || [B.3.1] GET_ENV ||
    if !ok || raw == "" {                                                                                            // | || [B.3.1] IF_EMP  ||
        return DefaultMaxBatonReuses                                                                                 // | || [B.3.1] RET_DEF ||
    }                                                                                                                // | || [B.3.1] END_EMP ||
    v, err := strconv.Atoi(raw)                                                                                      // | || [B.3.1] DO_ATOI ||
    if err != nil || v < 1 || v > MaxBatonReusesCeiling {                                                            // | || [B.3.1] CHK_RNG ||
        return DefaultMaxBatonReuses                                                                                 // | || [B.3.1] RET_BAD ||
    }                                                                                                                // | || [B.3.1] END_RNG ||
    return v                                                                                                         // | || [B.3.1] RET_VAL ||
}                                                                                                                    // | || [B.3.1] END_RMR ||
// BatonLedgerPath returns <wsRoot>/target/test_batons/ledger.toml.                                                  // | || [B.3.1] DOC_BLP ||
func BatonLedgerPath(wsRoot string) string {                                                                         // | || [B.3.1] FN_BLP  ||
    return filepath.Join(wsRoot, "target", filepath.FromSlash(BatonLedgerRelPath))                                   // | || [B.3.1] RET_BLP ||
}                                                                                                                    // | || [B.3.1] END_BLP ||
func unquoteLedgerStr(s string) string {                                                                             // | || [B.3.1] FN_UNQ  ||
    t := strings.TrimSpace(s)                                                                                        // | || [B.3.1] TRM_T   ||
    if u, err := strconv.Unquote(t); err == nil {                                                                    // | || [B.3.1] DO_UNQ  ||
        return u                                                                                                     // | || [B.3.1] RET_UNQ ||
    }                                                                                                                // | || [B.3.1] END_UNQ ||
    return strings.Trim(t, "\"")                                                                                     // | || [B.3.1] RET_FB  ||
}                                                                                                                    // | || [B.3.1] END_UNQ ||
func parseLedgerTOML(raw []byte, defaultMax int) map[string]BatonEntry {                                             // | || [B.3.1] FN_PRS  ||
    entries := make(map[string]BatonEntry)                                                                           // | || [B.3.1] MK_ENT  ||
    var cur BatonEntry                                                                                               // | || [B.3.1] CUR_ENT ||
    inSection := false                                                                                               // | || [B.3.1] IN_SEC  ||
    commit := func() {                                                                                               // | || [B.3.1] FN_CMT  ||
        if inSection && cur.Key != "" && len(cur.Digest) == 64 {                                                     // | || [B.3.1] CHK_CMT ||
            if cur.MaxReuses < 1 {                                                                                   // | || [B.3.1] FIX_MAX ||
                cur.MaxReuses = defaultMax                                                                           // | || [B.3.1] SET_MAX ||
            }                                                                                                        // | || [B.3.1] END_MAX ||
            entries[cur.Key] = cur                                                                                   // | || [B.3.1] PUT_ENT ||
        }                                                                                                            // | || [B.3.1] END_CMT ||
    }                                                                                                                // | || [B.3.1] END_FNC ||
    for _, line := range strings.Split(string(raw), "\n") {                                                          // | || [B.3.1] LP_TOML ||
        t := strings.TrimSpace(line)                                                                                 // | || [B.3.1] TRM_L   ||
        if t == "" || strings.HasPrefix(t, "#") {                                                                    // | || [B.3.1] SKP_CMT ||
            continue                                                                                                 // | || [B.3.1] CNT_CMT ||
        }                                                                                                            // | || [B.3.1] END_CMT ||
        if strings.HasPrefix(t, "[baton.") && strings.HasSuffix(t, "]") {                                            // | || [B.3.1] SEC_HDR ||
            commit()                                                                                                 // | || [B.3.1] DO_CMT  ||
            inner := strings.TrimSuffix(strings.TrimPrefix(t, "[baton."), "]")                                       // | || [B.3.1] GET_KEY ||
            cur = BatonEntry{Key: unquoteLedgerStr(inner), MaxReuses: defaultMax}                                    // | || [B.3.1] NEW_CUR ||
            inSection = true                                                                                         // | || [B.3.1] SET_INS ||
            continue                                                                                                 // | || [B.3.1] CNT_HDR ||
        }                                                                                                            // | || [B.3.1] END_HDR ||
        if !inSection {                                                                                              // | || [B.3.1] CHK_INS ||
            continue                                                                                                 // | || [B.3.1] CNT_INS ||
        }                                                                                                            // | || [B.3.1] END_INS ||
        eq := strings.IndexByte(t, '=')                                                                              // | || [B.3.1] IDX_EQ  ||
        if eq <= 0 {                                                                                                 // | || [B.3.1] CHK_EQ  ||
            continue                                                                                                 // | || [B.3.1] CNT_EQ  ||
        }                                                                                                            // | || [B.3.1] END_EQ  ||
        k := strings.TrimSpace(t[:eq])                                                                               // | || [B.3.1] GET_K   ||
        v := strings.TrimSpace(t[eq+1:])                                                                             // | || [B.3.1] GET_V   ||
        switch k {                                                                                                   // | || [B.3.1] SW_K    ||
        case "digest":                                                                                               // | || [B.3.1] K_DIG   ||
            cur.Digest = unquoteLedgerStr(v)                                                                         // | || [B.3.1] S_DIG   ||
        case "kind":                                                                                                 // | || [B.3.1] K_KND   ||
            cur.Kind = unquoteLedgerStr(v)                                                                           // | || [B.3.1] S_KND   ||
        case "reuses":                                                                                               // | || [B.3.1] K_REU   ||
            if n, err := strconv.Atoi(v); err == nil && n >= 0 {                                                     // | || [B.3.1] P_REU   ||
                cur.Reuses = n                                                                                       // | || [B.3.1] S_REU   ||
            }                                                                                                        // | || [B.3.1] E_REU   ||
        case "max_reuses":                                                                                           // | || [B.3.1] K_MAX   ||
            if n, err := strconv.Atoi(v); err == nil && n > 0 {                                                      // | || [B.3.1] P_MAX   ||
                cur.MaxReuses = n                                                                                    // | || [B.3.1] S_MAX   ||
            }                                                                                                        // | || [B.3.1] E_MAX   ||
        case "minted_at":                                                                                            // | || [B.3.1] K_MNT   ||
            cur.MintedAt = unquoteLedgerStr(v)                                                                       // | || [B.3.1] S_MNT   ||
        case "duration_ms":                                                                                          // | || [B.3.1] K_DUR   ||
            if n, err := strconv.ParseInt(v, 10, 64); err == nil && n >= 0 {                                         // | || [B.3.1] P_DUR   ||
                cur.DurationMs = n                                                                                   // | || [B.3.1] S_DUR   ||
            }                                                                                                        // | || [B.3.1] E_DUR   ||
        }                                                                                                            // | || [B.3.1] END_SW  ||
    }                                                                                                                // | || [B.3.1] END_LP  ||
    commit()                                                                                                         // | || [B.3.1] FIN_CMT ||
    return entries                                                                                                   // | || [B.3.1] RET_ENT ||
}                                                                                                                    // | || [B.3.1] END_PRS ||
// LoadBatonLedger opens target/test_batons/ledger.toml, failing safe to empty on absence/drift.                     // | || [B.3.1] DOC_LD  ||
func LoadBatonLedger(wsRoot string) *BatonLedger {                                                                   // | || [B.3.1] FN_LD   ||
    return LoadBatonLedgerAt(BatonLedgerPath(wsRoot), ResolveMaxBatonReuses())                                       // | || [B.3.1] RET_LD  ||
}                                                                                                                    // | || [B.3.1] END_LD  ||
// LoadBatonLedgerAt loads a baton ledger from an explicit path with a given max-reuse ceiling.                      // | || [B.3.1] DOC_LDA ||
func LoadBatonLedgerAt(ledgerPath string, maxReuses int) *BatonLedger {                                              // | || [B.3.1] FN_LDA  ||
    if maxReuses < 1 || maxReuses > MaxBatonReusesCeiling {                                                          // | || [B.3.1] FIX_M   ||
        maxReuses = DefaultMaxBatonReuses                                                                            // | || [B.3.1] SET_M   ||
    }                                                                                                                // | || [B.3.1] END_M   ||
    l := &BatonLedger{                                                                                               // | || [B.3.1] MK_L    ||
        Path: ledgerPath, MaxReuses: maxReuses, Entries: make(map[string]BatonEntry),                                // | || [B.3.1] INI_L   ||
    }                                                                                                                // | || [B.3.1] END_L   ||
    raw, err := os.ReadFile(ledgerPath)                                                                              // | || [B.3.1] RD_L    ||
    if err == nil && len(raw) > 0 {                                                                                  // | || [B.3.1] HAS_L   ||
        l.Entries = parseLedgerTOML(raw, maxReuses)                                                                  // | || [B.3.1] PRS_L   ||
    }                                                                                                                // | || [B.3.1] END_HL  ||
    return l                                                                                                         // | || [B.3.1] RET_LDA ||
}                                                                                                                    // | || [B.3.1] END_LDA ||
// CheckAndTouch tests whether key matches digest inside freshness ceiling and bumps reuse count.                    // | || [B.3.1] DOC_CAT ||
func (l *BatonLedger) CheckAndTouch(key, digest string, force bool) (bool, int, int) {                               // | || [B.3.1] FN_CAT  ||
    if l == nil || force || digest == "" {                                                                           // | || [B.3.1] CHK_BYP ||
        lim := DefaultMaxBatonReuses                                                                                 // | || [B.3.1] DEF_LIM ||
        if l != nil && l.MaxReuses > 0 {                                                                             // | || [B.3.1] HAS_LIM ||
            lim = l.MaxReuses                                                                                        // | || [B.3.1] SET_LIM ||
        }                                                                                                            // | || [B.3.1] END_LIM ||
        return false, 0, lim                                                                                         // | || [B.3.1] RET_BYP ||
    }                                                                                                                // | || [B.3.1] END_BYP ||
    l.mu.Lock()                                                                                                      // | || [B.3.1] LCK_L   ||
    defer l.mu.Unlock()                                                                                              // | || [B.3.1] ULCK_L  ||
    lim := l.MaxReuses                                                                                               // | || [B.3.1] GET_LIM ||
    e, ok := l.Entries[key]                                                                                          // | || [B.3.1] LKP_E   ||
    if !ok || e.Digest != digest || e.Reuses >= lim {                                                                // | || [B.3.1] MISS_E  ||
        return false, 0, lim                                                                                         // | || [B.3.1] RET_MS  ||
    }                                                                                                                // | || [B.3.1] END_MS  ||
    e.Reuses++                                                                                                       // | || [B.3.1] INC_REU ||
    e.MaxReuses = lim                                                                                                // | || [B.3.1] UPD_MAX ||
    l.Entries[key] = e                                                                                               // | || [B.3.1] PUT_E   ||
    return true, e.Reuses, lim                                                                                       // | || [B.3.1] RET_HIT ||
}                                                                                                                    // | || [B.3.1] END_CAT ||
// Mint records a freshly verified baton receipt at reuses=0 inside the ledger.                                      // | || [B.3.1] DOC_MNT ||
func (l *BatonLedger) Mint(key, digest, kind string, durMs int64) {                                                  // | || [B.3.1] FN_MNT  ||
    if l == nil || key == "" || len(digest) != 64 {                                                                  // | || [B.3.1] CHK_ARG ||
        return                                                                                                       // | || [B.3.1] RET_ARG ||
    }                                                                                                                // | || [B.3.1] END_ARG ||
    l.mu.Lock()                                                                                                      // | || [B.3.1] LCK_M   ||
    defer l.mu.Unlock()                                                                                              // | || [B.3.1] ULCK_M  ||
    if durMs < 0 {                                                                                                   // | || [B.3.1] FIX_DUR ||
        durMs = 0                                                                                                    // | || [B.3.1] SET_DUR ||
    }                                                                                                                // | || [B.3.1] END_DUR ||
    l.Entries[key] = BatonEntry{                                                                                     // | || [B.3.1] SET_ENT ||
        Key: key, Digest: digest, Kind: kind, Reuses: 0, MaxReuses: l.MaxReuses,                                     // | || [B.3.1] ENT_F1  ||
        MintedAt: time.Now().UTC().Format(time.RFC3339), DurationMs: durMs,                                          // | || [B.3.1] ENT_F2  ||
    }                                                                                                                // | || [B.3.1] ENT_END ||
}                                                                                                                    // | || [B.3.1] END_MNT ||
// Save atomically persists the sorted TOML baton ledger inside target/test_batons/.                                 // | || [B.3.1] DOC_SAV ||
func (l *BatonLedger) Save() error {                                                                                 // | || [B.3.1] FN_SAV  ||
    if l == nil || l.Path == "" {                                                                                    // | || [B.3.1] CHK_PTH ||
        return nil                                                                                                   // | || [B.3.1] RET_NP  ||
    }                                                                                                                // | || [B.3.1] END_PTH ||
    l.mu.Lock()                                                                                                      // | || [B.3.1] LCK_S   ||
    keys := make([]string, 0, len(l.Entries))                                                                        // | || [B.3.1] MK_K    ||
    for k := range l.Entries {                                                                                       // | || [B.3.1] LP_K    ||
        keys = append(keys, k)                                                                                       // | || [B.3.1] ADD_K   ||
    }                                                                                                                // | || [B.3.1] END_LK  ||
    sort.Strings(keys)                                                                                               // | || [B.3.1] SRT_K   ||
    var buf bytes.Buffer                                                                                             // | || [B.3.1] MK_BUF  ||
    _, _ = fmt.Fprintf(&buf, "# OmniCode Earned Verification Baton Ledger (schema=v1)\n")                            // | || [B.3.1] WR_H1   ||
    _, _ = fmt.Fprintf(&buf, "schema_version = 1\nmax_reuses = %d\n\n", l.MaxReuses)                                 // | || [B.3.1] WR_H2   ||
    for _, k := range keys {                                                                                         // | || [B.3.1] LP_E    ||
        e := l.Entries[k]                                                                                            // | || [B.3.1] GET_E   ||
        _, _ = fmt.Fprintf(&buf, "[baton.%s]\n", strconv.Quote(e.Key))                                               // | || [B.3.1] WR_S    ||
        _, _ = fmt.Fprintf(&buf, "digest = %s\n", strconv.Quote(e.Digest))                                           // | || [B.3.1] WR_D    ||
        _, _ = fmt.Fprintf(&buf, "kind = %s\n", strconv.Quote(e.Kind))                                               // | || [B.3.1] WR_K    ||
        _, _ = fmt.Fprintf(&buf, "reuses = %d\n", e.Reuses)                                                          // | || [B.3.1] WR_R    ||
        _, _ = fmt.Fprintf(&buf, "max_reuses = %d\n", e.MaxReuses)                                                   // | || [B.3.1] WR_M    ||
        _, _ = fmt.Fprintf(&buf, "minted_at = %s\n", strconv.Quote(e.MintedAt))                                      // | || [B.3.1] WR_T    ||
        _, _ = fmt.Fprintf(&buf, "duration_ms = %d\n\n", e.DurationMs)                                               // | || [B.3.1] WR_U    ||
    }                                                                                                                // | || [B.3.1] END_LE  ||
    l.mu.Unlock()                                                                                                    // | || [B.3.1] ULCK_S  ||
    dir := filepath.Dir(l.Path)                                                                                      // | || [B.3.1] GET_DIR ||
    if err := os.MkdirAll(dir, 0o755); err != nil {                                                                  // | || [B.3.1] MK_DIR  ||
        return err                                                                                                   // | || [B.3.1] RET_MK  ||
    }                                                                                                                // | || [B.3.1] END_MK  ||
    tmp := fmt.Sprintf("%s.tmp.%d", l.Path, os.Getpid())                                                             // | || [B.3.1] TMP_P   ||
    if err := os.WriteFile(tmp, buf.Bytes(), 0o644); err != nil {                                                    // | || [B.3.1] WR_TMP  ||
        return err                                                                                                   // | || [B.3.1] RET_WT  ||
    }                                                                                                                // | || [B.3.1] END_WT  ||
    return os.Rename(tmp, l.Path)                                                                                    // | || [B.3.1] DO_REN  ||
}                                                                                                                    // | || [B.3.1] END_SAV ||
// Summary returns total baton count, highest reuse count, and counts by kind.                                       // | || [B.3.1] DOC_SUM ||
func (l *BatonLedger) Summary() (int, int, map[string]int) {                                                         // | || [B.3.1] FN_SUM  ||
    kinds := make(map[string]int)                                                                                    // | || [B.3.1] MK_KND  ||
    if l == nil {                                                                                                    // | || [B.3.1] CHK_NIL ||
        return 0, 0, kinds                                                                                           // | || [B.3.1] RET_0   ||
    }                                                                                                                // | || [B.3.1] END_NIL ||
    l.mu.Lock()                                                                                                      // | || [B.3.1] LCK_SM  ||
    defer l.mu.Unlock()                                                                                              // | || [B.3.1] ULCK_SM ||
    maxUsed := 0                                                                                                     // | || [B.3.1] MAX_0   ||
    for _, e := range l.Entries {                                                                                    // | || [B.3.1] LP_SM   ||
        kinds[e.Kind]++                                                                                              // | || [B.3.1] INC_K   ||
        if e.Reuses > maxUsed {                                                                                      // | || [B.3.1] CHK_MX  ||
            maxUsed = e.Reuses                                                                                       // | || [B.3.1] SET_MX  ||
        }                                                                                                            // | || [B.3.1] END_MX  ||
    }                                                                                                                // | || [B.3.1] END_LPS ||
    return len(l.Entries), maxUsed, kinds                                                                            // | || [B.3.1] RET_SM  ||
}                                                                                                                    // | || [B.3.1] END_SUM ||
// CountCProbeBatons counts cached C-probe receipt files inside target/test_batons/c_probes/.                        // | || [B.3.1] DOC_CPB ||
func CountCProbeBatons(wsRoot string) int {                                                                          // | || [B.3.1] FN_CPB  ||
    dir := filepath.Join(wsRoot, "target", filepath.FromSlash(BatonProbeCacheRelDir))                                // | || [B.3.1] PRB_DIR ||
    ents, err := os.ReadDir(dir)                                                                                     // | || [B.3.1] RD_DIR  ||
    if err != nil {                                                                                                  // | || [B.3.1] CHK_ERR ||
        return 0                                                                                                     // | || [B.3.1] RET_0   ||
    }                                                                                                                // | || [B.3.1] END_ERR ||
    n := 0                                                                                                           // | || [B.3.1] CNT_0   ||
    for _, e := range ents {                                                                                         // | || [B.3.1] LP_E    ||
        if !e.IsDir() && strings.HasSuffix(e.Name(), ".baton") {                                                     // | || [B.3.1] IS_BTN  ||
            n++                                                                                                      // | || [B.3.1] INC_N   ||
        }                                                                                                            // | || [B.3.1] END_BTN ||
    }                                                                                                                // | || [B.3.1] END_LE  ||
    return n                                                                                                         // | || [B.3.1] RET_N   ||
}                                                                                                                    // | || [B.3.1] END_CPB ||
// CleanBatonDir deletes only files inside <wsRoot>/target/test_batons/ safely.                                      // | || [B.3.1] DOC_CLN ||
func CleanBatonDir(wsRoot string) (int, error) {                                                                     // | || [B.3.1] FN_CLN  ||
    targetRoot := filepath.Join(wsRoot, "target")                                                                    // | || [B.3.1] TGT_RT  ||
    batonDir := filepath.Join(targetRoot, BatonDirRelName)                                                           // | || [B.3.1] BTN_DIR ||
    if !isSubpathOf(targetRoot, batonDir) {                                                                          // | || [B.3.1] CHK_SUB ||
        return 0, errors.New("refusing to clean baton dir outside target/")                                          // | || [B.3.1] ERR_SUB ||
    }                                                                                                                // | || [B.3.1] END_SUB ||
    if _, err := os.Stat(batonDir); err != nil {                                                                     // | || [B.3.1] CHK_EX  ||
        return 0, nil                                                                                                // | || [B.3.1] RET_0   ||
    }                                                                                                                // | || [B.3.1] END_EX  ||
    removed := 0                                                                                                     // | || [B.3.1] REM_0   ||
    err := filepath.WalkDir(batonDir, func(p string, d fs.DirEntry, wErr error) error {                              // | || [B.3.1] WLK_BD  ||
        if wErr != nil || d.IsDir() {                                                                                // | || [B.3.1] SKP_D   ||
            return wErr                                                                                              // | || [B.3.1] RET_D   ||
        }                                                                                                            // | || [B.3.1] END_D   ||
        removed++                                                                                                    // | || [B.3.1] INC_RM  ||
        return nil                                                                                                   // | || [B.3.1] WLK_OK  ||
    })                                                                                                               // | || [B.3.1] END_WLK ||
    if err != nil {                                                                                                  // | || [B.3.1] CHK_WE  ||
        return 0, err                                                                                                // | || [B.3.1] RET_WE  ||
    }                                                                                                                // | || [B.3.1] END_WE  ||
    if err := os.RemoveAll(batonDir); err != nil {                                                                   // | || [B.3.1] DO_RM   ||
        return 0, err                                                                                                // | || [B.3.1] RET_RM  ||
    }                                                                                                                // | || [B.3.1] END_RM  ||
    return removed, nil                                                                                              // | || [B.3.1] RET_OK  ||
}                                                                                                                    // | || [B.3.1] END_CLN ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] Z=-1 BOX  ||
// ||   : For Everyday Builders: Turns Track 0 and Track 7 test runs into earned handoffs so only affected floors re-run: || [B.4] HUMAN     ||
// ||   :   while untouched code hands off its proven receipt cleanly up to the 12-reuse freshness ceiling.             : || [B.4] HUMAN+    ||
// ||   : For Intermediate Developers: Computes 14 Track 7 test rungs (`omnicheck`, `omniscaffold`, 4 Go `-race` suites): || [B.4] INTERMED  ||
// ||   :   and 6 isolated module slice batons alongside 19 Track 0 CTest floors and 3-color `#include` cycle detection.: || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep `go_body.pkg` baton ledger enforcing two-rail SHA-256 hashing  : || [B.4] ENGINE    ||
// ||   :   (`raw` vs `semantic`), env-guard freshness lookups & atomic persistence strictly inside `target/`.          : || [B.4] ENGINE+   ||
// ||   : @body_contract class=go_body.pkg | archetype=operational | cgo=false | zero_deps=true | rails=2               : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=3                            : || [B.4] CONTRACT+ ||
// ||   : Baton ledger & Track 0/7 DAG engine sealed inside 143+1 cols; yielding cleanly to Block 4 Cell-Level Bench.   : || [B.4] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+
// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Baton Engine Bench     | [Z:+1] AUDIT    || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | A.1 Always | A.2 Never | A.3 Assert | A.4 Emerge+DAR | A.5 Proof | A.6 WHY             || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Baton Engine Cell Bench (class=go_audit.pkg | A.0->A.1..A.6) | Z=0 BENCH ]------------------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Always Pass  : `VerifyBatonCalipers()` locks Rev 5, reuse=12, 19 floors, 14 rungs, 6 slices. | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] Never Fail   : `ProbeBatonSemanticStripper()` proves literal retention & cycle rejection.    | || [A.0] ITEM_2    ||
// || | - [A.3] [ASSERT]   Assertions   : `PreflightBaton()` checks calipers, stripper, DAG cycle trap & roster counts. | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   Triad & DAR  : `BatonTriadGate()` + `DAR_MAP 1..4` recovery coordinates.                     | || [A.0] ITEM_4    ||
// || | - [A.5] [PROOF]    Proof Sheet  : Synthesized VALID / SOUND proof record handed across Audit --> Closing.       | || [A.0] ITEM_5    ||
// || | - [A.6] [WHY]      Contract     : Tri-Audience WHY & `@audit_contract` (`class=go_audit.pkg`, `no_leak=true`).  | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (O.2..O.4 Caliper Verification) | Z=0 ALWAYS_PASS ]-------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Checks Rev 5, reuse ceiling (12 <= 64), 19 T0 floors, 14 T7 rungs, 6 module slices & corridor.      | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures freshness bounds and floor/rung/slice quotas cannot drift silently across Track 7 releases. | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluates pure arithmetic invariants inside `VerifyBatonCalipers()` with zero disk I/O.             | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Immutable Baton Policy & Geometry Caliper Check (`VerifyBatonCalipers`) ]-------------------------- | || [A.1.1] CALIPER ||
// VerifyBatonCalipers checks Rev 5, freshness ceiling, floor/rung/slice quotas & corridor.                          // | || [A.1.1] DOC_CAL ||
func VerifyBatonCalipers() bool {                                                                                    // | || [A.1.1] FN_CAL  ||
    return BatonInterfaceRev == 5 &&                                                                                 // | || [A.1.1] REV_PIN ||
        DefaultMaxBatonReuses == 12 &&                                                                               // | || [A.1.1] MAX_12  ||
        MaxBatonReusesCeiling == 64 &&                                                                               // | || [A.1.1] CAP_64  ||
        BatonTrack0CTestFloors == 19 &&                                                                              // | || [A.1.1] FLR_19  ||
        BatonTrack7TestRungs == 14 &&                                                                                // | || [A.1.1] T7R_14  ||
        BatonTrack7ModuleSlices == 6 &&                                                                              // | || [A.1.1] T7S_6   ||
        (BatonWordMinBits/2) == BatonTritMinLanes &&                                                                 // | || [A.1.1] LAD_PIN ||
        BatonFallbackMinCap > 0 &&                                                                                   // | || [A.1.1] MIN_NZ  ||
        BatonFallbackMinCap <= BatonIdealCap &&                                                                      // | || [A.1.1] MID_PIN ||
        BatonIdealCap <= BatonMaxCap                                                                               // ==| || [A.1.1] MAX_PIN ||
}                                                                                                                    // | || [A.1.1] CAL_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Semantic Stripper & Cycle Trap Probe) | Z=0 NEVER_FAIL ]------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Proves comments/seals yield identical semantic hashes while string/code edits & cycles fail cleanly.| || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees semantic hashing never misses real code mutations and never loops on cyclic headers.     | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Runs pure in-memory digest comparisons and a synthetic 2-header cycle test inside `ProbeBaton...`.  | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Adversarial Comment-Invariance & Cycle Rejection Probe (`ProbeBatonSemanticStripper`) ]------------ | || [A.2.1] STR_PRB ||
// ProbeBatonSemanticStripper validates comment invariance, string retention & cycle traps.                          // | || [A.2.1] DOC_PRB ||
func ProbeBatonSemanticStripper() error {                                                                            // | || [A.2.1] FN_PRB  ||
    a := []byte("// seal A\nconst char *s = \"// keep\";\nint x = 1; // rail\n")                                     // | || [A.2.1] SRC_A   ||
    b := []byte("/* seal B */\nconst char *s = \"// keep\";\nint x = 1; // other\n")                                 // | || [A.2.1] SRC_B   ||
    c := []byte("// seal A\nconst char *s = \"// diff\";\nint x = 1;\n")                                             // | || [A.2.1] SRC_C   ||
    if SemanticCodeDigest(a) != SemanticCodeDigest(b) {                                                              // | || [A.2.1] CHK_EQ  ||
        return errors.New("baton validation failed: comment edit changed semantic digest")                           // | || [A.2.1] ERR_EQ  ||
    }                                                                                                                // | || [A.2.1] END_EQ  ||
    if SemanticCodeDigest(a) == SemanticCodeDigest(c) || RawBytesDigest(a) == RawBytesDigest(b) {                    // | || [A.2.1] CHK_NEQ ||
        return errors.New("baton validation failed: string literal or raw digest collision")                         // | || [A.2.1] ERR_NEQ ||
    }                                                                                                                // | || [A.2.1] END_NEQ ||
    cyc := map[string][]byte{                                                                                        // | || [A.2.1] CYC_MAP ||
        "include/bedrock/a.h": []byte("#include \"bedrock/b.h\"\n"),                                                 // | || [A.2.1] CYC_A   ||
        "include/bedrock/b.h": []byte("#include \"bedrock/a.h\"\n"),                                                 // | || [A.2.1] CYC_B   ||
    }                                                                                                                // | || [A.2.1] CYC_END ||
    if _, err := BuildIncludeDAGFromMap("", cyc); err == nil {                                                       // | || [A.2.1] CHK_CYC ||
        return errors.New("baton validation failed: circular include graph escaped cycle check")                     // | || [A.2.1] ERR_CYC ||
    }                                                                                                                // | || [A.2.1] END_CYC ||
    return nil                                                                                                     // ==| || [A.2.1] PRB_OK  ||
}                                                                                                                    // | || [A.2.1] END_PRB ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Live Assertions (Preflight & Floor Roster Invariants) | Z=0 ASSERTIONS ]----------+ || [A.3] ASSERT    ||
// || | DOC: WHAT - Asserts calipers, semantic stripper, cycle rejection & exact 16-floor CTest manifest length.        | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Traps any corrupted floor roster or digest regression before any `omni` command consults batons.    | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Composes `VerifyBatonCalipers()` + `ProbeBatonSemanticStripper()` inside `PreflightBaton()`.        | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Composite Non-Destructive Preflight Assertion (`PreflightBaton`) ]--------------------------------- | ||[A.3.1] PREFLIGHT||
// PreflightBaton runs non-destructive caliper, stripper, cycle-trap & floor-roster checks.                          // | || [A.3.1] DOC_PF  ||
func PreflightBaton() error {                                                                                        // | || [A.3.1] FN_PF   ||
    if !VerifyBatonCalipers() {                                                                                      // | || [A.3.1] CHK_CAL ||
        return errors.New("baton preflight failed: static calipers drifted")                                         // | || [A.3.1] ERR_CAL ||
    }                                                                                                                // | || [A.3.1] END_CAL ||
    if err := ProbeBatonSemanticStripper(); err != nil {                                                             // | || [A.3.1] CHK_PRB ||
        return err                                                                                                   // | || [A.3.1] ERR_PRB ||
    }                                                                                                                // | || [A.3.1] END_PRB ||
    if uint32(len(Track0CTestFloors())) != BatonTrack0CTestFloors {                                                  // | || [A.3.1] CHK_FLR ||
        return errors.New("baton preflight failed: Track 0 CTest floor roster count drifted")                        // | || [A.3.1] ERR_FLR ||
    }                                                                                                                // | || [A.3.1] END_FLR ||
    if uint32(len(Track7TestRungs())) != BatonTrack7TestRungs {                                                      // | || [A.3.1] CHK_T7R ||
        return errors.New("baton preflight failed: Track 7 test rung roster count drifted")                          // | || [A.3.1] ERR_T7R ||
    }                                                                                                                // | || [A.3.1] END_T7R ||
    return nil                                                                                                     // ==| || [A.3.1] PF_OK   ||
}                                                                                                                    // | || [A.3.1] END_PF  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Signal Triad, T4 Interlock & DAR_MAP | Z=0 EMERGENCE ]----------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Exposes `BatonTriadGate()` routing +1 / 0 / -1 / NULL and maps `DAR_MAP 1..4` fault coordinates.    | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Gives callers and Block 5 readiness probes one unified quad-state gate with zero disk mutation.     | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Checks `PreflightBaton()` (HALT), corridor bounds (ROLLBACK), MIN cap (AWAIT), else PROCEED.        | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Quad-State Signal Triad Gate (`BatonTriadGate`) ]-------------------------------------------------- | || [A.4.1] TRIAD_FN||
// BatonTriadGate enforces Catch (+1/0), Throw (-1), and Tripwire (NULL) T4 routing.                                 // | || [A.4.1] DOC_TG  ||
func BatonTriadGate(capVal uint32) StatusCode {                                                                      // | || [A.4.1] FN_TG   ||
    if PreflightBaton() != nil {                                                                                     // | || [A.4.1] GATE_W  ||
        return StatusHalt                                                                                            // | || [A.4.1] RET_HLT ||
    }                                                                                                                // | || [A.4.1] END_W   ||
    if capVal < BatonFallbackMinCap || capVal > BatonMaxCap {                                                        // | || [A.4.1] CHK_BND ||
        return StatusRollback                                                                                        // | || [A.4.1] RET_RBK ||
    }                                                                                                                // | || [A.4.1] END_BND ||
    if capVal == BatonFallbackMinCap {                                                                               // | || [A.4.1] CHK_AW  ||
        return StatusAwait                                                                                           // | || [A.4.1] RET_AW  ||
    }                                                                                                                // | || [A.4.1] END_AW  ||
    return StatusProceed                                                                                           // ==| || [A.4.1] RET_PR  ||
}                                                                                                                    // | || [A.4.1] END_TG  ||
// || | ---[ A.4.2: DAR Fault-Localization Table (DAR_MAP 1..4) ]------------------------------------------------------ | || [A.4.2] DAR_MAP ||
// || | DAR_MAP 1: sec=A.1 -> target=baton_calipers | fix=restore O.2..O.4 reuse=12, 19 floors, 14 rungs & 6 slices     | || [A.4.2] DAR_1   ||
// || | DAR_MAP 2: sec=A.2 -> target=semantic_lexer | fix=repair B.1.1 StripCommentsActiveCode literal & comment guards | || [A.4.2] DAR_2   ||
// || | DAR_MAP 3: sec=A.3 -> target=include_dag | fix=repair B.2.1 3-color DFS cycle trap & Track 0/7 rung manifests   | || [A.4.2] DAR_3   ||
// || | DAR_MAP 4: sec=A.4 -> target=triad_bounds | fix=pass capacity inside [BatonFallbackMinCap ..= BatonMaxCap]      | || [A.4.2] DAR_4   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Proof Sheet Synthesis (Live VALID / SOUND -> AUDIT --> CLOSING) | Z=0 PROOF_SHEET ]------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes `A.1..A.4` verification/validation verdicts into a unified Block 4 Proof Sheet.         | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Anchors Block 5 `PROOF_CARD` directly to audited calipers, semantic lexer & `-race` unit tests.     | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Records static section states and hands control cleanly across the Audit --> Closing airlock.       | || [A.5] DOC_HOW   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Guarantees comment edits never re-trigger C builds while real code edits always run.   : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Verifies 19 Track 0 floors, 14 Track 7 test rungs, 6 module slices, two-rail     : || [A.6] INTERMED  ||
// ||   :   SHA-256 invariance, and 3-color `#include` cycle rejection under `go_audit.pkg` ahead of Block 5 closing.   : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Non-destructive Go QA bench verified under 4-tier `go test -race` and   : || [A.6] ENGINE    ||
// ||   :   locked by `BatonTriadGate()` with 4x4 coverage and explicit `DAR_MAP 1..4` localization pointers.           : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]     : Readiness probes `IsBatonReady()` & `BatonStatus()` ("READY"/"UNAVAILABLE").               | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT]  : 4 safe-stop T4 positions (`POS_1..POS_4`) & downstream Track 7 / Track 0 consumers.        | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]   : `PROOF_CARD` binding + canonical `BatonModuleID` identity constant.                        | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]   : Dual-Audience WHY, `@closing_contract` & 4 witness clauses (`proceed..halt`).              | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS]  : Outward derived 3rd Scripture key (`PENDING` until ALGO-02 mint).                          | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] Epilogue Readiness Probe & Status Handshake | Z=0 PLAY ]----------------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Publishes `IsBatonReady()` and `BatonStatus()` gated directly by Block 4 `PreflightBaton()`.        | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Lets `runner.go` preflight and unit tests verify two-rail hashing & DAG cycle safety upfront.       | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Calls `PreflightBaton()` cleanly and returns boolean readiness or canonical status string.          | || [C.1] DOC_HOW   ||
// IsBatonReady returns true when PreflightBaton clears all invariants.                                              // | || [C.1] DOC_RDY   ||
func IsBatonReady() bool {                                                                                           // | || [C.1] FN_RDY    ||
    return PreflightBaton() == nil                                                                                   // | || [C.1] RET_RDY   ||
}                                                                                                                    // | || [C.1] END_RDY   ||
// BatonStatus returns "READY" or "UNAVAILABLE" for startup health handshakes.                                       // | || [C.1] DOC_STS   ||
func BatonStatus() string {                                                                                          // | || [C.1] FN_STS    ||
    if IsBatonReady() {                                                                                              // | || [C.1] IF_RDY    ||
        return "READY"                                                                                               // | || [C.1] RET_OK    ||
    }                                                                                                                // | || [C.1] END_IF    ||
    return "UNAVAILABLE"                                                                                             // | || [C.1] RET_BAD   ||
}                                                                                                                    // | || [C.1] END_STS   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Quad-State T4 Safe-Stop Positions (+1 / 0 / -1 / NULL) | Z=0 T4_SWITCH ]---------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Defines the 4 T4 exit states and downstream consumers for `baton.go`.                               | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps earned baton handoffs, cold re-runs, and cycle faults strictly unambiguous.                   | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Maps `+1`, `0`, `-1`, and `NULL` cleanly to baton hit, cold miss, cycle error & preflight trap.     | || [C.2] DOC_HOW   ||
// || | - proceed  : +1:PROCEED  ( Earned baton matches SHA-256 within reuse ceiling or live verification mints clean ) | || [C.2.1] POS_1   ||
// || | - await    : 0:AWAIT     ( Cold/forced run, corrupted ledger fallback, or reuse ceiling hit re-verifies live )  | || [C.2.1] POS_2   ||
// || | - rollback : -1:ROLLBACK ( Circular #include graph or out-of-bounds corridor check aborts cleanly with error )  | || [C.2.1] POS_3   ||
// || | - halt     : NULL:HALT   ( Broken baton policy calipers or semantic lexer drift lock preflight gate closed )    | || [C.2.1] POS_4   ||
// || | - batons   : runner.go | concurrency.go | commands_ext.go | tests/unit/baton_test.go | Makefiles                | ||[C.2.1] CONSUMERS||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card Binding & Module Identity Seal | Z=0 SEAL ]----------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 `PROOF_SHEET` to `PROOF_CARD` and publishes `BatonModuleID`.                          | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Provides deterministic provenance and module identity for Track 7 audits and unit tests.            | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - References `A.5` proof verdict and exports constant dot-separated module ID string.                 | || [C.3] DOC_HOW   ||
// || | PROOF_CARD: proof_sheet_ref=A.5 | verdict=+1:PROCEED | validity=VALID | soundness=SOUND | rails=2 | deps=0      | || [C.3] CARD      ||
// BatonModuleID publishes the canonical dot-separated module identity.                                              // | || [C.3] DOC_ID    ||
const BatonModuleID string = "omnicode.track7.infra.omni.runner.baton"                                               // | || [C.3] SEAL_ID   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Tri-Audience WHY, Closing Contract & 4 Witness Clauses | Z=0 COMMIT ]-------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Locks closing commitment contract and all 4 T4 witness statements inside Block 5 Sanctuary.         | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Satisfies `closing.rs` 5/5 `+1:STANDARD` verification and binds outward behavior honestly.          | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Declares closing contract fields (`go_closing.pkg`) and `witness_proceed..witness_halt` clauses.    | || [C.4] DOC_HOW   ||
// ||   + - [ Tri-Audience WHY, @closing_contract & Witness Clauses | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - -+ || [C.4] Z=-1 BOX  ||
// ||   : For Everyday Builders: Keeps test and static analysis suites nimble by re-running only affected ladders.      : || [C.4] HUMAN     ||
// ||   : For Intermediate Developers: Covers 19 Track 0 floors, 14 Track 7 test rungs, and 6 module slices with        : || [C.4] INTERMED  ||
// ||   :   two-rail SHA-256 digests and bounded 12-reuse expiry under `tests/{unit,integrated}`.                       : || [C.4] INTERMED+ ||
// ||   : For Systems Programmers & Consumers: Publishes `RawBytesDigest`, `SemanticCodeDigest`, `BuildTrack0DAG`,      : || [C.4] ENGINE    ||
// ||   :   `Track7ModuleSlices`, `LoadBatonLedger`, `CheckAndTouch`, `Mint` & `Save` with zero external dependencies.  : || [C.4] ENGINE+   ||
// ||   : @closing_contract class=go_closing.pkg | audience=tri | schema_tier=standard | archetype=go_closing           : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | t4_positions=4 | third_key=true | zero_deps=true   : || [C.4] CONTR_2   ||
// ||   : @closing_contract+ cgo=false | no_leak=true                                                                   : || [C.4] CONTR_3   ||
// ||   : witness_proceed: Valid two-rail digests and acyclic Track 0/7 closures hand off proven batons cleanly.        : || [C.4] WIT_PRO   ||
// ||   : witness_await: Missing ledgers, reuse ceiling hits, or `--force` flags cleanly trigger full cold minting.     : || [C.4] WIT_AWT   ||
// ||   : witness_rollback: Circular include graphs or out-of-corridor inputs fail closed before running any tool.      : || [C.4] WIT_RBK   ||
// ||   : witness_halt: Broken freshness calipers or comment-stripper regressions trip preflight closed upfront.        : || [C.4] WIT_HLT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// || +---[ C.5: [WITNESS] Outward 3rd Key Witness (Derived from M.7) | Z=-1 SANCTUARY ]--------------------------------+ || [C.5] THIRD_KEY ||
// || | DOC: WHAT - Carries the ALGO-02 derived 3rd Scripture key anchoring outward stewardship to Block 1 M.7.         | || [C.5] DOC_WHAT  ||
// || | DOC: WHY  - Completes the triadic witness chain (`KJV=0 + WEB=+1 -> 3rd Key`) verified by `omnicheck seal`.     | || [C.5] DOC_WHY   ||
// || | DOC: HOW  - Populated deterministically by `omnicheck seal --mint --open` from Prov 14:5 + 1 Cor 15:23.         | || [C.5] DOC_HOW   ||
// ||   + - [ SCRIPTURE:THIRD:KEY | DERIVED FROM BLOCK 1 M.7 WITNESSES ] - - - - - - - - - - - - - - - - - - - - - - - -+ || [C.5] Z=-1 BOX  ||
// ||   : @scripture_third_key Leviticus 7:19 (open:WEB) [C11.225[++0--]]                                               : || [C.5] THIRD_REF ||
// ||   :   "'The flesh that touches any unclean thing shall not be eaten. It shall be burned with fire. As for the     : || [C.5] VERSE     ||
// ||   :   flesh, everyone who is clean may eat it;"                                                                   : || [C.5] VERSE+    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.5] END       ||
// +======================================================================================================================+===================+
