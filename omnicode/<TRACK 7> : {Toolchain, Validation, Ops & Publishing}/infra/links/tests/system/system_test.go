// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | TRACK 7 LINKS SYSTEM TESTS             | [Z:+1] METADATA || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [REQ] M.0 INDEX ||
// || | - [M.1..M.3] [MIN/REQ] Identity & Lifecycle : Project, file, @id, @group, @layer, bounded @archetype & dates.   | || [M.0] ITEM_1    ||
// || | - [M.4..M.6] [MIN/REQ] Role, Chassis & Seams: Stage-4 Clean Water system suite (`cmd/sync_links` + `-race`).    | || [M.0] ITEM_2    ||
// || | - [M.7]      [MIN/REQ] Triadic V2 Seal      : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96.      | || [M.0] ITEM_3    ||
// || | - [M.8]      [STD]     Tri-Audience Purpose : Everyday Builders + Intermediate Devs + Senior/CPI-SI Agents.     | || [M.0] ITEM_4    ||
// || | - [M.9]      [STD]     @metadata_contract   : Block 1 handoff lock (`METADATA --> OPENING`) & schema tier.      | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | ---[ M.1.1: Project, File, Identity & Lifecycle Coordinates ([MIN/REQ]) ]-------------------------------------- | || [M.1.1] ID_LIFE ||
// || | - - [ Group M.1.1.a: Header Lineage & Bounded Go Identity Ontology ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.1.1.a   ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 7>/infra/links/tests/system/system_test.go                                                | || [M.1] FILE      ||
// || | @id            omnicode.track7.infra.links.tests.system                                                         | || [M.2] ID        ||
// || | @group         track7.infra.links                                                                               | || [M.2] GROUP     ||
// || | @layer         Track 7 Layer 3 (Rank 3) - Stage-4 Clean Water System Emergence Tests for `infra/links`          | || [M.2] LAYER     ||
// || | @archetype     go_pkg | operational | std_only | zero_deps | cgo_disabled | tier_1_working                      | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ go_system_test_suite ] | Option A 143+1 LF = 144 B | Go 1.26                          | || [M.2] ONTOLOGY  ||
// || | - - [ Group M.1.1.b: Version, Coordinate & Provenance ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.b   ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-30                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-30                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Go Seams ([MIN/REQ]) ]-------------------------------------- | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Track 7 Static GitHub Visual Atlas & NotebookLM Links Builder (`infra/links`)           | || [M.4] SYSTEM    ||
// || | @role          Verify Compiled `sync_links` Binary Lifecycle, Concurrent `-race` Bursts & Fail-Closed CLI Flags | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Stage-4 Clean Water System Suite)                 | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Go 1.26 stdlib-only | testing | race_clean | siloed_module                           | || [M.5] PROFILE   ||
// || | @scale         O(N) end-to-end binary build + isolated git-repo sync/check + 8-goroutine `-race` concurrency    | || [M.5] SCALE     ||
// || | @format        go_system_test_suite                                                                             | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-trit <=> Option A 143+1 LF = 144 B                                 | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=4 | IDEAL=8 | MAX=32                                                        | || [EXT] ENVELOPE  ||
// || | @tags          domain:tests class:go_metadata.pkg schema_tier:standard clean_water:stage4                       | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         in: cmd/sync_links + internal/atlas + tests/common | out: Stage-4 release confidence baton       | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; 4-level Sub->Group).     | || [M.6] INVAR 1   ||
// || |                2. Compiles `cmd/sync_links` strictly inside `t.TempDir()` and runs against temp git repos only. | || [M.6] INVAR 2   ||
// || |                3. Proves zero data races under concurrent `BuildAtlasFiles` & `SyncOrCheck` bursts.             | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Proverbs 20:9                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "Who can say, I have made my heart clean, I am pure from my sin?"                                           : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web 1 Kings 10:21                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "All king Solomon's drinking vessels were of gold, and all the vessels of the house of the forest..."       : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C69.196[+0-+0]] (Proverbs 20:9) | [C37.109[00--0]] (1 Kings 10:21) dual-witness               : || [Z:-1] ANCHOR   ||
// ||   : @principle     System tests prove the real compiled binary behaves cleanly under load & bad flags alike       : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:93f4e36541a8162cc54d542d:4c1ea1246b9daa4581105177ebef206db0d403b579e25b71      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Builds and runs the real `sync_links` command inside a throwaway git repo so you     : || [M.8] HUMAN     ||
// ||   :     know the full tool works from start to finish before syncing `.links/`.                                   : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Tests compiled CLI exit codes (`--help`, bad flags, `--root`/`--out`/`--check`): || [M.8] INTERMED  ||
// ||   :     plus 8-goroutine concurrent `BuildAtlasFiles` determinism under Go's race detector (`-race`).             : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Stage-4 Clean Water Filter system bench crowning the 4-stage          : || [M.8] ENGINE    ||
// ||   :     `infra/links` silo with zero network calls and zero touches to tracked repository files.                  : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=go_metadata.pkg | modules=10 | tags=24 | seal=V2 | no_leak=true                  : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, Stage-4 system binary bench & V2 witness locked; yielding Static Hemisphere X to Block 2.           : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Links System Test Intake          | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Pkg/Doc | O.2 Stdlib | O.3 Pins | O.4 Suite PODs | O.5 Model | O.6 Gate         || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Stage-4 System Suite Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]------------+ || [REQ] O.0 INDEX ||
// || | - [class]  go_opening.pkg : Stage-4 Clean Water system suite (`package system_test`) for `infra/links`.         | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Package & GoDoc     : Package doc comment + `package system_test` inside Block 2.          | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Stdlib Firewall     : Go stdlib (`os/exec`, `sync`, `testing`...) + `atlas` + `common`.    | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Suite Pins          : Rev 5, concurrency worker burst (`8`) & DAR error codes.             | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Suite PODs          : `sysStatus`, `sysCfg`, `sysFlightCard` & 16B `sysProofSheet`.        | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Package Declaration & Dual-Audience GoDoc | Z=0 THRESHOLD ]--------------------------------------------+ || [O.1] PKG_DOC   ||
// || | DOC: WHAT - Declares `package system_test` verifying compiled `cmd/sync_links` binary & `-race` bursts.         | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Stage 4 validates end-to-end binary build, CLI flags, temp git repos & concurrent safety.           | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Uses 4-space Option A framing (`0` hard tabs) and isolated `t.TempDir()` artifacts only.            | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Package GoDoc & Declaration ([MIN/REQ]) ]---------------------------------------------------------- | || [O.1.1] PKG_STD ||
// || | - - [ Group O.1.1.a: Package Header Comment & Identifier ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
// Package system_test verifies the compiled Track 7 infra/links CLI binary end-to-end against                       // | || [O.1] PKG_DOC1  ||
// isolated temp git repositories and concurrent `-race` bursts as Clean Water Stage 4.                              // | || [O.1] PKG_DOC2  ||
package system_test                                                                                                  // | || [O.1] PKG_DECL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-CGO & Zero-External-Dep Stage-4 Import Firewall | Z=0 FIREWALL ]----------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Restricts imports strictly to Go stdlib + `internal/atlas` + silo-local `tests/common`.             | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps system binary tests offline, deterministic, and isolated from sibling Track 7 Go modules.     | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit grouped import block confined strictly to Block 2 `O.2`.                                   | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard Library & Silo Import Block ([MIN/REQ]) ]------------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Stdlib-Only + Local Silo Imports ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
import (                                                                                                             // | || [O.2] IMP_OPEN  ||
    "bytes"                                                                                                          // | || [O.2] IMP_BYTES ||
    "errors"                                                                                                         // | || [O.2] IMP_ERR   ||
    "os/exec"                                                                                                        // | || [O.2] IMP_EXEC  ||
    "path/filepath"                                                                                                  // | || [O.2] IMP_PATH  ||
    "strings"                                                                                                        // | || [O.2] IMP_STR   ||
    "sync"                                                                                                           // | || [O.2] IMP_SYNC  ||
    "testing"                                                                                                        // | || [O.2] IMP_TEST  ||
    "omnicode/track7/infra/links/internal/atlas"                                                                     // | || [O.2] IMP_ATL   ||
    "omnicode/track7/infra/links/tests/common"                                                                       // | || [O.2] IMP_CMN   ||
)                                                                                                                    // | || [O.2] IMP_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Stage-4 Revision & Burst Concurrency Pins | Z=0 PINS ]---------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, concurrent `-race` worker count (`8`) & DAR error codes for Stage 4.                   | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Ensures system burst tests run deterministic goroutine counts without overloading host RAM.         | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Typed Go constants verified by `verifySysSuiteCalipers()` in Block 4.                               | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Revision, Worker Count & Error Constants ([MIN/REQ]) ]--------------------------------------------- | || [O.3.1] CONSTS  ||
// || | - - [ Group O.3.1.a: Revision, Concurrency Ceiling & Error Pins ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
const sysSuiteInterfaceRev uint32 = 5                                                                              // ==| || [PIN] REV=5     ||
const sysBurstWorkers int = 8                                                                                        // | || [PIN] WRK=8     ||
const sysErrOk uint16 = 0                                                                                            // | || [ERR] OK=0      ||
const sysErrFault uint16 = 1                                                                                         // | || [ERR] FAULT=1   ||
const sysErrTripwire uint16 = 2                                                                                    // ==| || [ERR] TRIP=2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Stage-4 Quad-State Enum, Config, Flight Card & Proof Sheet | Z=0 ONTOLOGY ]----------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `sysStatus`, `sysCfg`, `sysFlightCard` & 16B `sysProofSheet` for Stage 4.                   | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Stage-4 system suites structurally symmetric with Option A Go packages.                       | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Plain value structs paired with 4-section `Test*` hooks inside Block 4.                             | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Quad-State Enum, Suite Config & Proof Sheet ([STD]) ]---------------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: Value-Typed T4 Status, Config & Proof Sheet ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
type sysStatus int8                                                                                                  // | || [O.4] ST_DEF    ||
const (                                                                                                              // | || [O.4] ST_OPEN   ||
    sysProceed  sysStatus = 1                                                                                      // ==| || [+1] PROCEED    ||
    sysAwait    sysStatus = 0                                                                                        // | || [0] AWAIT       ||
    sysRollback sysStatus = -1                                                                                       // | || [-1] ROLLBACK   ||
    sysHalt     sysStatus = -2                                                                                       // | || [NULL] HALT     ||
)                                                                                                                    // | || [O.4] ST_END    ||
type sysCfg struct {                                                                                                 // | || [O.4] CF_DEF    ||
    VersionTag uint32                                                                                                // | || [POD] VERSION   ||
    Workers    int                                                                                                   // | || [POD] WORKERS   ||
}                                                                                                                    // | || [POD] END_CF    ||
type sysFlightCard struct {                                                                                          // | || [O.4] FC_DEF    ||
    Resolved  sysCfg                                                                                                 // | || [POD] RESOLVED  ||
    BatonMask uint32                                                                                                 // | || [POD] BATON     ||
    DarCode   uint32                                                                                                 // | || [POD] DAR       ||
    MacroCPI  int8                                                                                                   // | || [POD] MACRO     ||
    MicroSI   int8                                                                                                   // | || [POD] MICRO     ||
    Reserved  uint16                                                                                                 // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
type sysProofSheet struct {                                                                                          // | || [O.4] PS_DEF    ||
    EarnedBaton    uint32                                                                                            // | || [POD] PS_BATON  ||
    CriteriaMask   uint16                                                                                            // | || [POD] PS_MASK   ||
    EscalationCode uint16                                                                                            // | || [POD] PS_ESC    ||
    Sec1Verify     int8                                                                                              // | || [POD] PS_SEC1   ||
    Sec2Validate   int8                                                                                              // | || [POD] PS_SEC2   ||
    Sec3Triad      int8                                                                                              // | || [POD] PS_SEC3   ||
    Sec4Emerge     int8                                                                                              // | || [POD] PS_SEC4   ||
    Validity       int8                                                                                              // | || [POD] PS_VALID  ||
    Soundness      int8                                                                                              // | || [POD] PS_SOUND  ||
    T4Verdict      int8                                                                                              // | || [POD] PS_T4     ||
    Reserved       uint8                                                                                             // | || [POD] PS_PAD    ||
}                                                                                                                  // ==| || [POD] END_PS    ||
var errSysSuiteFault = errors.New("links system suite check failed")                                                 // | || [O.4] ERR_VAR   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Compiles and runs the actual `sync_links` CLI inside a disposable test repository.     : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Exercises compiled CLI exit codes (`--help`, invalid flags, temp repo sync +     : || [O.5] INTERMED  ||
// ||   :   `--check`) plus 8-goroutine concurrent `BuildAtlasFiles` bursts cleanly under `-race`.                      : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Stage-4 Clean Water Filter system intake sealing end-to-end binary      : || [O.5] ENGINE    ||
// ||   :   behavior without network calls or tracked repository mutations.                                             : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=go_opening.pkg | wx_safe=true | zero_deps=true | cgo=false | python=false               : || [O.6] POSTURE   ||
// ||   : @intake_posture+ egress=false | read_only=true | no_leak=true | audience=tri                                  : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ schema_tier=standard | subsections=4 | groups=4                                              : || [O.6] POSTURE++ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Links Stage-4 System CLI & Race Helpers   | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] Compiled Binary Builder | [B.2] CLI & Race Burst Helpers | [B.3] WHY         || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.3 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]---------+ || [B.0] ORG CHART ||
// || | - [class] go_body.pkg : Stage-4 system helpers compiling `cmd/sync_links` in TempDir & running `-race` bursts.  | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Binary Builder   : `buildSyncLinksBin` compiling `./cmd/sync_links` into `t.TempDir()`.      | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> CLI & Burst Suite: `checkSysAlwaysPass`, `checkSysNeverFail`, `checkSysInvariants`, `Emerge`.| || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Tri-Aud & Contract: Everyday/Intermediate/Systems WHY + verified `@body_contract`.           | || [B.0] ITEM_3    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Ephemeral `cmd/sync_links` Binary Compiler | Z=0 BIN_BUILD ]----------------------------------+ || [B.1] BIN_BLD   ||
// || | DOC: WHAT - Compiles `omnicode/track7/infra/links/cmd/sync_links` into an isolated `t.TempDir()` executable.    | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Tests the real compiled binary end-to-end without dropping artifacts into the tracked repo tree.    | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Runs `go build -o <tmp>/sync_links ./cmd/sync_links` from module root `../..`.                      | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Isolated Go Binary Builder ([MIN/REQ]) ]----------------------------------------------------------- | || [B.1.1] BLD_FN  ||
// || | - - [ Group B.1.1.a: buildSyncLinksBin ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
// buildSyncLinksBin compiles cmd/sync_links into an ephemeral t.TempDir() binary for CLI testing.                   // | || [B.1] DOC_BB1   ||
//   Parameters: t - active *testing.T.                                                                              // | || [B.1] DOC_BB2   ||
//   Returns: absolute path to the compiled sync_links executable inside t.TempDir().                                // | || [B.1] DOC_BB3   ||
//   Invariants: Zero writes inside tracked repo; honors module root ../.. offline.                                  // | || [B.1] DOC_BB4   ||
//   DAR: Calls t.Fatalf immediately if compilation fails.                                                           // | || [B.1] DOC_BB5   ||
func buildSyncLinksBin(t *testing.T) string {                                                                        // | || [B.1] FN_BB     ||
    t.Helper()                                                                                                       // | || [B.1] BB_HLP    ||
    binPath := filepath.Join(t.TempDir(), "sync_links")                                                              // | || [B.1] BB_PTH    ||
    cmd := exec.Command("go", "build", "-o", binPath, "./cmd/sync_links")                                            // | || [B.1] BB_CMD    ||
    cmd.Dir = filepath.Join("..", "..")                                                                              // | || [B.1] BB_DIR    ||
    if out, err := cmd.CombinedOutput(); err != nil {                                                                // | || [B.1] BB_RUN    ||
        t.Fatalf("go build ./cmd/sync_links failed: %v\n%s", err, string(out))                                       // | || [B.1] BB_ERR    ||
    }                                                                                                                // | || [B.1] BB_END    ||
    return binPath                                                                                                   // | || [B.1] BB_RET    ||
}                                                                                                                    // | || [B.1] FN_BBE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Stage-4 CLI Execution, Failure Guards & `-race` Burst Helpers | Z=0 SYS_SUITE ]-------------+ || [B.2] SYS_HLP   ||
// || | DOC: WHAT - Verifies compiled `--self-test`, unknown-flag rejection, concurrent bursts & temp git sync/check.   | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Crowns the 4-stage Clean Water Filter with full end-to-end binary and concurrency verification.     | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Invokes the temp-built binary with `--self-test`, bad flags, and an isolated `git init` TempDir.    | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: System Sections 1..4 Verification Helpers ([MIN/REQ]) ]-------------------------------------------- | || [B.2.1] S14_FN  ||
// || | - - [ Group B.2.1.a: checkSysAlwaysPass..checkSysEmergence ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
// checkSysAlwaysPass runs the compiled sync_links binary with --self-test and verifies exit 0.                      // | || [B.2] DOC_S1A   ||
//   Parameters: t - active *testing.T.                                                                              // | || [B.2] DOC_S1B   ||
//   Returns: none.                                                                                                  // | || [B.2] DOC_S1C   ||
//   Invariants: Zero network egress and zero mutations to live `.links/`.                                           // | || [B.2] DOC_S1D   ||
//   DAR: [E-LANG-0302 | Rollback] if compiled binary fails its own offline self-test.                               // | || [B.2] DOC_S1E   ||
func checkSysAlwaysPass(t *testing.T) {                                                                              // | || [B.2] FN_S1     ||
    t.Helper()                                                                                                       // | || [B.2] S1_HLP    ||
    bin := buildSyncLinksBin(t)                                                                                      // | || [B.2] S1_BIN    ||
    out, err := exec.Command(bin, "--self-test").CombinedOutput()                                                    // | || [B.2] S1_RUN    ||
    if err != nil {                                                                                                  // | || [B.2] S1_ERR    ||
        t.Fatalf("sync_links --self-test failed: %v\n%s", err, string(out))                                          // | || [B.2] S1_EF     ||
    }                                                                                                                // | || [B.2] S1_END    ||
    if !strings.Contains(strings.ToUpper(string(out)), "PASS") &&                                                    // | || [B.2] S1_OK1    ||
        !strings.Contains(strings.ToUpper(string(out)), "PROCEED") &&                                                // | || [B.2] S1_OK2    ||
        !strings.Contains(strings.ToUpper(string(out)), "OK") {                                                      // | || [B.2] S1_OK3    ||
        t.Fatalf("sync_links --self-test missing pass marker: %s", string(out))                                      // | || [B.2] S1_OKE    ||
    }                                                                                                                // | || [B.2] S1_OKF    ||
}                                                                                                                    // | || [B.2] FN_S1E    ||
// checkSysNeverFail proves unknown flags and non-git repo roots exit non-zero cleanly.                              // | || [B.2] DOC_S2A   ||
//   Parameters: t - active *testing.T.                                                                              // | || [B.2] DOC_S2B   ||
//   Returns: none.                                                                                                  // | || [B.2] DOC_S2C   ||
//   Invariants: Unknown CLI flags MUST return non-zero exit code without panic or crash.                            // | || [B.2] DOC_S2D   ||
//   DAR: [E-LANG-0304 | Halt] guards fail-closed CLI flag parsing.                                                  // | || [B.2] DOC_S2E   ||
func checkSysNeverFail(t *testing.T) {                                                                               // | || [B.2] FN_S2     ||
    t.Helper()                                                                                                       // | || [B.2] S2_HLP    ||
    bin := buildSyncLinksBin(t)                                                                                      // | || [B.2] S2_BIN    ||
    if err := exec.Command(bin, "--no-such-flag-xyz").Run(); err == nil {                                            // | || [B.2] S2_BAD    ||
        t.Fatal("expected sync_links to reject unknown CLI flag")                                                    // | || [B.2] S2_BADE   ||
    }                                                                                                                // | || [B.2] S2_BADF   ||
    nonGit := t.TempDir()                                                                                            // | || [B.2] S2_NG     ||
    if err := exec.Command(bin, "--check", "--repo-root", nonGit).Run(); err == nil {                                // | || [B.2] S2_NG2    ||
        t.Fatal("expected --check to fail on non-git TempDir")                                                       // | || [B.2] S2_NGE    ||
    }                                                                                                                // | || [B.2] S2_NGF    ||
}                                                                                                                    // | || [B.2] FN_S2E    ||
// checkSysInvariants runs 8 concurrent BuildAtlasFiles workers under -race cleanly.                                 // | || [B.2] DOC_S3A   ||
//   Parameters: t - active *testing.T.                                                                              // | || [B.2] DOC_S3B   ||
//   Returns: none.                                                                                                  // | || [B.2] DOC_S3C   ||
//   Invariants: Zero shared mutable state; all 8 workers produce byte-identical MANIFEST.json.                      // | || [B.2] DOC_S3D   ||
//   DAR: [E-LANG-0302 | Rollback] on data race or concurrent output divergence.                                     // | || [B.2] DOC_S3E   ||
func checkSysInvariants(t *testing.T) {                                                                              // | || [B.2] FN_S3     ||
    t.Helper()                                                                                                       // | || [B.2] S3_HLP    ||
    entries := common.BuildSyntheticEntries()                                                                        // | || [B.2] S3_EN     ||
    fn, tl := common.BuildSubmoduleEntries()                                                                         // | || [B.2] S3_SUB    ||
    base, err := atlas.BuildAtlasFiles(entries, fn, tl, "fn1111111111", "tl2222222222")                              // | || [B.2] S3_BS     ||
    if err != nil {                                                                                                  // | || [B.2] S3_BE     ||
        t.Fatalf("baseline BuildAtlasFiles failed: %v", err)                                                         // | || [B.2] S3_BF     ||
    }                                                                                                                // | || [B.2] S3_BFI    ||
    var wg sync.WaitGroup                                                                                            // | || [B.2] S3_WG     ||
    errs := make(chan error, sysBurstWorkers)                                                                        // | || [B.2] S3_CH     ||
    for i := 0; i < sysBurstWorkers; i++ {                                                                           // | || [B.2] S3_LP     ||
        wg.Add(1)                                                                                                    // | || [B.2] S3_AD     ||
        go func() {                                                                                                  // | || [B.2] S3_GO     ||
            defer wg.Done()                                                                                          // | || [B.2] S3_DN     ||
            got, bErr := atlas.BuildAtlasFiles(                                                                      // | || [B.2] S3_RUN    ||
                entries, fn, tl, "fn1111111111", "tl2222222222")                                                     // | || [B.2] S3_RUN2   ||
            if bErr != nil {                                                                                         // | || [B.2] S3_E1     ||
                errs <- bErr                                                                                         // | || [B.2] S3_E1S    ||
                return                                                                                               // | || [B.2] S3_E1R    ||
            }                                                                                                        // | || [B.2] S3_E1F    ||
            if !bytes.Equal(base.Files["MANIFEST.json"], got.Files["MANIFEST.json"]) {                               // | || [B.2] S3_CMP    ||
                errs <- errSysSuiteFault                                                                             // | || [B.2] S3_CS     ||
            }                                                                                                        // | || [B.2] S3_CF     ||
        }()                                                                                                          // | || [B.2] S3_GOE    ||
    }                                                                                                                // | || [B.2] S3_LPE    ||
    wg.Wait()                                                                                                        // | || [B.2] S3_WT     ||
    close(errs)                                                                                                      // | || [B.2] S3_CL     ||
    for e := range errs {                                                                                            // | || [B.2] S3_EL     ||
        t.Fatalf("concurrent BuildAtlasFiles worker failed: %v", e)                                                  // | || [B.2] S3_EF     ||
    }                                                                                                                // | || [B.2] S3_ELE    ||
}                                                                                                                    // | || [B.2] FN_S3E    ||
// checkSysEmergence creates an isolated temp git repo & runs sync_links write then --check.                         // | || [B.2] DOC_S4A   ||
//   Parameters: t - active *testing.T.                                                                              // | || [B.2] DOC_S4B   ||
//   Returns: none.                                                                                                  // | || [B.2] DOC_S4C   ||
//   Invariants: Operates strictly inside an isolated temp git repository with zero network access.                  // | || [B.2] DOC_S4D   ||
//   DAR: [E-LANG-0302 | Rollback] on end-to-end git-index sync or --check regression.                               // | || [B.2] DOC_S4E   ||
func checkSysEmergence(t *testing.T) {                                                                               // | || [B.2] FN_S4     ||
    t.Helper()                                                                                                       // | || [B.2] S4_HLP    ||
    bin := buildSyncLinksBin(t)                                                                                      // | || [B.2] S4_BIN    ||
    repo := common.WriteTempRepoTree(t, map[string]string{                                                           // | || [B.2] S4_RP     ||
        "README.md":                  "# Isolated Temp Repo\n",                                                      // | || [B.2] S4_F1     ||
        "AGENTS.md":                  "# Contract\n",                                                                // | || [B.2] S4_F2     ||
        "FaithNet/README.md":         "# FaithNet Stub\n",                                                           // | || [B.2] S4_F3     ||
        "Tenebris-and-Lux/README.md": "# Cornerstone Stub\n",                                                        // | || [B.2] S4_F4     ||
    })                                                                                                               // | || [B.2] S4_RPE    ||
    gitDirs := []string{                                                                                             // | || [B.2] S4_DIRS   ||
        repo, filepath.Join(repo, "FaithNet"), filepath.Join(repo, "Tenebris-and-Lux"),                              // | || [B.2] S4_DIR2   ||
    }                                                                                                                // | || [B.2] S4_DIR3   ||
    for _, dir := range gitDirs {                                                                                    // | || [B.2] S4_DLP    ||
        for _, args := range [][]string{                                                                             // | || [B.2] S4_GLP    ||
            {"init", "-q"}, {"config", "user.email", "test@local"},                                                  // | || [B.2] S4_G1     ||
            {"config", "user.name", "Test"}, {"add", "."}, {"commit", "-q", "-m", "seed"},                           // | || [B.2] S4_G2     ||
        } {                                                                                                          // | || [B.2] S4_G3     ||
            c := exec.Command("git", args...)                                                                        // | || [B.2] S4_GC     ||
            c.Dir = dir                                                                                              // | || [B.2] S4_GD     ||
            if out, err := c.CombinedOutput(); err != nil {                                                          // | || [B.2] S4_GR     ||
                t.Fatalf("git %v failed: %v\n%s", args, err, string(out))                                            // | || [B.2] S4_GE     ||
            }                                                                                                        // | || [B.2] S4_GF     ||
        }                                                                                                            // | || [B.2] S4_GLPE   ||
    }                                                                                                                // | || [B.2] S4_DLPE   ||
    if out, err := exec.Command(bin, "--repo-root", repo).CombinedOutput(); err != nil {                             // | || [B.2] S4_SYN    ||
        t.Fatalf("sync_links write failed: %v\n%s", err, string(out))                                                // | || [B.2] S4_SYE    ||
    }                                                                                                                // | || [B.2] S4_SYF    ||
    cmdChk := exec.Command(bin, "--check", "--repo-root", repo)                                                      // | || [B.2] S4_CHKC   ||
    if out, err := cmdChk.CombinedOutput(); err != nil {                                                             // | || [B.2] S4_CHK    ||
        t.Fatalf("sync_links --check failed: %v\n%s", err, string(out))                                              // | || [B.2] S4_CHE    ||
    }                                                                                                                // | || [B.2] S4_CHF    ||
}                                                                                                                    // | || [B.2] FN_S4E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// ||   + - [ B.3: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.3] WHY       ||
// ||   : For Everyday Builders: Compiles and runs the actual `sync_links` binary in a throwaway git repo end-to-end.   : || [B.3] HUMAN     ||
// ||   : For Intermediate Developers: Covers `--self-test`, bad flags, non-git refusal, 8-worker `-race` bursts, and   : || [B.3] INTERMED  ||
// ||   :   full temp-repo write -> `--check` verification without ever touching tracked `.links/`.                     : || [B.3] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Stage-4 Clean Water Filter system body proving binary compilation,      : || [B.3] ENGINE    ||
// ||   :   CLI error boundaries, and thread-safe deterministic atlas construction offline.                             : || [B.3] ENGINE+   ||
// ||   : @body_contract class=go_body.pkg | archetype=verification_probe.go_system | zero_deps=true | cgo=false        : || [B.3] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=2 | groups=2                 : || [B.3] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.3] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Links System QA Bench   | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Stage-4 System Bench (class=go_audit.pkg | A.0 -> A.1..A.6 | AUDIT --> CLOSING) ]-----------+ || [REQ] A.0 INDEX ||
// || | - [class]   go_audit.pkg : Stage-4 Clean Water system bench (`TestLinksSysSec1..4`) for `infra/links`.          | || [A.0] HOST_CLS  ||
// || | - [A.1]     [MIN/REQ] [VERIFY]   Always Pass  : `verifySysSuiteCalipers` & `TestLinksSysSec1AlwaysPass`.        | || [A.0] STEP_1    ||
// || | - [A.2]     [MIN/REQ] [VALIDATE] Never Fail   : `PreflightSysSuite` & `TestLinksSysSec2NeverFail`.              | || [A.0] STEP_2    ||
// || | - [A.3]     [STD]     [ASSERT]   Signal Triad : `TestLinksSysSec3Invariants` (8-worker `-race`) & `DAR_MAP`.    | || [A.0] STEP_3    ||
// || | - [A.4]     [STD]     [EMERGE]   Git Repo CLI : `TestLinksSysSec4Emergence` running temp git sync & `--check`.  | || [A.0] STEP_4    ||
// || | - [A.5]     [MIN/REQ] [PROOF]    Proof Sheet  : Executable 16B `buildSysProofSheet` ahead of Block 5.           | || [A.0] STEP_5    ||
// || | - [A.6]     [MIN/REQ] [WHY]      Tri-Aud/Seal : Everyday/Intermediate/Systems WHY & `@audit_contract`.          | || [A.0] STEP_6    ||
// || | T4 Tripwires: +1:PROCEED | 0:AWAIT | -1:ROLLBACK | NULL:HALT (non-destructive self_audit bench).                | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Calipers & Compiled `--self-test`) | Z=0 ALWAYS_PASS ]---------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Checks Stage-4 calipers (`8` workers) and runs `TestLinksSysSec1AlwaysPass` on compiled CLI.        | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Thin Block 4 test hook keeps binary compilation & assertions cleanly inside Block 3.                | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Delegates directly to Block 3 `checkSysAlwaysPass(t)` after readiness verification.                 | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Calipers & Section 1 Test Hook ([MIN/REQ]) ]------------------------------------------------------- | || [A.1.1] S1_FN   ||
// || | - - [ Group A.1.1.a: verifySysSuiteCalipers & TestLinksSysSec1AlwaysPass ] - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
// verifySysSuiteCalipers verifies Rev 5, worker burst count 8 & DAR error pins.                                     // | || [A.1] DOC_VC1   ||
//   Parameters: none.                                                                                               // | || [A.1] DOC_VC2   ||
//   Returns: true when Stage-4 suite pins hold.                                                                     // | || [A.1] DOC_VC3   ||
//   Invariants: Pure O(1) check with zero disk writes.                                                              // | || [A.1] DOC_VC4   ||
//   DAR: [E-LANG-0304 | Halt] trips on burst worker count drift.                                                    // | || [A.1] DOC_VC5   ||
func verifySysSuiteCalipers() bool {                                                                                 // | || [A.1] FN_VC     ||
    return sysSuiteInterfaceRev == 5 && sysBurstWorkers >= 4 && sysBurstWorkers <= 16 &&                             // | || [A.1] VC_1      ||
        sysBurstWorkers == 8 && sysErrOk == 0 && sysErrTripwire == 2                                               // ==| || [A.1] VC_2      ||
}                                                                                                                    // | || [A.1] FN_VCE    ||
// TestLinksSysSec1AlwaysPass runs Stage-4 Section 1 compiled sync_links --self-test verification.                   // | || [A.1] DOC_T1A   ||
//   Parameters: t - Go test runner context.                                                                         // | || [A.1] DOC_T1B   ||
//   Returns: none.                                                                                                  // | || [A.1] DOC_T1C   ||
//   Invariants: Compiles binary into t.TempDir(); never touches live `.links/`.                                     // | || [A.1] DOC_T1D   ||
//   DAR: [E-LANG-0302 | Rollback] on compiled binary self-test failure.                                             // | || [A.1] DOC_T1E   ||
func TestLinksSysSec1AlwaysPass(t *testing.T) {                                                                      // | || [A.1] FN_T1     ||
    if !IsSysSuiteReady() {                                                                                          // | || [A.1] T1_RDY    ||
        t.Fatal("links system suite failed readiness check")                                                         // | || [A.1] T1_ERR    ||
    }                                                                                                                // | || [A.1] T1_END    ||
    checkSysAlwaysPass(t)                                                                                            // | || [A.1] T1_RUN    ||
}                                                                                                                    // | || [A.1] FN_T1E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Preflight & Bad-Flag Refusal) | Z=0 NEVER_FAIL ]--------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Runs `PreflightSysSuite` and `TestLinksSysSec2NeverFail` verifying CLI rejects bad flags/repos.     | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures CLI fails closed instead of writing partial catalogs on invalid inputs.                     | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Delegates directly to Block 3 `checkSysNeverFail(t)`.                                               | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Preflight & Section 2 Test Hook ([MIN/REQ]) ]------------------------------------------------------ | || [A.2.1] S2_FN   ||
// || | - - [ Group A.2.1.a: PreflightSysSuite & TestLinksSysSec2NeverFail ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
// PreflightSysSuite validates Stage-4 calipers, common workbench & internal/atlas readiness.                        // | || [A.2] DOC_PF1   ||
//   Parameters: none.                                                                                               // | || [A.2] DOC_PF2   ||
//   Returns: sysProceed when prerequisites hold, else sysHalt.                                                      // | || [A.2] DOC_PF3   ||
//   Invariants: Zero filesystem writes.                                                                             // | || [A.2] DOC_PF4   ||
//   DAR: [E-LANG-0304 | Halt] stops broken Stage-4 runs fail-closed.                                                // | || [A.2] DOC_PF5   ||
func PreflightSysSuite() sysStatus {                                                                                 // | || [A.2] FN_PF     ||
    if !verifySysSuiteCalipers() || !common.IsCommonReady() || !atlas.IsCollectReady() {                             // | || [A.2] PF_CK     ||
        return sysHalt                                                                                               // | || [A.2] PF_HL     ||
    }                                                                                                                // | || [A.2] PF_END    ||
    return sysProceed                                                                                              // ==| || [A.2] PF_OK     ||
}                                                                                                                    // | || [A.2] FN_PFE    ||
// TestLinksSysSec2NeverFail runs Stage-4 Section 2 bad-flag and non-git refusal checks.                             // | || [A.2] DOC_T2A   ||
//   Parameters: t - Go test runner context.                                                                         // | || [A.2] DOC_T2B   ||
//   Returns: none.                                                                                                  // | || [A.2] DOC_T2C   ||
//   Invariants: Strictly isolated in t.TempDir(); `-race` clean.                                                    // | || [A.2] DOC_T2D   ||
//   DAR: [E-LANG-0304 | Halt] on CLI open-failure.                                                                  // | || [A.2] DOC_T2E   ||
func TestLinksSysSec2NeverFail(t *testing.T) {                                                                       // | || [A.2] FN_T2     ||
    checkSysNeverFail(t)                                                                                             // | || [A.2] T2_RUN    ||
}                                                                                                                    // | || [A.2] FN_T2E    ||
// || | Bounds   : min/max/parity calipers verified non-destructively (rev=5, zero live writes, -race clean)            | || [A.2] BOUNDS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Signal Triad, DAR_MAP & 8-Worker `-race` Burst | Z=0 ASSERTIONS ]-----------------+ || [A.3] ASSERT    ||
// || | DOC: WHAT - Runs `TestLinksSysSec3Invariants` executing 8 concurrent `BuildAtlasFiles` goroutines under `-race`.| || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Proves zero hidden package-global races during concurrent atlas assembly.                           | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Thin `Test*` hook delegating to Block 3 `checkSysInvariants(t)`.                                    | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Invariant Hook & DAR_MAP ([STD]) ]----------------------------------------------------------------- | || [A.3.1] S3_FN   ||
// || | - - [ Group A.3.1.a: TestLinksSysSec3Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
// || | Signal (+1:CLEAR) : Binary builds, CLI passes & 8-worker `-race` burst is byte-identical                        | || [A.3] CLEAR     ||
// || | Tripwire (NULL)   : Halt fail-closed on CLI flag acceptance bug or data race                                    | || [A.3] TRIPWIRE  ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Stage-4 Links Signal Semantics                      | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=bin[E-LANG-0302]@R20 | A.2=cli[0304]@R10 | A.3=race[0302]@R15 | A.4=git[0302]@R5                 | || [A.3] DAR_MAP   ||
// TestLinksSysSec3Invariants runs Stage-4 Section 3 8-worker concurrent BuildAtlasFiles checks.                     // | || [A.3] DOC_T3A   ||
//   Parameters: t - Go test runner context.                                                                         // | || [A.3] DOC_T3B   ||
//   Returns: none.                                                                                                  // | || [A.3] DOC_T3C   ||
//   Invariants: Zero shared mutable globals; `-race` clean.                                                         // | || [A.3] DOC_T3D   ||
//   DAR: [E-LANG-0302 | Rollback] on concurrent byte divergence or data race.                                       // | || [A.3] DOC_T3E   ||
func TestLinksSysSec3Invariants(t *testing.T) {                                                                      // | || [A.3] FN_T3     ||
    checkSysInvariants(t)                                                                                            // | || [A.3] T3_RUN    ||
}                                                                                                                    // | || [A.3] FN_T3E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - End-to-End Temp Git Repository Sync | Z=0 EMERGENCE ]-----------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Runs `TestLinksSysSec4Emergence` executing compiled `sync_links` on an isolated temp git repo.      | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Certifies full binary + git-index + `.links/` round-trip works end-to-end offline.                  | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Thin `Test*` hook delegating to Block 3 `checkSysEmergence(t)`.                                     | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Emergence Test Hook ([STD]) ]---------------------------------------------------------------------- | || [A.4.1] S4_FN   ||
// || | - - [ Group A.4.1.a: TestLinksSysSec4Emergence ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
// TestLinksSysSec4Emergence runs Stage-4 Section 4 isolated git-repo write + --check test.                          // | || [A.4] DOC_T4A   ||
//   Parameters: t - Go test runner context.                                                                         // | || [A.4] DOC_T4B   ||
//   Returns: none.                                                                                                  // | || [A.4] DOC_T4C   ||
//   Invariants: Confined strictly to t.TempDir(); zero mutations to live repository.                                // | || [A.4] DOC_T4D   ||
//   DAR: [E-LANG-0302 | Rollback] on end-to-end git sync/check failure.                                             // | || [A.4] DOC_T4E   ||
func TestLinksSysSec4Emergence(t *testing.T) {                                                                       // | || [A.4] FN_T4     ||
    checkSysEmergence(t)                                                                                             // | || [A.4] T4_RUN    ||
}                                                                                                                    // | || [A.4] FN_T4E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 16-Byte Stage-4 Proof Sheet | Z=0 PROOF_SHEET ]-------------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes Stage-4 readiness into one 16-byte `sysProofSheet` POD ahead of Block 5 Closing.        | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Stage-4 system suites symmetric with Option A production Proof Sheets.                        | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates calipers + preflight once (1x) cleanly in memory.                                         | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Executable 16B Proof Sheet Constructor ([MIN/REQ]) ]----------------------------------------------- | || [A.5.1] PS_FN   ||
// || | - - [ Group A.5.1.a: buildSysProofSheet ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
// buildSysProofSheet synthesizes Stage-4 calipers and preflight status into a 16B POD.                              // | || [A.5] DOC_PS1   ||
//   Parameters: none.                                                                                               // | || [A.5] DOC_PS2   ||
//   Returns: sysProofSheet with EarnedBaton=0x01 when Valid and Sound.                                              // | || [A.5] DOC_PS3   ||
//   Invariants: Zero filesystem writes.                                                                             // | || [A.5] DOC_PS4   ||
//   DAR: Populates EscalationCode=sysErrTripwire on Halt.                                                           // | || [A.5] DOC_PS5   ||
func buildSysProofSheet() sysProofSheet {                                                                            // | || [A.5] FN_PS     ||
    s1 := sysHalt                                                                                                    // | || [A.5] PS_S1     ||
    if verifySysSuiteCalipers() {                                                                                    // | || [A.5] PS_C1     ||
        s1 = sysProceed                                                                                              // | || [A.5] PS_P1     ||
    }                                                                                                                // | || [A.5] PS_F1     ||
    s2 := PreflightSysSuite()                                                                                        // | || [A.5] PS_S2     ||
    ps := sysProofSheet{                                                                                             // | || [A.5] PS_LIT0   ||
        Sec1Verify: int8(s1), Sec2Validate: int8(s2), Sec3Triad: int8(s2), Sec4Emerge: int8(s2),                     // | || [A.5] PS_LIT    ||
    }                                                                                                                // | || [A.5] PS_LIT1   ||
    if s1 == sysProceed && s2 == sysProceed {                                                                        // | || [A.5] PS_OK     ||
        ps.EarnedBaton = 0x01                                                                                        // | || [A.5] PS_BTN    ||
        ps.CriteriaMask = 0x000F                                                                                     // | || [A.5] PS_MSK    ||
        ps.Validity = 1                                                                                              // | || [A.5] PS_VAL    ||
        ps.Soundness = 1                                                                                             // | || [A.5] PS_SND    ||
        ps.T4Verdict = int8(sysProceed)                                                                              // | || [A.5] PS_T4     ||
        return ps                                                                                                    // | || [A.5] PS_RET1   ||
    }                                                                                                                // | || [A.5] PS_OFI    ||
    ps.EscalationCode = sysErrTripwire                                                                               // | || [A.5] PS_ESC    ||
    ps.T4Verdict = int8(sysHalt)                                                                                     // | || [A.5] PS_HT4    ||
    return ps                                                                                                        // | || [A.5] PS_RET2   ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Proves the compiled `sync_links` binary runs safely on a throwaway git repository.     : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Hosts thin `TestLinksSysSec1..4` entrypoints verifying compiled CLI exit codes,  : || [A.6] INTERMED  ||
// ||   :   8-worker `-race` determinism, and temp git-repo round-trip cleanly offline.                                 : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Stage-4 Clean Water Filter system bench aligned 1:1 with 16B Proof POD. : || [A.6] ENGINE    ||
// ||   : @audit_contract class=go_audit.pkg | archetype=go_pkg_qa | domain=tests | subsystems=3                        : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=calipers | validate=go_test_race | self_audit=true | four_sections=true               : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ live_assertions=true | proof_sheet=true | dar_table=true | dar_cell=true                     : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ signal_triad=true | t4_tripwires=true | bounds_checked=true | non_destructive=true           : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=5 | groups=5                : || [A.6] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=go_closing.pkg | role=system_test_suite | AUDIT --> CLOSING) | Z=0 T4 PORT ]------+ || [C.0] INDEX     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & Readiness : `buildSysFlightCard`, `IsSysSuiteReady`, `SysSuiteStatusLabel`.  | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors   : `projectSysRailLabel` & 4 safe-stop T4 Stage-4 positions.        | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Suite Seal       : `sysSuiteModuleID`, `sysSuiteSealed` & Block 4 A.5 proof ref.    | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate      : `canCommitSysSuite` & verified `@closing_contract`.              | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rdKey: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.      | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Stage-4 Flight Card & Readiness Probes | Z=0 EXEC ]--------------------------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `buildSysProofSheet` once (1x) and stamps `sysFlightCard` cleanly.                     | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Stage-4 suite readiness gates symmetric with every Option A production Go package.            | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `buildSysFlightCard` & `IsSysSuiteReady` consume Block 4 `buildSysProofSheet` cleanly.              | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Suite Flight Card & Readiness Handshake ([MIN/REQ]) ]----------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Suite Readiness & Flight Card ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
// buildSysFlightCard populates a sysFlightCard once (1x) from Block 4 A.5 Proof Sheet.                              // | || [C.1] DOC_FC1   ||
//   Parameters: cfg - optional pointer to sysCfg.                                                                   // | || [C.1] DOC_FC2   ||
//   Returns: sysFlightCard with BatonMask=0x01 strictly when EarnedBaton != 0.                                      // | || [C.1] DOC_FC3   ||
//   Invariants: Evaluates buildSysProofSheet once (1x); zero double preflight.                                      // | || [C.1] DOC_FC4   ||
//   DAR: Carries EscalationCode for [E-LANG-0302 | Rollback] or [E-LANG-0304 | Halt].                               // | || [C.1] DOC_FC5   ||
func buildSysFlightCard(cfg *sysCfg) sysFlightCard {                                                                 // | || [C.1] FN_FC     ||
    ps := buildSysProofSheet()                                                                                       // | || [C.1] FC_GATE   ||
    card := sysFlightCard{                                                                                           // | || [C.1] FC_LIT    ||
        DarCode: uint32(ps.EscalationCode), MacroCPI: ps.Sec2Validate, MicroSI: ps.T4Verdict,                        // | || [C.1] FC_DAR    ||
    }                                                                                                                // | || [C.1] FC_END    ||
    if ps.EarnedBaton != 0 {                                                                                         // | || [C.1] FC_IFOK   ||
        card.BatonMask = 0x01                                                                                        // | || [C.1] FC_BATON  ||
        if cfg != nil {                                                                                              // | || [C.1] FC_CFG    ||
            card.Resolved = *cfg                                                                                     // | || [C.1] FC_RES    ||
        }                                                                                                            // | || [C.1] FC_CFGE   ||
    }                                                                                                                // | || [C.1] FC_ENDIF  ||
    return card                                                                                                      // | || [C.1] FC_RET    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
// IsSysSuiteReady returns true when buildSysProofSheet earns a non-zero baton (1x).                                 // | || [C.1] DOC_RDY1  ||
//   Parameters: none.                                                                                               // | || [C.1] DOC_RDY2  ||
//   Returns: true when EarnedBaton != 0 and canCommitSysSuite holds.                                                // | || [C.1] DOC_RDY3  ||
//   Invariants: Non-panicking O(1) readiness probe.                                                                 // | || [C.1] DOC_RDY4  ||
//   DAR: Returns false on [E-LANG-0304 | Halt] preflight failure.                                                   // | || [C.1] DOC_RDY5  ||
func IsSysSuiteReady() bool {                                                                                        // | || [C.1] FN_RDY    ||
    card := buildSysFlightCard(nil)                                                                                  // | || [C.1] RDY_CRD   ||
    return canCommitSysSuite(card) && projectSysRailLabel(card) != "TRIP:HALT"                                       // | || [C.1] RDY_RET   ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
// SysSuiteStatusLabel returns "READY" or "UNAVAILABLE" for Stage-4 startup diagnostics.                             // | || [C.1] DOC_STS1  ||
//   Parameters: none.                                                                                               // | || [C.1] DOC_STS2  ||
//   Returns: "READY" on earned baton, else "UNAVAILABLE".                                                           // | || [C.1] DOC_STS3  ||
//   Invariants: Pure status formatter with zero side effects.                                                       // | || [C.1] DOC_STS4  ||
//   DAR: Emits "UNAVAILABLE" whenever [E-LANG-0304 | Halt] trips.                                                   // | || [C.1] DOC_STS5  ||
func SysSuiteStatusLabel() string {                                                                                  // | || [C.1] FN_STS    ||
    if IsSysSuiteReady() {                                                                                           // | || [C.1] STS_CHK   ||
        return "READY"                                                                                               // | || [C.1] STS_OK    ||
    }                                                                                                                // | || [C.1] STS_END   ||
    return "UNAVAILABLE"                                                                                             // | || [C.1] STS_BAD   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects Stage-4 proof onto 4 safe-stop T4 positions and Macro/Micro rails.                         | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe stopping routes any CLI or concurrency failure straight to its exact Stage-4 check.            | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Non-`+1:PROCEED` outcomes reverse-walk `Closing <-- Audit <-- Body` cleanly.                        | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Double-Rail Walk ([MIN/REQ]) ]---------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits & Reverse-Walk Rails ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Compiled `sync_links` CLI, temp git sync & 8-worker `-race` burst pass cleanly )    | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Nil fallback readiness probe resting cleanly at 0:AWAIT )                           | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Binary build, `--self-test`, or concurrent burst fails `go test -race` )            | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Unknown CLI flag accepted or non-git guard bypassed fail-closed )                   | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
// projectSysRailLabel projects a sysFlightCard onto its Double-Rail posture label string.                           // | || [C.2] DOC_PRL1  ||
//   Parameters: card - value copy of sysFlightCard.                                                                 // | || [C.2] DOC_PRL2  ||
//   Returns: "CLEAR:PROCEED", "CLEAR:AWAIT", "THROW:ROLLBACK", or "TRIP:HALT".                                      // | || [C.2] DOC_PRL3  ||
//   Invariants: Pure total function over (MacroCPI, MicroSI).                                                       // | || [C.2] DOC_PRL4  ||
//   DAR: Maps [E-LANG-0304 | Halt] -> "TRIP:HALT", [E-LANG-0302 | Rollback] -> "THROW:ROLLBACK".                    // | || [C.2] DOC_PRL5  ||
func projectSysRailLabel(card sysFlightCard) string {                                                                // | || [C.2] FN_PRL    ||
    if card.MacroCPI <= 0 || card.MicroSI <= int8(sysHalt) {                                                         // | || [C.2] PRL_H     ||
        return "TRIP:HALT"                                                                                           // | || [C.2] PRL_HR    ||
    }                                                                                                                // | || [C.2] PRL_HE    ||
    if card.MicroSI == int8(sysRollback) {                                                                           // | || [C.2] PRL_R     ||
        return "THROW:ROLLBACK"                                                                                      // | || [C.2] PRL_RR    ||
    }                                                                                                                // | || [C.2] PRL_RE    ||
    if card.MicroSI == int8(sysAwait) {                                                                              // | || [C.2] PRL_A     ||
        return "CLEAR:AWAIT"                                                                                         // | || [C.2] PRL_AR    ||
    }                                                                                                                // | || [C.2] PRL_AE    ||
    return "CLEAR:PROCEED"                                                                                         // ==| || [C.2] PRL_PR    ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Suite Seal & Proof Card Reference | Z=0 RECORD ]------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `sysSuiteModuleID` matching Block 1 `@id` and `sysSuiteSealed` baton constant.            | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives Track 7 `omnicheck` and `infra/omni` one uniform identity across all 4 Clean Water stages.    | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` cleanly.                         | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Suite Identity Constant & Earned Baton ([MIN/REQ]) ]----------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Suite ID & Sealed Baton ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
const sysSuiteModuleID string = "omnicode.track7.infra.links.tests.system"                                           // | || [C.3] SEAL_ID   ||
const sysSuiteSealed uint32 = 1                                                                                    // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Suite Commit Gate & @closing_contract | Z=0 COMMIT ]-----------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law via `canCommitSysSuite` and declares `@closing_contract`.                       | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Ensures Stage-4 readiness clears ONLY when Block 4 Proof Sheet earned a non-zero baton.             | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Pure O(1) Commit Law predicate invoked by `IsSysSuiteReady()`.                                      | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate ([STD]) ]--------------------------------------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On / Rest Predicate ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
// canCommitSysSuite returns true strictly when card satisfies Stage-4 Commit Law invariants.                        // | || [C.4] DOC_CAN1  ||
//   Parameters: card - value copy of sysFlightCard.                                                                 // | || [C.4] DOC_CAN2  ||
//   Returns: true iff Sealed==1, BatonMask!=0, DarCode==0, MacroCPI>0, MicroSI>=0 & pad==0.                         // | || [C.4] DOC_CAN3  ||
//   Invariants: Pure O(1) Commit Law predicate; never mutates state.                                                // | || [C.4] DOC_CAN4  ||
//   DAR: Refusal fails readiness check cleanly.                                                                     // | || [C.4] DOC_CAN5  ||
func canCommitSysSuite(card sysFlightCard) bool {                                                                    // | || [C.4] FN_CAN    ||
    return sysSuiteSealed == 1 && sysSuiteModuleID != "" &&                                                          // | || [C.4] CAN_SLD   ||
        card.BatonMask != 0 && card.DarCode == 0 &&                                                                  // | || [C.4] CAN_BTN   ||
        card.MacroCPI > 0 && card.MicroSI >= int8(sysAwait) && card.Reserved == 0                                  // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL back to Block 1 ruler.      | || [C.4] CMT_LAW   ||
// || | @closing_contract class=go_closing.pkg | archetype=go_closing_port | role=library_package                       | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=pkg_exec | flight_card=true | readiness_probe=true | module_id=true                | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ zero_deps=true | cgo=false | no_leak=true | audience=tri | schema_tier=standard              | || [C.4] CONTR_5   ||
// || | @closing_contract+ subsections=4 | groups=4                                                                     | || [C.4] CONTR_6   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Closes the end-to-end binary verification proving `sync_links` runs cleanly offline.   : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Crowns all 4 Clean Water stages (`functional -> unit -> integrated -> system`)   : || [C.5] INTERMED  ||
// ||   :   inside the strictly siloed `infra/links` module under `go test -count=1 -race`.                             : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Stage-4 Clean Water Filter Block 5 port publishing `sysSuiteModuleID`,  : || [C.5] ENGINE    ||
// ||   :   `sysSuiteSealed`, `sysFlightCard` & derived ALGO-02 V2 3rd key cleanly.                                     : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Compiled binary, temp git sync & 8-worker `-race` burst pass cleanly.      : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Fallback readiness check holds calmly at rest with zero repo writes.       : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Binary build, CLI self-test, or concurrency drift fails `go test -race`.   : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Invalid CLI flag accepted or broken preflight fails closed immediately.    : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Isaiah 41:17 (open:WEB) [C76.4[---00]]                                                   : || [C.5] 3RD_KEY   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
