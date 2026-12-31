// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | OPEN-SOURCE-ERA HERMETIC TEST FIXTURES | [Z:+1] METADATA || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [REQ] M.0 INDEX ||
// || | - [M.1..M.3] [MIN/REQ] Identity & Lifecycle : Project, file, @id, @group, @layer, bounded @archetype & dates.   | || [M.0] ITEM_1    ||
// || | - [M.4..M.6] [MIN/REQ] Role, Chassis & Seams: System, role, maturity, 0-dep Go 1.26 stdlib chassis & seams.     | || [M.0] ITEM_2    ||
// || | - [M.7]      [MIN/REQ] Triadic V2 Seal      : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96.      | || [M.0] ITEM_3    ||
// || | - [M.8]      [STD]     Tri-Audience Purpose : Everyday Builders + Intermediate Devs + Senior/CPI-SI Agents.     | || [M.0] ITEM_4    ||
// || | - [M.9]      [STD]     @metadata_contract   : Block 1 handoff lock (`METADATA --> OPENING`) & schema tier.      | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | ---[ M.1.1: Project, File, Identity & Lifecycle Coordinates ([MIN/REQ]) ]-------------------------------------- | || [M.1.1] ID_LIFE ||
// || | - - [ Group M.1.1.a: Header Lineage & Bounded Go Identity Ontology ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.1.1.a   ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          omnicode/.[open-source-era]/tests/common/fixtures.go                                             | || [M.1] FILE      ||
// || | @id            omnicode.open_source_era.tests.common                                                            | || [M.2] ID        ||
// || | @group         omnicode.open_source_era                                                                         | || [M.2] GROUP     ||
// || | @layer         Clean Water Filter Shared Test Common - Hermetic Sandboxes, Mock Upstreams & CLI Capture         | || [M.2] LAYER     ||
// || | @archetype     go_pkg | operational | std_only | zero_deps | cgo_disabled | tier_1_working                      | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ go_vault_package ] | Option A 143+1 LF = 144 B | Go 1.26                              | || [M.2] ONTOLOGY  ||
// || | - - [ Group M.1.1.b: Version, Coordinate & Provenance ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.b   ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-29                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-29                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Go Seams ([MIN/REQ]) ]-------------------------------------- | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Open-Source-Era Continuity Router, BIOS Bridge & OmniCode MCP (`omni-era`)              | || [M.4] SYSTEM    ||
// || | @role          Supply Reusable Hermetic Sandboxes, Mock Cloud/Ollama Servers & CLI Capture for 4 Test Tiers     | || [M.4] ROLE      ||
// || | @maturity      Option A Living Schema (143+1 LF = 144 B; +1:STANDARD BlockUnit & WholeFile)                     | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Go 1.26.8 stdlib (`net/http/httptest`) | CGO_ENABLED=0 | zero live egress            | || [M.5] PROFILE   ||
// || | @scale         O(1) temp workspace provisioning + hermetic loopback httptest doubles across all 4 tiers         | || [M.5] SCALE     ||
// || | @format        go_vault_package                                                                                 | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-trit <=> Option A 143+1 LF = 144 B                                 | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=16 | IDEAL=64 | MAX=256                                                     | || [EXT] ENVELOPE  ||
// || | @tags          domain:tests class:go_metadata.pkg schema_tier:standard clean_water:common cgo:false             | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         in: omnicode/open_source_era/era | out: tests/{functional,unit,integrated,system}/               | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; 4-level Sub->Group).     | || [M.6] INVAR 1   ||
// || |                2. Strictly uses synthetic test secrets (`sk-test-FAKE...`) and loopback `httptest` servers.     | || [M.6] INVAR 2   ||
// || |                3. Never mutates real `.env`, live user `~/.config/opencode`, or live SQLite memory vaults.      | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv 1 Kings 8:51                                                                                   : || [Z:-1] KJV (0)  ||
// ||   :   "For they be thy people, and thine inheritance, which thou broughtest forth out of Egypt, from the midst    : || [Z:-1] KJV_TXT  ||
// ||   :   of the furnace of iron:" [C37.45[-0+--]]                                                                    : || [Z:-1] KJV_TXT2 ||
// ||   : @scripture_web Ezekiel 21:13                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "For there is a trial; and what if even the rod that condemns shall be no more? says the Lord Yahweh."      : || [Z:-1] WEB_TXT  ||
// ||   :   [C86.64[-+0-0]]                                                                                             : || [Z:-1] WEB_TXT2 ||
// ||   :   Coordinates: [C37.45[-0+--]] (1 Kings 8:51) | [C86.64[-+0-0]] (Ezekiel 21:13) dual-witness anchor           : || [Z:-1] ANCHOR   ||
// ||   : @principle     Clean hermetic fixtures prepare repeatable trials without touching live keys or networks.      : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:f823d1637bbcfde13b8a5d97:1cafb6dc37c7e5194cb76715f6b4a07005ae6836d085fe0d      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Builds safe temporary workspaces and simulated outage servers so every test runs     : || [M.8] HUMAN     ||
// ||   :     in milliseconds offline without ever touching your real files, keys, or internet connection.              : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Centralizes temp sandbox creation, mock cloud 429/503 servers, mock Ollama     : || [M.8] INTERMED  ||
// ||   :     servers, synthetic meminfo/dGPU files, and `CaptureCLI()` across all 4 Clean Water Filter test suites.    : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Zero-dep test fixture package (`tests/common`) keeping `functional`,  : || [M.8] ENGINE    ||
// ||   :     `unit`, `integrated`, and `system` suites focused cleanly on assertions under `go test -race`.            : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=go_metadata.pkg | modules=10 | tags=24 | seal=V2 | no_leak=true                  : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, hermetic fixture contract, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.  : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Hermetic Fixture Intake & PODs    | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Pkg/Doc | O.2 Stdlib | O.3 Pins/Host | O.4 Types/Proof | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Test Common Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]---------------+ || [REQ] O.0 INDEX ||
// || | - [class]  go_opening.pkg : Zero-dep Go 1.26 shared hermetic fixtures (`tests/common/fixtures.go`).             | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Package & GoDoc     : Package doc comment + `package common` inside Block 2.               | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Stdlib Firewall     : Go stdlib + local `omnicode/open_source_era/era` ONLY (zero CGO).    | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Pins & Test Secrets : Rev 5, width ladder, synthetic `TestSecretValue` & diagnostic codes. | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Types, Card & Proof : `HermeticEnv`, `BenchCapture`, `FixturesFlightCard` & 16B Proof.     | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Package Declaration & Dual-Audience GoDoc | Z=0 THRESHOLD ]--------------------------------------------+ || [O.1] PKG_DOC   ||
// || | DOC: WHAT - Declares `package common` reusable hermetic sandboxes, mock upstreams & CLI capture across 4 tiers. | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps all 4 Clean Water Filter suites dry, race-safe, and strictly offline with zero live mutations.| || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Keeps Block 1 pure comments and declares `package common` cleanly inside Block 2 `O.1`.             | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Package GoDoc & Declaration ([MIN/REQ]) ]---------------------------------------------------------- | || [O.1.1] PKG_STD ||
// || | - - [ Group O.1.1.a: Package Header Comment & Identifier ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
// Package common provides hermetic temp sandboxes, loopback mock cloud/Ollama servers, and                          // | || [O.1] DOC_PKG1  ||
// non-destructive CLI capture shared across all 4 Clean Water Filter test suites.                                   // | || [O.1] DOC_PKG2  ||
package common                                                                                                       // | || [O.1] PKG_DECL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-CGO & Zero-External-Dep Stdlib + Era Import Firewall | Z=0 FIREWALL ]-----------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Imports strictly Go stdlib testing/httptest plus local `omnicode/open_source_era/era`.              | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees zero third-party assertion libraries and zero external network dependencies.             | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Standard library `net/http/httptest` + `testing` + `era` hub only.                                  | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard Library & Local Hub Import Block ([MIN/REQ]) ]-------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Stdlib & `omnicode/open_source_era/era` Imports ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
import (                                                                                                             // | || [O.2] IMP_OPEN  ||
    "bytes"                                                                                                          // | || [O.2] STD_BYT   ||
    "encoding/json"                                                                                                  // | || [O.2] STD_JSON  ||
    "errors"                                                                                                         // | || [O.2] STD_ERR   ||
    "fmt"                                                                                                            // | || [O.2] STD_FMT   ||
    "net/http"                                                                                                       // | || [O.2] STD_HTTP  ||
    "net/http/httptest"                                                                                              // | || [O.2] STD_TEST  ||
    "os"                                                                                                             // | || [O.2] STD_OS    ||
    "path/filepath"                                                                                                  // | || [O.2] STD_PATH  ||
    "runtime"                                                                                                        // | || [O.2] STD_RT    ||
    "strings"                                                                                                        // | || [O.2] STD_STR   ||
    "sync/atomic"                                                                                                    // | || [O.2] STD_ATOM  ||
    "testing"                                                                                                        // | || [O.2] STD_TST   ||
                                                                                                                     // | || [O.2] SP_IMP    ||
    "omnicode/open_source_era/era"                                                                                   // | || [O.2] INT_ERA   ||
)                                                                                                                    // | || [O.2] IMP_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Revision, Corridor, Synthetic Secret & Host Pins | Z=0 PINS ]--------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, width ladder, MIN/IDEAL/MAX caps, synthetic `TestSecretValue` & diagnostic codes.      | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives all 4 test tiers one deterministic fake-secret canary verifying zero secret leakage.          | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Typed Go constants verified non-destructively by `VerifyFixturesCalipers()` inside Block 4.         | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ABI, Corridor, Canary Secret & Diagnostic Constants ([MIN/REQ]) ]---------------------------------- | || [O.3.1] CONSTS  ||
// || | - - [ Group O.3.1.a: Revision, Envelope, Canary & Error Pins ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
const (                                                                                                              // | || [O.3] PINS_B    ||
    // FixturesInterfaceRev locks the canonical OmniCode ABI revision across shared test fixtures.                   // | || [O.3] DOC_REV   ||
    FixturesInterfaceRev uint32 = 5                                                                                // ==| || [PIN] REV=5     ||
    // FixturesWordMinBits locks the survival minimum binary word width (16 bits).                                   // | || [O.3] DOC_WMIN  ||
    FixturesWordMinBits uint32 = 16                                                                                  // | || [PIN] W_MIN=16  ||
    // FixturesWordMaxBits locks the ceiling binary word width (64 bits).                                            // | || [O.3] DOC_WMAX  ||
    FixturesWordMaxBits uint32 = 64                                                                                  // | || [PIN] W_MAX=64  ||
    // FixturesTritMinLanes locks the survival minimum dual-rail trit count (8 trits).                               // | || [O.3] DOC_TMIN  ||
    FixturesTritMinLanes uint32 = 8                                                                                  // | || [PIN] T_MIN=8   ||
    // FixturesTritMaxLanes locks the ceiling dual-rail trit count (32 trits).                                       // | || [O.3] DOC_TMAX  ||
    FixturesTritMaxLanes uint32 = 32                                                                                 // | || [PIN] T_MAX=32  ||
    // FixturesFallbackMinCap is the bare-minimum rescue capacity floor (16).                                        // | || [O.3] DOC_MINC  ||
    FixturesFallbackMinCap uint32 = 16                                                                               // | || [PIN] MIN_CAP   ||
    // FixturesIdealCap is the default balanced workstation capacity target (64).                                    // | || [O.3] DOC_IDLC  ||
    FixturesIdealCap uint32 = 64                                                                                     // | || [DFLT] IDEAL=64 ||
    // FixturesMaxCap is the inclusive upper capacity ceiling (256).                                                 // | || [O.3] DOC_MAXC  ||
    FixturesMaxCap uint32 = 256                                                                                      // | || [PIN] MAX_CAP   ||
    // FixturesBufferCap selects the active default capacity bounded to FixturesIdealCap.                            // | || [O.3] DOC_BUFC  ||
    FixturesBufferCap uint32 = FixturesIdealCap                                                                      // | || [DFLT] BUF_CAP  ||
    // TestSecretValue is the synthetic canary secret used solely inside temporary test sandboxes.                   // | || [O.3] DOC_SEC   ||
    TestSecretValue string = "sk-test-FAKE9876543210SECRET"                                                          // | || [PIN] CANARY    ||
    // TestAQSecretValue is a synthetic Google AI Studio AQ.* canary for dual-auth loopback tests.                   // | || [O.3] DOC_AQ    ||
    TestAQSecretValue string = "AQ.MockDualHeader999"                                                                // | || [PIN] CANARY_AQ ||
    // FixturesHostOS reports the target operating system name supplied by Go runtime.                               // | || [O.3] DOC_HOS   ||
    FixturesHostOS string = runtime.GOOS                                                                             // | || [HOST] OS       ||
    // FixturesHostArch reports the target CPU architecture name supplied by Go runtime.                             // | || [O.3] DOC_HARCH ||
    FixturesHostArch string = runtime.GOARCH                                                                         // | || [HOST] ARCH     ||
    // FixturesErrOk marks a clean zero-error fixture diagnostic code (0).                                           // | || [O.3] DOC_E0    ||
    FixturesErrOk uint16 = 0                                                                                         // | || [ERR] OK=0      ||
    // FixturesErrFault marks a recoverable fixture fault [E-ERA-0901] (1).                                          // | || [O.3] DOC_E1    ||
    FixturesErrFault uint16 = 1                                                                                      // | || [ERR] FAULT=1   ||
    // FixturesErrTripwire marks a fail-closed fixture precondition halt [E-ERA-0902] (2).                           // | || [O.3] DOC_E2    ||
    FixturesErrTripwire uint16 = 2                                                                                 // ==| || [ERR] TRIP=2    ||
)                                                                                                                    // | || [O.3] PINS_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: HermeticEnv, BenchCapture, Flight Card & 16B Proof Sheet | Z=0 ONTOLOGY ]------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `HermeticEnv`, `BenchCapture`, `FixturesFlightCard`, 16B `FixturesProofSheet` & error.      | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Anchors hermetic sandbox layouts and Block 4 -> Block 5 earned-baton readiness cleanly.             | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `FixturesProofSheet` seals 16 bytes in Block 4 `A.5`; `FixturesFlightCard` gates Block 5 commits.   | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Sandbox Paths, Capture Record, Flight Card & 16B Proof Sheet ([STD]) ]---------------------------   | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: Value-Typed Fixture Ontology & Sentinel Error ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
// ErrFixturesPrecondition signals a failed test common fixture caliper [E-ERA-0902].                                // | || [O.4] DOC_EP    ||
var ErrFixturesPrecondition = errors.New("test common fixtures precondition failed")                                 // | || [O.4] ERR_PRE   ||
// HermeticEnv holds an isolated temp directory tree mirroring .agents, .env, ladder & sysfs.                        // | || [O.4] DOC_HE    ||
type HermeticEnv struct {                                                                                            // | || [O.4] TYPE_HE   ||
    Root           string                                                                                            // | || [O.4] HE_RT     ||
    AgentsDir      string                                                                                            // | || [O.4] HE_AG     ||
    MemoryDir      string                                                                                            // | || [O.4] HE_MEM    ||
    TranscriptsDir string                                                                                            // | || [O.4] HE_TRN    ||
    EnvPath        string                                                                                            // | || [O.4] HE_ENV    ||
    LadderPath     string                                                                                            // | || [O.4] HE_LAD    ||
    MemInfoPath    string                                                                                            // | || [O.4] HE_MI     ||
    DGPUPCIPath    string                                                                                            // | || [O.4] HE_GPU    ||
    Paths          era.WorkspacePaths                                                                                // | || [O.4] HE_WP     ||
}                                                                                                                    // | || [O.4] HE_END    ||
// BenchCapture holds captured stdout, stderr, and exit code from non-destructive CLI invocations.                   // | || [O.4] DOC_BC    ||
type BenchCapture struct {                                                                                           // | || [O.4] TYPE_BC   ||
    Code   int                                                                                                       // | || [O.4] BC_CODE   ||
    Stdout string                                                                                                    // | || [O.4] BC_OUT    ||
    Stderr string                                                                                                    // | || [O.4] BC_ERR    ||
}                                                                                                                    // | || [O.4] BC_END    ||
// FixturesFlightCard captures Block 5 Sandwich state & dual-rail telemetry for fixtures.go.                         // | || [O.4] DOC_FC    ||
type FixturesFlightCard struct {                                                                                     // | || [O.4] FC_DEF    ||
    BatonMask uint32                                                                                                 // | || [POD] BATON     ||
    DarCode   uint32                                                                                                 // | || [POD] DAR       ||
    MacroCPI  int8                                                                                                   // | || [POD] MACRO     ||
    MicroSI   int8                                                                                                   // | || [POD] MICRO     ||
    Reserved  uint16                                                                                                 // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
// FixturesProofSheet is a 16-byte value POD sealing Block 4 fixture criteria & earned baton.                        // | || [O.4] DOC_PS    ||
type FixturesProofSheet struct {                                                                                     // | || [O.4] PS_DEF    ||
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
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Prepares safe fake keys and temp directories so tests never touch live secrets/files.  : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Centralizes `HermeticEnv`, `BenchCapture`, `FixturesFlightCard`, and 16B         : || [O.5] INTERMED  ||
// ||   :   `FixturesProofSheet` inside Block 2 ahead of Block 3 sandbox and loopback server constructors.              : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep shared test common (`CGO_ENABLED=0`) isolating Static X types  : || [O.5] ENGINE    ||
// ||   :   consumed uniformly across `functional`, `unit`, `integrated`, and `system` Clean Water Filter suites.       : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=go_opening.pkg | wx_safe=true | zero_deps=true | cgo=false | python=false               : || [O.6] POSTURE   ||
// ||   : @intake_posture+ egress=false | read_only=false | no_leak=true | audience=tri                                 : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ schema_tier=standard | subsections=4 | groups=4                                              : || [O.6] POSTURE++ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Hermetic Sandboxes, Mocks & CLI Capture   | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order Map | [B.1] Hermetic Sandbox | [B.2] Mock Upstreams & CLI | [B.3] Tri-Aud WHY & Contract  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Fixture Builder Map (B.0 -> B.1..B.3 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]---------+ || [B.0] ORG CHART ||
// || | - [class] go_body.pkg : Reusable temp sandboxes, loopback httptest servers & CLI capture for all 4 test tiers.  | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Hermetic Sandbox: `NewHermeticWorkspace(t)` creating isolated .agents, .env, ladder & sysfs. | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Mocks & Capture : `NewFaultCloudServer`, `NewMockAIStudioDualAuthServer`, Ollama & CLI cap.  | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Tri-Audience WHY: Zero live mutation boundary yielding cleanly to Block 4 Fixture Audit.     | || [B.0] ITEM_3    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Hermetic Temporary Workspace Provisioner | Z=0 SANDBOX ]--------------------------------------+ || [B.1] SANDBOX   ||
// || | DOC: WHAT - Provisions a complete isolated temp workspace mirroring .agents, .env, ladder & synthetic sysfs.    | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Lets functional, unit, integrated, and system suites mutate temp files safely without repo drift.   | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Uses `t.TempDir()`, synthetic canaries, and `env_var` + `api_key_env` JSON ladder fixtures.         | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Isolated Temp Workspace Constructor ([MIN/REQ]) ]-------------------------------------------------- | || [B.1.1] WS_FN   ||
// || | - - [ Group B.1.1.a: `NewHermeticWorkspace` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
// NewHermeticWorkspace creates an isolated temp directory tree for race-safe offline tests.                         // | || [B.1] DOC_WS1   ||
//                                                                                                                   // | || [B.1] DOC_WS2   ||
// Parameters: t - active Go testing handle owning TempDir cleanup automatically.                                    // | || [B.1] DOC_WS3   ||
// Returns   : HermeticEnv containing populated paths, .env canaries, ladder JSON & sysfs files.                     // | || [B.1] DOC_WS4   ||
// Invariants: Uses strictly synthetic canary secrets; never touches real user or repo files.                        // | || [B.1] DOC_WS5   ||
// DAR       : [E-ERA-0901 | Tryte5 244/0xF4 Rollback] on unexpected TempDir write error.                            // | || [B.1] DOC_WS6   ||
func NewHermeticWorkspace(t *testing.T) HermeticEnv {                                                                // | || [B.1] FN_WS     ||
    t.Helper()                                                                                                       // | || [B.1] WS_HLP    ||
    root := t.TempDir()                                                                                              // | || [B.1] WS_RT     ||
    agDir := filepath.Join(root, "agents")                                                                           // | || [B.1] WS_AG     ||
    memDir := filepath.Join(root, "memory")                                                                          // | || [B.1] WS_MEM    ||
    trnDir := filepath.Join(root, "transcripts")                                                                     // | || [B.1] WS_TRN    ||
    stDir := filepath.Join(root, "state")                                                                            // | || [B.1] WS_ST     ||
    jDir := filepath.Join(agDir, "identity", "profiles", "silas_oren", "journals")                                   // | || [B.1] WS_JD     ||
    pDir := filepath.Join(agDir, "plans")                                                                            // | || [B.1] WS_PD     ||
    for _, d := range []string{jDir, pDir, memDir, trnDir, stDir} {                                                  // | || [B.1] WS_MKLP   ||
        if err := os.MkdirAll(d, 0o755); err != nil {                                                                // | || [B.1] WS_MK     ||
            t.Fatalf("NewHermeticWorkspace mkdir %s: %v", d, err)                                                    // | || [B.1] WS_MKF    ||
        }                                                                                                            // | || [B.1] WS_MKE    ||
    }                                                                                                                // | || [B.1] WS_MKDN   ||
    _ = os.WriteFile(filepath.Join(pDir, "wave.md"), []byte("# Wave\nLimb 0x0010 time.\n"), 0o644)                   // | || [B.1] WS_WV     ||
    _ = os.WriteFile(filepath.Join(jDir, "journal_034.md"), []byte("# J34\nProvenance.\n"), 0o644)                   // | || [B.1] WS_JN     ||
    envPath := filepath.Join(root, ".env")                                                                           // | || [B.1] WS_EP     ||
    envTxt := strings.Join([]string{                                                                                 // | || [B.1] WS_ET1    ||
        fmt.Sprintf("TEST_SECRET=%q", TestSecretValue),                                                              // | || [B.1] WS_ET2    ||
        fmt.Sprintf("TEST_AQ=%q", TestAQSecretValue),                                                                // | || [B.1] WS_ET3    ||
        `PLACEHOLDER_KEY="your_optional_external_api_key_here"`,                                                     // | || [B.1] WS_ET4    ||
        `EMPTY_KEY=""`,                                                                                              // | || [B.1] WS_ET5    ||
    }, "\n") + "\n"                                                                                                  // | || [B.1] WS_ETE    ||
    if err := os.WriteFile(envPath, []byte(envTxt), 0o600); err != nil {                                             // | || [B.1] WS_EW     ||
        t.Fatalf("NewHermeticWorkspace write .env: %v", err)                                                         // | || [B.1] WS_EWF    ||
    }                                                                                                                // | || [B.1] WS_EWE    ||
    ladPath := filepath.Join(root, "continuity_ladder.json")                                                         // | || [B.1] WS_LP     ||
    ladJSON := `{` +                                                                                                 // | || [B.1] WS_LJ0    ||
        `"block_2_opening":{"router_defaults":{"host":"127.0.0.1","port":11435,` +                                   // | || [B.1] WS_LJ1    ||
        `"ollama_base_url":"http://127.0.0.1:11434","primary_family":"gemma"},` +                                    // | || [B.1] WS_LJ2    ||
        `"hardware_guards":{"desktop_ram_reserve_mb":3072,"tight_ram_threshold_mb":5600,` +                          // | || [B.1] WS_LJ3    ||
        `"vram_display_floor_mb":350,"default_local_num_ctx":16384,` +                                               // | || [B.1] WS_LJ4A   ||
        `"low_mem_local_num_ctx":4096}},` +                                                                          // | || [B.1] WS_LJ4B   ||
        `"block_3_body":{"tracks":{"gemma":{"alias":"silas-gemma","rungs":[` +                                       // | || [B.1] WS_LJ5    ||
        `{"id":"on_g4","location":"online","provider":"google_ai_studio",` +                                         // | || [B.1] WS_LJ6    ||
        `"base_url":"https://example.invalid/v1","model":"gemma-4-31b-it","env_var":"TEST_AQ"},` +                   // | || [B.1] WS_LJ7    ||
        `{"id":"loc_g4_12b","location":"local","provider":"ollama_local",` +                                         // | || [B.1] WS_LJ8    ||
        `"base_url":"http://127.0.0.1:11434/v1","model":"silas-gemma4-12b"},` +                                      // | || [B.1] WS_LJ9    ||
        `{"id":"loc_g4_e4b","location":"local","provider":"ollama_local",` +                                         // | || [B.1] WS_LJA    ||
        `"base_url":"http://127.0.0.1:11434/v1","model":"silas-gemma4-e4b"}]},` +                                    // | || [B.1] WS_LJB    ||
        `"qwen":{"alias":"silas-qwen","rungs":[` +                                                                   // | || [B.1] WS_LJC    ||
        `{"id":"on_qw","location":"online","provider":"openrouter",` +                                               // | || [B.1] WS_LJD    ||
        `"base_url":"https://example.invalid/v1","model":"qwen/qwen3.5",` +                                          // | || [B.1] WS_LJE1   ||
        `"api_key_env":"TEST_SECRET"},` +                                                                            // | || [B.1] WS_LJE2   ||
        `{"id":"loc_qw_9b","location":"local","provider":"ollama_local",` +                                          // | || [B.1] WS_LJF    ||
        `"base_url":"http://127.0.0.1:11434/v1","model":"silas-qwen35-9b"}]},` +                                     // | || [B.1] WS_LJG    ||
        `"reasoning":{"alias":"silas-local-deepseek","rungs":[` +                                                    // | || [B.1] WS_LJH    ||
        `{"id":"loc_ds_8b","location":"local","provider":"ollama_local",` +                                          // | || [B.1] WS_LJI    ||
        `"base_url":"http://127.0.0.1:11434/v1","model":"silas-deepseek-r1-8b"}]}}}}`                                // | || [B.1] WS_LJJ    ||
    if err := os.WriteFile(ladPath, []byte(ladJSON), 0o600); err != nil {                                            // | || [B.1] WS_LW     ||
        t.Fatalf("NewHermeticWorkspace write ladder: %v", err)                                                       // | || [B.1] WS_LWF    ||
    }                                                                                                                // | || [B.1] WS_LWE    ||
    memInfo := filepath.Join(root, "meminfo")                                                                        // | || [B.1] WS_MI     ||
    _ = os.WriteFile(memInfo, []byte("MemTotal: 16048128 kB\nMemAvailable: 7340032 kB\n"), 0o600)                    // | || [B.1] WS_MIW    ||
    gpuPath := filepath.Join(root, "dgpu_runtime_status")                                                            // | || [B.1] WS_GP     ||
    _ = os.WriteFile(gpuPath, []byte("suspended\n"), 0o600)                                                          // | || [B.1] WS_GPW    ||
    wp := era.WorkspacePaths{                                                                                        // | || [B.1] WS_WP     ||
        RepoRoot: root, OmnicodeDir: root, EraDir: root, AgentsDir: agDir, StateDir: stDir,                          // | || [B.1] WS_WP1    ||
        MemoryDir: memDir, TranscriptsDir: trnDir, LadderConfig: ladPath, DotEnvPath: envPath,                       // | || [B.1] WS_WP2    ||
    }                                                                                                                // | || [B.1] WS_WPE    ||
    return HermeticEnv{                                                                                              // | || [B.1] WS_RET    ||
        Root: root, AgentsDir: agDir, MemoryDir: memDir, TranscriptsDir: trnDir, EnvPath: envPath,                   // | || [B.1] WS_R1     ||
        LadderPath: ladPath, MemInfoPath: memInfo, DGPUPCIPath: gpuPath, Paths: wp,                                  // | || [B.1] WS_R2     ||
    }                                                                                                                // | || [B.1] WS_RETE   ||
}                                                                                                                    // | || [B.1] FN_WSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Loopback Mock Upstreams & Non-Destructive CLI Capture | Z=0 MOCKS ]-------------------------+ || [B.2] MOCKS     ||
// || | DOC: WHAT - Provides fault cloud servers, AI Studio dual-auth mocks, local Ollama mocks & `CaptureCLI()`.       | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps all 4 Clean Water Filter tiers fast, race-safe, and free of duplicate test double code.       | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Loopback `httptest.Server` constructors + in-memory `bytes.Buffer` CLI wrapper.                     | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Loopback Mock HTTP Servers & CLI Harness ([MIN/REQ]) ]--------------------------------------------- | || [B.2.1] MOCKS   ||
// || | - - [ Group B.2.1.a: `NewFaultCloudServer`, `NewMockAIStudioDualAuthServer`, `NewMockLocalOllama` & CLI ] - -   | || [GRP] B.2.1.a   ||
// NewFaultCloudServer launches a loopback HTTP double returning statusCode and body verbatim.                       // | || [B.2] DOC_FC1   ||
//                                                                                                                   // | || [B.2] DOC_FC2   ||
// Parameters: statusCode - HTTP failure status (e.g. 429/503); body - raw response payload.                         // | || [B.2] DOC_FC3   ||
// Returns   : started *httptest.Server that caller closes via defer srv.Close().                                    // | || [B.2] DOC_FC4   ||
// Invariants: Strictly loopback; zero live internet egress.                                                         // | || [B.2] DOC_FC5   ||
// DAR       : Exercises [W-ERA-0702] cooldown and [I-ERA-0703] offline fall-down cleanly.                           // | || [B.2] DOC_FC6   ||
func NewFaultCloudServer(statusCode int, body string) *httptest.Server {                                             // | || [B.2] FN_CLD    ||
    return httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, _ *http.Request) {                        // | || [B.2] CLD_H     ||
        w.WriteHeader(statusCode)                                                                                    // | || [B.2] CLD_ST    ||
        _, _ = w.Write([]byte(body))                                                                                 // | || [B.2] CLD_WR    ||
    }))                                                                                                              // | || [B.2] CLD_HE    ||
}                                                                                                                    // | || [B.2] CLD_END   ||
// NewMockAIStudioDualAuthServer verifies both Authorization Bearer and x-goog-api-key headers.                      // | || [B.2] DOC_AI1   ||
//                                                                                                                   // | || [B.2] DOC_AI2   ||
// Parameters: expectedKey - synthetic canary token expected in both request headers.                                // | || [B.2] DOC_AI3   ||
// Returns   : started *httptest.Server simulating Google AI Studio OpenAI-compat endpoint.                          // | || [B.2] DOC_AI4   ||
// Invariants: Returns HTTP 400 on missing Authorization and 401 on header mismatch.                                 // | || [B.2] DOC_AI5   ||
// DAR       : Verifies zero credential drift across online proxy headers.                                           // | || [B.2] DOC_AI6   ||
func NewMockAIStudioDualAuthServer(expectedKey string) *httptest.Server {                                            // | || [B.2] FN_AIS    ||
    return httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {                        // | || [B.2] AIS_H     ||
        auth := r.Header.Get("Authorization")                                                                        // | || [B.2] AIS_AU    ||
        xkey := r.Header.Get("x-goog-api-key")                                                                       // | || [B.2] AIS_XG    ||
        if auth == "" {                                                                                              // | || [B.2] AIS_400   ||
            w.WriteHeader(http.StatusBadRequest)                                                                     // | || [B.2] AIS_W400  ||
            _, _ = w.Write([]byte(`{"error":{"message":"Missing Authorization header"}}`))                           // | || [B.2] AIS_B400  ||
            return                                                                                                   // | || [B.2] AIS_R400  ||
        }                                                                                                            // | || [B.2] AIS_E400  ||
        if xkey == "" || xkey != expectedKey || auth != "Bearer "+expectedKey {                                      // | || [B.2] AIS_401   ||
            w.WriteHeader(http.StatusUnauthorized)                                                                   // | || [B.2] AIS_W401  ||
            _, _ = w.Write([]byte(`{"error":{"reason":"ACCESS_TOKEN_TYPE_UNSUPPORTED"}}`))                           // | || [B.2] AIS_B401  ||
            return                                                                                                   // | || [B.2] AIS_R401  ||
        }                                                                                                            // | || [B.2] AIS_E401  ||
        w.Header().Set("Content-Type", "application/json")                                                           // | || [B.2] AIS_CT    ||
        okJSON := `{"id":"chatcmpl-g4-on","choices":[{"index":0,"finish_reason":"stop",` +                           // | || [B.2] AIS_JS1   ||
            `"message":{"role":"assistant","content":"Gemma 4 31B online"}}]}`                                       // | || [B.2] AIS_JS2   ||
        _, _ = w.Write([]byte(okJSON))                                                                               // | || [B.2] AIS_WR    ||
    }))                                                                                                              // | || [B.2] AIS_HE    ||
}                                                                                                                    // | || [B.2] AIS_END   ||
// NewMockLocalOllama simulates local Ollama /api/tags and /v1/chat/completions (JSON + SSE).                        // | || [B.2] DOC_OL1   ||
//                                                                                                                   // | || [B.2] DOC_OL2   ||
// Parameters: tagHits - optional atomic /api/tags counter; sawTools - optional tools flag.                          // | || [B.2] DOC_OL3   ||
// Returns   : started *httptest.Server advertising Silas local seats and returning tool_calls.                      // | || [B.2] DOC_OL4   ||
// Invariants: Thread-safe under `-race`; zero disk or external network side effects.                                // | || [B.2] DOC_OL5   ||
// DAR       : Exercises [I-ERA-0703] offline fall-down and TagCache coalescing cleanly.                             // | || [B.2] DOC_OL6   ||
func NewMockLocalOllama(tagHits *atomic.Int32, sawTools *atomic.Bool) *httptest.Server {                             // | || [B.2] FN_OLL    ||
    return httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {                        // | || [B.2] OLL_H     ||
        if r.URL.Path == "/api/tags" {                                                                               // | || [B.2] HIT_TAG   ||
            if tagHits != nil {                                                                                      // | || [B.2] CHK_CNT   ||
                tagHits.Add(1)                                                                                       // | || [B.2] INC_CNT   ||
            }                                                                                                        // | || [B.2] END_CNT   ||
            w.Header().Set("Content-Type", "application/json")                                                       // | || [B.2] TAG_CT    ||
            tagsJSON := `{"models":[{"name":"silas-gemma4-e4b:latest"},` +                                           // | || [B.2] TAG_JS1   ||
                `{"name":"silas-qwen35-9b:latest"}]}`                                                                // | || [B.2] TAG_JS2   ||
            _, _ = w.Write([]byte(tagsJSON))                                                                         // | || [B.2] TAG_WR    ||
            return                                                                                                   // | || [B.2] TAG_RET   ||
        }                                                                                                            // | || [B.2] END_TAG   ||
        if r.URL.Path == "/v1/chat/completions" {                                                                    // | || [B.2] HIT_OAI   ||
            var body map[string]any                                                                                  // | || [B.2] VAR_BDY   ||
            _ = json.NewDecoder(r.Body).Decode(&body)                                                                // | || [B.2] DEC_BDY   ||
            stream, _ := body["stream"].(bool)                                                                       // | || [B.2] GET_STR   ||
            model, _ := body["model"].(string)                                                                       // | || [B.2] GET_MOD   ||
            if _, ok := body["tools"]; ok && sawTools != nil {                                                       // | || [B.2] CHK_TL    ||
                sawTools.Store(true)                                                                                 // | || [B.2] SET_TL    ||
            }                                                                                                        // | || [B.2] END_TL    ||
            if stream {                                                                                              // | || [B.2] IS_STR    ||
                w.Header().Set("Content-Type", "text/event-stream")                                                  // | || [B.2] SSE_CT    ||
                w.WriteHeader(http.StatusOK)                                                                         // | || [B.2] SSE_200   ||
                sseChunk := "data: {\"id\":\"s-1\",\"choices\":[{\"delta\":" +                                       // | || [B.2] SSE_C1    ||
                    "{\"content\":\"CLEAR:AWAIT\"}}]}\n\n"                                                           // | || [B.2] SSE_C2    ||
                _, _ = w.Write([]byte(sseChunk))                                                                     // | || [B.2] SSE_D1    ||
                _, _ = w.Write([]byte("data: [DONE]\n\n"))                                                           // | || [B.2] SSE_DN    ||
                return                                                                                               // | || [B.2] SSE_RET   ||
            }                                                                                                        // | || [B.2] END_STR   ||
            w.Header().Set("Content-Type", "application/json")                                                       // | || [B.2] JS_CT     ||
            resp := map[string]any{                                                                                  // | || [B.2] MK_RES    ||
                "id": "chatcmpl-local-1", "model": model,                                                            // | || [B.2] R_ID      ||
                "choices": []map[string]any{{                                                                        // | || [B.2] R_CH      ||
                    "index": 0, "finish_reason": "tool_calls",                                                       // | || [B.2] R_FIN     ||
                    "message": map[string]any{                                                                       // | || [B.2] R_MSG     ||
                        "role": "assistant", "content": "Silas local fallback online",                               // | || [B.2] R_TXT     ||
                        "tool_calls": []map[string]any{{                                                             // | || [B.2] R_TC      ||
                            "id": "call_1", "type": "function",                                                      // | || [B.2] R_TCID    ||
                            "function": map[string]any{                                                              // | || [B.2] R_TCFN    ||
                                "name":      "run_bios_boot",                                                        // | || [B.2] R_TCN     ||
                                "arguments": `{"mode":"light"}`,                                                     // | || [B.2] R_TCA     ||
                            },                                                                                       // | || [B.2] R_TCFE    ||
                        }},                                                                                          // | || [B.2] R_TCE     ||
                    },                                                                                               // | || [B.2] R_MSGE    ||
                }},                                                                                                  // | || [B.2] R_CHE     ||
            }                                                                                                        // | || [B.2] END_RES   ||
            _ = json.NewEncoder(w).Encode(resp)                                                                      // | || [B.2] ENC_RES   ||
            return                                                                                                   // | || [B.2] RET_OAI   ||
        }                                                                                                            // | || [B.2] END_OAI   ||
        http.NotFound(w, r)                                                                                          // | || [B.2] RET_404   ||
    }))                                                                                                              // | || [B.2] OLL_HE    ||
}                                                                                                                    // | || [B.2] OLL_END   ||
// CaptureCLI invokes era.ExecuteEraCLI into memory buffers without mutating OS stdio streams.                       // | || [B.2] DOC_CL1   ||
//                                                                                                                   // | || [B.2] DOC_CL2   ||
// Parameters: args - CLI subcommand and flag slice forwarded to era.ExecuteEraCLI.                                  // | || [B.2] DOC_CL3   ||
// Returns   : BenchCapture holding exit code, stdout string, and stderr string.                                     // | || [B.2] DOC_CL4   ||
// Invariants: Race-safe in-memory buffers; zero subprocess fork overhead.                                           // | || [B.2] DOC_CL5   ||
// DAR       : Captures [E-ERA-0801] usage errors and +1:PROCEED receipts verbatim.                                  // | || [B.2] DOC_CL6   ||
func CaptureCLI(args ...string) BenchCapture {                                                                       // | || [B.2] FN_CAP    ||
    var outBuf, errBuf bytes.Buffer                                                                                  // | || [B.2] BUFS      ||
    code := era.ExecuteEraCLI(args, &outBuf, &errBuf)                                                                // | || [B.2] RUN_CLI   ||
    return BenchCapture{Code: code, Stdout: outBuf.String(), Stderr: errBuf.String()}                                // | || [B.2] RET_BC    ||
}                                                                                                                    // | || [B.2] CAP_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// ||   + - [ B.3: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.3] WHY       ||
// ||   : For Everyday Builders: Creates clean temp test folders and simulated outages without touching live files.     : || [B.3] HUMAN     ||
// ||   : For Intermediate Developers: Centralizes `NewHermeticWorkspace`, loopback mock cloud/Ollama servers, and      : || [B.3] INTERMED  ||
// ||   :   `CaptureCLI` in `tests/common` so all 4 Clean Water Filter suites stay concise and race-safe.               : || [B.3] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep `go_body.pkg` fixture factory enforcing synthetic canary       : || [B.3] ENGINE    ||
// ||   :   isolation and loopback-only HTTP doubles ahead of Block 4 Fixture Audit (`no_leak=true`).                   : || [B.3] ENGINE+   ||
// ||   : @body_contract class=go_body.pkg | archetype=operational | subsystems=2 | zero_deps=true | cgo=false          : || [B.3] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=2 | groups=2                 : || [B.3] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.3] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Test Common Audit Bench | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Fixture Audit Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]-----------------------+ || [A.0] QA_INDEX  ||
// || | - [class] go_audit.pkg : Non-destructive fixture caliper, triad & 16B Proof Sheet (`tests/common/fixtures.go`). | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : `VerifyFixturesCalipers` checking Rev 5, corridor, canary & error pins.      | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `PreflightFixtures` checking calipers + `era.IsEraHubReady()`.               | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `fixturesTriadGate` Signal Triad + 4-Signal Quad & O(1) `DAR_MAP`.           | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Readiness   : `FixturesBoundsProbe` confirming bounded sandbox corridor without I/O.       | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `BuildFixturesProofSheet` (16B POD, 1x eval, earned baton).       | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`class=go_audit.pkg`).                 | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Fixture Caliper Bounds) | Z=0 CALIBERS ]-----------------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Verifies Rev 5, bit/trit ladder, MIN..MAX corridor, synthetic canary & diagnostic codes.            | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Halts test fixture usage fail-closed if canary secrets or corridor pins ever drift.                 | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Non-mutating pure predicate evaluated first inside `PreflightFixtures()`.                           | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Fixture Caliper Predicate ([MIN/REQ]) ]----------------------------------------------------- | || [A.1.1] CAL_FN  ||
// || | - - [ Group A.1.1.a: `VerifyFixturesCalipers` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
// VerifyFixturesCalipers confirms shared fixture ABI, corridor, canary & error pins stay intact.                    // | || [A.1] DOC_CAL1  ||
//                                                                                                                   // | || [A.1] DOC_CAL2  ||
// Parameters: none (inspects Block 2 immutable constants).                                                          // | || [A.1] DOC_CAL3  ||
// Returns   : true when every static invariant matches Rev 5 bounds, false otherwise.                               // | || [A.1] DOC_CAL4  ||
// Invariants: Pure O(1) predicate with zero filesystem or network I/O.                                              // | || [A.1] DOC_CAL5  ||
// DAR       : [E-ERA-0902 | Tryte5 243/0xF3 Halt] on any drifted caliper pin.                                       // | || [A.1] DOC_CAL6  ||
func VerifyFixturesCalipers() bool {                                                                                 // | || [A.1] FN_CAL    ||
    return FixturesInterfaceRev == 5 &&                                                                              // | || [A.1] REV_PIN   ||
        (FixturesWordMinBits/2) == FixturesTritMinLanes &&                                                           // | || [A.1] LAD_MIN   ||
        (FixturesTritMaxLanes*2) == FixturesWordMaxBits &&                                                           // | || [A.1] LAD_MAX   ||
        FixturesFallbackMinCap > 0 &&                                                                                // | || [A.1] ENV_NZ    ||
        FixturesFallbackMinCap <= FixturesIdealCap &&                                                                // | || [A.1] ENV_MID   ||
        FixturesIdealCap <= FixturesMaxCap &&                                                                        // | || [A.1] ENV_HI    ||
        FixturesBufferCap >= FixturesFallbackMinCap &&                                                               // | || [A.1] CORR_MIN  ||
        FixturesBufferCap <= FixturesMaxCap &&                                                                       // | || [A.1] CORR_MAX  ||
        strings.HasPrefix(TestSecretValue, "sk-test-FAKE") &&                                                        // | || [A.1] SEC_PIN   ||
        strings.HasPrefix(TestAQSecretValue, "AQ.Mock") &&                                                           // | || [A.1] AQ_PIN    ||
        FixturesErrOk == 0 && FixturesErrFault != 0 && FixturesErrTripwire != 0                                    // ==| || [A.1] ERR_PIN   ||
}                                                                                                                    // | || [A.1] CAL_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Fixture Self-Audit Probe) | Z=0 RUNTIME PROBE ]---------------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Verifies fixture calipers and confirms `era.IsEraHubReady()` reports READY cleanly.                 | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures all 11 downward era rungs stand ready before any Clean Water Filter suite starts.           | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Read-only in-memory handshake returning explicit Go errors without writing temp files.              | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive Fixture Preflight Probe ([MIN/REQ]) ]---------------------------------------------- | || [A.2.1] PROBE   ||
// || | - - [ Group A.2.1.a: `PreflightFixtures` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
// PreflightFixtures validates static calipers and era hub readiness before test runs begin.                         // | || [A.2] DOC_PF1   ||
//                                                                                                                   // | || [A.2] DOC_PF2   ||
// Parameters: none.                                                                                                 // | || [A.2] DOC_PF3   ||
// Returns   : nil on pass, or ErrFixturesPrecondition [E-ERA-0902] on failure.                                      // | || [A.2] DOC_PF4   ||
// Invariants: Pure read-only check; zero disk or network side effects.                                              // | || [A.2] DOC_PF5   ||
// DAR       : [E-ERA-0902 | Tryte5 243/0xF3 Halt] on broken calipers or unready hub.                                // | || [A.2] DOC_PF6   ||
func PreflightFixtures() error {                                                                                     // | || [A.2] FN_PF     ||
    if !VerifyFixturesCalipers() {                                                                                   // | || [A.2] CAL_CHK   ||
        return ErrFixturesPrecondition                                                                               // | || [A.2] CAL_ERR   ||
    }                                                                                                                // | || [A.2] CAL_END   ||
    if !era.IsEraHubReady() {                                                                                        // | || [A.2] HUB_CHK   ||
        return ErrFixturesPrecondition                                                                               // | || [A.2] HUB_ERR   ||
    }                                                                                                                // | || [A.2] HUB_END   ||
    return nil                                                                                                     // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] PF_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Assertions, Signal Triad & DAR Map | AUDIT --> CLOSING ]----------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `fixturesTriadGate` (`Proceed`/`Await`/`Rollback`/`Halt`) and publishes O(1) `DAR_MAP`.        | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`StatusHalt`) on preflight breach before Block 5 fixture cards release batons.        | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Evaluates `PreflightFixtures()` and `[FixturesFallbackMinCap..FixturesMaxCap]` bounds cleanly.      | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Live Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------- | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: `fixturesTriadGate` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
// fixturesTriadGate maps capVal onto quad-state era.EraStatus after verifying PreflightFixtures.                    // | || [A.3] DOC_TG1   ||
//                                                                                                                   // | || [A.3] DOC_TG2   ||
// Parameters: capVal - requested fixture capacity scalar (0 = standing AWAIT probe).                                // | || [A.3] DOC_TG3   ||
// Returns   : era.EraStatus (+1 Proceed, 0 Await, -1 Rollback, -2 Halt).                                            // | || [A.3] DOC_TG4   ||
// Invariants: Pure deterministic predicate; zero external I/O.                                                      // | || [A.3] DOC_TG5   ||
// DAR       : [E-ERA-0901 | Rollback] on bounds miss; [E-ERA-0902 | Halt] on preflight fail.                        // | || [A.3] DOC_TG6   ||
func fixturesTriadGate(capVal uint32) era.EraStatus {                                                                // | || [A.3] FN_TG     ||
    if PreflightFixtures() != nil {                                                                                  // | || [A.3] GATE_WIRE ||
        return era.StatusHalt                                                                                        // | || [A.3] RET_HALT  ||
    }                                                                                                                // | || [A.3] END_WIRE  ||
    if capVal == 0 {                                                                                                 // | || [A.3] CHK_ZERO  ||
        return era.StatusAwait                                                                                       // | || [A.3] RET_AW    ||
    }                                                                                                                // | || [A.3] END_Z     ||
    if capVal < FixturesFallbackMinCap || capVal > FixturesMaxCap {                                                  // | || [A.3] THROW_CHK ||
        return era.StatusRollback                                                                                    // | || [A.3] RET_RBK   ||
    }                                                                                                                // | || [A.3] END_THW   ||
    return era.StatusProceed                                                                                       // ==| || [A.3] RET_PRO   ||
}                                                                                                                    // | || [A.3] TG_END    ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Audit Signal Semantics                              | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_calipers@R20 | A.2=era_hub_ready@R10 | A.3=fixtures_triad@R15 | A.4=bounds_probe@R5          | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Bounded Sandbox Corridor Readiness Probe | Z=0 EMERGENCE ]------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Exposes `FixturesBoundsProbe` verifying corridor elasticity cleanly across MIN/IDEAL/MAX tiers.     | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Lets functional, unit, integrated & system suites confirm common fixture health in O(1).            | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Evaluates `fixturesTriadGate(capVal)` cleanly with zero temp directory allocation.                  | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: One-Layer-Up Bounds Probe ([STD]) ]---------------------------------------------------------------- | || [A.4.1] EMRG_FN ||
// || | - - [ Group A.4.1.a: `FixturesBoundsProbe` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
// FixturesBoundsProbe checks fixture readiness against requested capVal without creating files.                     // | || [A.4] DOC_BP1   ||
//                                                                                                                   // | || [A.4] DOC_BP2   ||
// Parameters: capVal - capacity value probed against [FixturesFallbackMinCap..FixturesMaxCap].                      // | || [A.4] DOC_BP3   ||
// Returns   : era.EraStatus matching fixturesTriadGate.                                                             // | || [A.4] DOC_BP4   ||
// Invariants: Zero allocations or filesystem writes.                                                                // | || [A.4] DOC_BP5   ||
// DAR       : [E-ERA-0901 | Rollback] / [E-ERA-0902 | Halt] on corridor or caliper breach.                          // | || [A.4] DOC_BP6   ||
func FixturesBoundsProbe(capVal uint32) era.EraStatus {                                                              // | || [A.4] FN_BP     ||
    return fixturesTriadGate(capVal)                                                                                 // | || [A.4] BP_RET    ||
}                                                                                                                    // | || [A.4] FN_BPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Fixture Proof Sheet Synthesis (16B POD -> AUDIT --> CLOSING) | Z=0 PROOF ]----------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `FixturesProofSheet` once (1x) over Sec 1..Sec 4 criteria & earned ladder baton.    | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Lets Block 5 consume one verified earned baton without duplicating preflight calls.                 | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Releases `EarnedBaton = 1` strictly when `Validity > 0 && T4Verdict >= 0`.                          | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Executable 16B Proof Sheet Synthesizer ([STD]) ]--------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `BuildFixturesProofSheet` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// BuildFixturesProofSheet synthesizes a 16-byte FixturesProofSheet once (1x) across Sec 1..4.                       // | || [A.5] DOC_PS1   ||
//                                                                                                                   // | || [A.5] DOC_PS2   ||
// Parameters: capVal - capacity scalar passed to fixturesTriadGate.                                                 // | || [A.5] DOC_PS3   ||
// Returns   : 16-byte FixturesProofSheet carrying EarnedBaton, CriteriaMask & T4Verdict.                            // | || [A.5] DOC_PS4   ||
// Invariants: Releases non-zero EarnedBaton strictly when Validity > 0 && T4Verdict >= 0.                           // | || [A.5] DOC_PS5   ||
// DAR       : Maps faults to FixturesErrFault [E-ERA-0901] or FixturesErrTripwire [E-ERA-0902].                     // | || [A.5] DOC_PS6   ||
func BuildFixturesProofSheet(capVal uint32) FixturesProofSheet {                                                     // | || [A.5] FN_PS     ||
    s1 := int8(era.StatusRollback)                                                                                   // | || [A.5] PS_S1A    ||
    if VerifyFixturesCalipers() {                                                                                    // | || [A.5] PS_S1B    ||
        s1 = int8(era.StatusProceed)                                                                                 // | || [A.5] PS_S1C    ||
    }                                                                                                                // | || [A.5] PS_S1E    ||
    s2 := int8(era.StatusRollback)                                                                                   // | || [A.5] PS_S2A    ||
    if PreflightFixtures() == nil {                                                                                  // | || [A.5] PS_S2B    ||
        s2 = int8(era.StatusProceed)                                                                                 // | || [A.5] PS_S2C    ||
    }                                                                                                                // | || [A.5] PS_S2E    ||
    s3 := int8(fixturesTriadGate(capVal))                                                                            // | || [A.5] PS_S3     ||
    s4 := s2                                                                                                         // | || [A.5] PS_S4     ||
    validOK := s1 > 0 && s2 > 0 && s4 > 0                                                                            // | || [A.5] PS_VOK    ||
    t4 := min(s1, min(s2, min(s3, s4)))                                                                              // | || [A.5] PS_T4     ||
    var mask uint16                                                                                                  // | || [A.5] PS_MSK    ||
    if s1 > 0 { mask |= 0x0001 }                                                                                     // | || [A.5] PS_B1     ||
    if s2 > 0 { mask |= 0x0002 }                                                                                     // | || [A.5] PS_B2     ||
    if s3 >= int8(era.StatusAwait) { mask |= 0x0004 }                                                                // | || [A.5] PS_B3     ||
    if s4 > 0 { mask |= 0x0008 }                                                                                     // | || [A.5] PS_B4     ||
    validity := int8(era.StatusRollback)                                                                             // | || [A.5] PS_VLA    ||
    if validOK {                                                                                                     // | || [A.5] PS_VLB    ||
        validity = int8(era.StatusProceed)                                                                           // | || [A.5] PS_VLC    ||
    } else if t4 <= int8(era.StatusHalt) {                                                                           // | || [A.5] PS_VLD    ||
        validity = int8(era.StatusHalt)                                                                              // | || [A.5] PS_VLE    ||
    }                                                                                                                // | || [A.5] PS_VLF    ||
    soundness := int8(era.StatusRollback)                                                                            // | || [A.5] PS_SDA    ||
    if validOK && s3 > 0 {                                                                                           // | || [A.5] PS_SDB    ||
        soundness = int8(era.StatusProceed)                                                                          // | || [A.5] PS_SDC    ||
    } else if validOK && s3 == int8(era.StatusAwait) {                                                               // | || [A.5] PS_SDD    ||
        soundness = int8(era.StatusAwait)                                                                            // | || [A.5] PS_SDE    ||
    }                                                                                                                // | || [A.5] PS_SDF    ||
    var baton uint32                                                                                                 // | || [A.5] PS_BTA    ||
    esc := FixturesErrFault                                                                                          // | || [A.5] PS_ESA    ||
    if validOK && t4 >= int8(era.StatusAwait) {                                                                      // | || [A.5] PS_CLR    ||
        baton = 1                                                                                                    // | || [A.5] PS_BT1    ||
        esc = FixturesErrOk                                                                                          // | || [A.5] PS_ES0    ||
    } else if t4 <= int8(era.StatusHalt) {                                                                           // | || [A.5] PS_HLT    ||
        esc = FixturesErrTripwire                                                                                    // | || [A.5] PS_ES2    ||
    }                                                                                                                // | || [A.5] PS_CLRE   ||
    return FixturesProofSheet{                                                                                       // | || [A.5] PS_RET    ||
        EarnedBaton: baton, CriteriaMask: mask, EscalationCode: esc,                                                 // | || [A.5] PS_F1     ||
        Sec1Verify: s1, Sec2Validate: s2, Sec3Triad: s3, Sec4Emerge: s4,                                             // | || [A.5] PS_F2     ||
        Validity: validity, Soundness: soundness, T4Verdict: t4, Reserved: 0,                                        // | || [A.5] PS_F3     ||
    }                                                                                                              // ==| || [A.5] PS_END    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms fake canary secrets and test fixtures stay safe before any suite executes.    : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs static calipers, `PreflightFixtures`, `fixturesTriadGate`, `DAR_MAP`, and  : || [A.6] INTERMED  ||
// ||   :   16B `BuildFixturesProofSheet` cleanly under `class=go_audit.pkg` (`non_destructive=true`).                  : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep DAR audit cell guarding shared Clean Water Filter fixtures     : || [A.6] ENGINE    ||
// ||   :   ahead of Block 5 closing readiness predicates (`no_leak=true`).                                             : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=go_audit.pkg | archetype=go_pkg_qa | domain=tests | subsystems=2                        : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=calipers | validate=preflight | self_audit=true | four_sections=true                  : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ live_assertions=true | proof_sheet=true | dar_table=true | dar_cell=true                     : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ signal_triad=true | t4_tripwires=true | bounds_checked=true | non_destructive=true           : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=5 | groups=5                : || [A.6] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=go_closing.pkg | role=library_package | AUDIT --> CLOSING) | Z=0 T4 PORT ]--------+ || [C.0] INDEX     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & Readiness : `BuildFixturesFlightCard`, `IsFixturesReady`, StatusLabel.       | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors   : `ProjectFixturesRailLabel`, `ProjectFixturesTryte5` + 4 exits.   | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Module Seal      : `FixturesModuleID`, `FixturesSealed` & Block 4 A.5 proof ref.    | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate      : `CanCommitFixtures`, `CommitFixtures` & `@closing_contract`.     | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rdKey: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.      | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Flight Card & Readiness Probes | Z=0 EXEC ]------------------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `BuildFixturesProofSheet` once (1x), stamps `FixturesFlightCard` & exposes readiness.  | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Sandwich Effect guarantees no fixture baton commits until Block 4 clears `>= StatusAwait`.          | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `BuildFixturesFlightCard`, `IsFixturesReady` & `FixturesStatusLabel`.                               | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Flight Card & Readiness Port ([MIN/REQ]) ]---------------------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: `BuildFixturesFlightCard`, `IsFixturesReady` & `FixturesStatusLabel` ] - - - - - - - - -   | || [GRP] C.1.1.a   ||
// BuildFixturesFlightCard populates a FixturesFlightCard once (1x) from BuildFixturesProofSheet.                    // | || [C.1] DOC_FC1   ||
//                                                                                                                   // | || [C.1] DOC_FC2   ||
// Parameters: capVal - capacity scalar passed to BuildFixturesProofSheet.                                           // | || [C.1] DOC_FC3   ||
// Returns   : FixturesFlightCard with BatonMask=0x01 strictly when EarnedBaton != 0.                                // | || [C.1] DOC_FC4   ||
// Invariants: Single-pass (1x) evaluation; zero duplicate preflight calls.                                          // | || [C.1] DOC_FC5   ||
// DAR       : Carries EscalationCode verbatim from Block 4 A.5 proof sheet.                                         // | || [C.1] DOC_FC6   ||
func BuildFixturesFlightCard(capVal uint32) FixturesFlightCard {                                                     // | || [C.1] FN_FC     ||
    ps := BuildFixturesProofSheet(capVal)                                                                            // | || [C.1] FC_GATE   ||
    card := FixturesFlightCard{                                                                                      // | || [C.1] FC_LIT    ||
        DarCode: uint32(ps.EscalationCode), MacroCPI: ps.Sec2Validate, MicroSI: ps.T4Verdict,                        // | || [C.1] FC_F1     ||
    }                                                                                                                // | || [C.1] FC_END    ||
    if ps.EarnedBaton != 0 { card.BatonMask = 0x01 }                                                                 // | || [C.1] FC_BATON  ||
    return card                                                                                                      // | || [C.1] FC_RET    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
// IsFixturesReady returns true when BuildFixturesProofSheet(FixturesIdealCap) earns a baton.                        // | || [C.1] DOC_RDY   ||
func IsFixturesReady() bool {                                                                                        // | || [C.1] FN_RDY    ||
    return BuildFixturesProofSheet(FixturesIdealCap).EarnedBaton != 0                                                // | || [C.1] RDY_RET   ||
}                                                                                                                    // | || [C.1] RDY_END   ||
// FixturesStatusLabel returns "READY" or "UNAVAILABLE" for Clean Water Filter diagnostics.                          // | || [C.1] DOC_STS   ||
func FixturesStatusLabel() string {                                                                                  // | || [C.1] FN_STS    ||
    if IsFixturesReady() { return "READY" }                                                                          // | || [C.1] STS_OK    ||
    return "UNAVAILABLE"                                                                                             // | || [C.1] STS_BAD   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Tryte5 Projectors | Z=0 PROJECT ]---------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `FixturesFlightCard` onto Double-Rail labels and Track 0 Tryte5 sentinels (`243..249`).    | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe stopping comes first so CI observes exact fixture health without silent error masking.         | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Non-`+1:PROCEED` outcomes reverse-walk `Closing <-- Audit <-- Body` back to Block 2/1 ruler.        | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop 4 Exits & DAR Projectors ([MIN/REQ]) ]--------------------------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: `ProjectFixturesRailLabel` & `ProjectFixturesTryte5` ] - - - - - - - - - - - - - - - - -   | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Hermetic sandboxes & loopback doubles ready across all 4 suites )                   | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Standing cap=0 fixture probe holding cleanly at rest )                              | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Out-of-corridor capacity or temp fixture fault refused cleanly )                    | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Drifted canary pins or unready era hub locks fixtures closed )                      | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
// ProjectFixturesRailLabel projects a FixturesFlightCard onto its Double-Rail posture label.                        // | || [C.2] DOC_PRL   ||
func ProjectFixturesRailLabel(card FixturesFlightCard) string {                                                      // | || [C.2] FN_PRL    ||
    if card.MacroCPI <= 0 || card.MicroSI <= int8(era.StatusHalt) { return "TRIP:HALT" }                             // | || [C.2] PRL_H     ||
    if card.MicroSI == int8(era.StatusRollback) { return "THROW:ROLLBACK" }                                          // | || [C.2] PRL_R     ||
    if card.MicroSI == int8(era.StatusAwait) { return "CLEAR:AWAIT" }                                                // | || [C.2] PRL_A     ||
    return "CLEAR:PROCEED"                                                                                         // ==| || [C.2] PRL_PR    ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
// ProjectFixturesTryte5 projects a FixturesFlightCard onto its Track 0 Tryte5 octet (243..249).                     // | || [C.2] DOC_PT5   ||
func ProjectFixturesTryte5(card FixturesFlightCard) uint8 {                                                          // | || [C.2] FN_PT5    ||
    if card.MacroCPI <= 0 || card.MicroSI <= int8(era.StatusHalt) { return 243 }                                     // | || [C.2] PT5_H     ||
    if card.MicroSI == int8(era.StatusRollback) { return 249 }                                                       // | || [C.2] PT5_R     ||
    if card.MicroSI == int8(era.StatusAwait) { return 245 }                                                          // | || [C.2] PT5_A     ||
    return 246                                                                                                     // ==| || [C.2] PT5_PR    ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Module Seal & Proof Card Reference | Z=0 RECORD ]-----------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `FixturesModuleID` matching Block 1 `@id` and `FixturesSealed` earned baton constant.     | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives all 4 Clean Water Filter suites an O(1) compile-time readiness seal.                          | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of commit checks.          | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Identity Constant & Earned Baton ([MIN/REQ]) ]---------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: `FixturesModuleID` & `FixturesSealed` ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
// FixturesModuleID publishes the dot-separated test common identity matching Block 1 @id.                           // | || [C.3] DOC_ID    ||
const FixturesModuleID string = "omnicode.open_source_era.tests.common"                                              // | || [C.3] SEAL_ID   ||
// FixturesSealed is the earned compile-time joint baton certifying Block 1..5 closure (1).                          // | || [C.3] DOC_SLD   ||
const FixturesSealed uint32 = 1                                                                                    // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Gate & @closing_contract | Z=0 COMMIT ]-----------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law via `CanCommitFixtures` / `CommitFixtures` and declares `@closing_contract`.    | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Ensures fixture readiness commits ONLY on verified `+1:PROCEED` or `0:AWAIT` with earned baton.     | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `CanCommitFixtures` checks POD pins in O(1); `CommitFixtures` returns `(FixturesFlightCard, error)`.| || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic Commit Gate ([STD]) ]------------------------------------------------ | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: `CanCommitFixtures` & `CommitFixtures` ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
// CanCommitFixtures returns true strictly when card satisfies Commit Law invariants cleanly.                        // | || [C.4] DOC_CAN   ||
func CanCommitFixtures(card FixturesFlightCard) bool {                                                               // | || [C.4] FN_CAN    ||
    return FixturesSealed == 1 && FixturesModuleID != "" &&                                                          // | || [C.4] CAN_SLD   ||
        card.BatonMask != 0 && card.DarCode == 0 &&                                                                  // | || [C.4] CAN_BTN   ||
        card.MacroCPI > 0 && card.MicroSI >= int8(era.StatusAwait) && card.Reserved == 0                           // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
// CommitFixtures verifies CanCommitFixtures before returning the verified FixturesFlightCard.                       // | || [C.4] DOC_CMT   ||
func CommitFixtures(card FixturesFlightCard) (FixturesFlightCard, error) {                                           // | || [C.4] FN_CMT    ||
    if !CanCommitFixtures(card) { return FixturesFlightCard{}, ErrFixturesPrecondition }                             // | || [C.4] CMT_CHK   ||
    return card, nil                                                                                               // ==| || [C.4] CMT_OK    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | @closing_contract class=go_closing.pkg | archetype=go_closing_port | role=library_package                       | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=pkg_exec | flight_card=true | readiness_probe=true | module_id=true                | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ zero_deps=true | cgo=false | no_leak=true | audience=tri | schema_tier=standard              | || [C.4] CONTR_5   ||
// || | @closing_contract+ subsections=4 | groups=4                                                                     | || [C.4] CONTR_6   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Guarantees shared test fixtures never touch real secrets or live network endpoints.    : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes `FixturesModuleID`, `FixturesSealed` & 16B Proof Sheet readiness to    : || [C.5] INTERMED  ||
// ||   :   all 4 Clean Water Filter suites cleanly under `go_closing.pkg`.                                             : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Go 1.26 fixture closing port with Double-Rail projectors,      : || [C.5] ENGINE    ||
// ||   :   atomic commit gates, 4-state witnesses & derived ALGO-02 V2 3rd key cleanly.                                : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Hermetic temp sandboxes & loopback doubles ready across all 4 tiers.       : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Cap=0 standby check resting cleanly before suite execution.                : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Out-of-bounds capacity or fixture write failure rejected cleanly.          : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken canary pins or unready era hub locks fixture exports closed.        : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key 2 Chronicles 35:22 (open:WEB) [C49.83[0---+]]                                            : || [C.5] THIRD_REF ||
// ||   :   "Nevertheless Josiah would not turn his face from him, but disguised himself, that he might fight with him, : || [C.5] THIRD_TXT ||
// ||   :   and didn't listen to the words of Neco from the mouth of God, and came to fight in the valley of Megiddo."  : || [C.5] THIRD_TX2 ||
// ||   :   Triadic origin: [C37.45[-0+--]] + [C86.64[-+0-0]] -> [C49.83[0---+]]                                        : || [C.5] ANCHOR    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
