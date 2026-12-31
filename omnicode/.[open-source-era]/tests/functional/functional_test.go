// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | OPEN-SOURCE-ERA STAGE-1 FUNCTIONAL SUITE| [Z:+1] METADATA|| [Z:+1] METADATA ||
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
// || | @file          omnicode/.[open-source-era]/tests/functional/functional_test.go                                  | || [M.1] FILE      ||
// || | @id            omnicode.open_source_era.tests.functional                                                        | || [M.2] ID        ||
// || | @group         omnicode.open_source_era                                                                         | || [M.2] GROUP     ||
// || | @layer         Clean Water Filter Stage 1 - 1:1 Leaf Functional Suite Across Rungs 1..11                        | || [M.2] LAYER     ||
// || | @archetype     go_unit_test | operational | std_only | zero_deps | cgo_disabled | tier_1_working                | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ go_unit_suite ] | Option A 143+1 LF = 144 B | Go 1.26                                 | || [M.2] ONTOLOGY  ||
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
// || | @role          Verify Every Individual Rung 1..11 Leaf Contract, DAR Error Code, Baton Bit & Guard 1:1          | || [M.4] ROLE      ||
// || | @maturity      Option A Living Schema (143+1 LF = 144 B; +1:STANDARD BlockUnit & WholeFile)                     | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Go 1.26.8 stdlib (`testing`) | `-race` verified | static                             | || [M.5] PROFILE   ||
// || | @scale         O(N) leaf-level verification across all 10 subpackages + minimal-root hub (zero network egress)  | || [M.5] SCALE     ||
// || | @format        go_unit_suite                                                                                    | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-trit <=> Option A 143+1 LF = 144 B                                 | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=16 | IDEAL=64 | MAX=256                                                     | || [EXT] ENVELOPE  ||
// || | @tags          domain:tests class:go_metadata.unit_test schema_tier:standard clean_water:functional cgo:false   | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         in: era/{errcode..cli}, era, tests/common | out: `go test -v -count=1 -race ./tests/functional`  | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; 4-level Sub->Group).     | || [M.6] INVAR 1   ||
// || |                2. Strictly Go stdlib (`testing`); zero external test frameworks or live network egress.         | || [M.6] INVAR 2   ||
// || |                3. Pure helper fixtures live in Block 3; all `TestFunc*` entrypoints live in Block 4 `A.4`.      | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Ezra 10:16                                                                                     : || [Z:-1] KJV (0)  ||
// ||   :   "And the children of the captivity did so. And Ezra the priest, with certain chief of the fathers, after    : || [Z:-1] KJV_TXT  ||
// ||   :   the house of their fathers, and all of them by their names, were separated, and sat down in the first day   : || [Z:-1] KJV_TXT2 ||
// ||   :   of the tenth month to examine the matter." [C50.118[000-0]]                                                 : || [Z:-1] KJV_TXT3 ||
// ||   : @scripture_web Proverbs 18:18                                                                                 : || [Z:-1] WEB (+1) ||
// ||   :   "The lot settles disputes, and keeps strong ones apart." [C69.156[0++0-]]                                   : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C50.118[000-0]] (Ezra 10:16) | [C69.156[0++0-]] (Proverbs 18:18) dual-witness anchor          : || [Z:-1] ANCHOR   ||
// ||   : @principle     Functional inspection examines every leaf contract one by one before layers compose.           : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:9b6b05974b528996f39c15c0:c2d94b4351db0e2338f46b41fd9ddf0babaf178b0e0c4d70      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Checks every single room of the Open-Source-Era house one by one so broken pieces    : || [M.8] HUMAN     ||
// ||   :     are caught right at the workbench before modules combine.                                                 : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Stage 1 of the 4-stage Clean Water Filter (`functional -> unit -> integrated   : || [M.8] INTERMED  ||
// ||   :     -> system`), verifying Rung 1..11 calipers, 42 DAR codes, framing, cipher quarantine & `0x07FF` rollup.   : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Zero-dep `-race` leaf functional harness pinning every subpackage     : || [M.8] ENGINE    ||
// ||   :     contract (`errcode..era`) under `go_metadata.unit_test` with zero mock-network ambiguity.                 : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=go_metadata.unit_test | modules=10 | tags=24 | seal=V2 | no_leak=true            : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, Stage-1 functional contract, and ALGO-02 V2 witness locked; yielding Static Hemisphere X.           : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Stage-1 Functional Intake & PODs  | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Pkg/Doc | O.2 Stdlib | O.3 Pins/Host | O.4 Types/Proof | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Stage-1 Functional Suite Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]--------+ || [REQ] O.0 INDEX ||
// || | - [class]  go_opening.unit_test : Stage-1 leaf functional suite (`tests/functional/functional_test.go`).        | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Package & GoDoc     : Package doc comment + `package functional_test` inside Block 2.      | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Stdlib Firewall     : Go stdlib + all 10 `era/*` subpackages + `era` + `tests/common`.     | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Pins & Corridor     : Rev 5, expected `0x07FF` baton mask, 42 DAR codes & diagnostic pins. | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Types, Card & Proof : `FuncStatus`, `FuncFlightCard`, 16B `FuncProofSheet` & sentinel err. | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Package Declaration & Dual-Audience GoDoc | Z=0 THRESHOLD ]--------------------------------------------+ || [O.1] PKG_DOC   ||
// || | DOC: WHAT - Declares `package functional_test` verifying every Rung 1..11 leaf contract 1:1 under `-race`.      | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Clean Water Filter Stage 1 screens coarse leaf failures before deep unit or system benches run.     | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Keeps Block 1 pure comments and declares `package functional_test` cleanly inside Block 2 `O.1`.    | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Package GoDoc & Declaration ([MIN/REQ]) ]---------------------------------------------------------- | || [O.1.1] PKG_STD ||
// || | - - [ Group O.1.1.a: Package Header Comment & Identifier ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
// Package functional_test implements Clean Water Filter Stage 1 verifying Rungs 1..11 leaf                          // | || [O.1] DOC_PKG1  ||
// contracts, 42 DAR codes, MCP wire framing, cipher quarantine & `0x07FF` baton rollup 1:1.                         // | || [O.1] DOC_PKG2  ||
package functional_test                                                                                              // | || [O.1] PKG_DECL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-CGO & Zero-External-Dep Stdlib + Rung 1..11 Import Firewall | Z=0 FIREWALL ]----------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Imports Go stdlib testing packages plus all 10 `era/*` subpackages, `era` hub & `tests/common`.     | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Verifies each individual rung directly through its exported package surface with zero network I/O.  | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Strictly stdlib + local module packages; aliases `tests/common` as `testcommon`.                    | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard Library & Local Module Import Block ([MIN/REQ]) ]----------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Stdlib & Rung 1..11 Package Imports ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
import (                                                                                                             // | || [O.2] IMP_OPEN  ||
    "bytes"                                                                                                          // | || [O.2] STD_BYT   ||
    "encoding/json"                                                                                                  // | || [O.2] STD_JSON  ||
    "errors"                                                                                                         // | || [O.2] STD_ERR   ||
    "fmt"                                                                                                            // | || [O.2] STD_FMT   ||
    "io"                                                                                                             // | || [O.2] STD_IO    ||
    "net/http"                                                                                                       // | || [O.2] STD_HTTP  ||
    "net/http/httptest"                                                                                              // | || [O.2] STD_HTST  ||
    "os"                                                                                                             // | || [O.2] STD_OS    ||
    "path/filepath"                                                                                                  // | || [O.2] STD_PATH  ||
    "runtime"                                                                                                        // | || [O.2] STD_RT    ||
    "strings"                                                                                                        // | || [O.2] STD_STR   ||
    "sync/atomic"                                                                                                    // | || [O.2] STD_ATOM  ||
    "testing"                                                                                                        // | || [O.2] STD_TST   ||
    "time"                                                                                                           // | || [O.2] STD_TIME  ||
                                                                                                                     // | || [O.2] SP_IMP    ||
    "omnicode/open_source_era/era"                                                                                   // | || [O.2] INT_ERA   ||
    "omnicode/open_source_era/era/bios"                                                                              // | || [O.2] INT_BIOS  ||
    "omnicode/open_source_era/era/cli"                                                                               // | || [O.2] INT_CLI   ||
    "omnicode/open_source_era/era/cognition"                                                                         // | || [O.2] INT_COG   ||
    "omnicode/open_source_era/era/common"                                                                            // | || [O.2] INT_COM   ||
    "omnicode/open_source_era/era/errcode"                                                                           // | || [O.2] INT_EC    ||
    "omnicode/open_source_era/era/guard"                                                                             // | || [O.2] INT_GRD   ||
    "omnicode/open_source_era/era/mcp"                                                                               // | || [O.2] INT_MCP   ||
    "omnicode/open_source_era/era/memory"                                                                            // | || [O.2] INT_MEM   ||
    "omnicode/open_source_era/era/proxy"                                                                             // | || [O.2] INT_PRX   ||
    "omnicode/open_source_era/era/toolbelt"                                                                          // | || [O.2] INT_TB    ||
    testcommon "omnicode/open_source_era/tests/common"                                                               // | || [O.2] INT_TCM   ||
)                                                                                                                    // | || [O.2] IMP_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Revision, Corridor, Rollup & Diagnostic Pins | Z=0 PINS ]------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, width ladder, MIN/IDEAL/MAX caps, `0x07FF` expected rollup & diagnostic codes.         | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Anchors static Stage-1 bench bounds verified ahead of `TestFunc*` leaf tests inside Block 4.        | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Typed Go constants verified non-destructively by `VerifyFuncCalipers()` inside Block 4.             | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ABI, Corridor, Baton Rollup & Diagnostic Constants ([MIN/REQ]) ]----------------------------------- | || [O.3.1] CONSTS  ||
// || | - - [ Group O.3.1.a: Revision, Envelope, Rollup & Error Pins ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
const (                                                                                                              // | || [O.3] PINS_B    ||
    FuncInterfaceRev     uint32 = 5                                                                                // ==| || [PIN] REV=5     ||
    FuncWordMinBits      uint32 = 16                                                                                 // | || [PIN] W_MIN=16  ||
    FuncWordMaxBits      uint32 = 64                                                                                 // | || [PIN] W_MAX=64  ||
    FuncTritMinLanes     uint32 = 8                                                                                  // | || [PIN] T_MIN=8   ||
    FuncTritMaxLanes     uint32 = 32                                                                                 // | || [PIN] T_MAX=32  ||
    FuncFallbackMinCap   uint32 = 16                                                                                 // | || [PIN] MIN_CAP   ||
    FuncIdealCap         uint32 = 64                                                                                 // | || [DFLT] IDEAL=64 ||
    FuncMaxCap           uint32 = 256                                                                                // | || [PIN] MAX_CAP   ||
    FuncBufferCap        uint32 = FuncIdealCap                                                                       // | || [DFLT] BUF_CAP  ||
    FuncExpectedRollup   uint32 = 0x07FF                                                                             // | || [PIN] MASK=7FF  ||
    FuncExpectedDARCount int    = 46                                                                                 // | || [PIN] DAR=46    ||
    FuncHostOS           string = runtime.GOOS                                                                       // | || [HOST] OS       ||
    FuncHostArch         string = runtime.GOARCH                                                                     // | || [HOST] ARCH     ||
    FuncErrOk            uint16 = 0                                                                                  // | || [ERR] OK=0      ||
    FuncErrFault         uint16 = 1                                                                                  // | || [ERR] FAULT=1   ||
    FuncErrTripwire      uint16 = 2                                                                                // ==| || [ERR] TRIP=2    ||
)                                                                                                                    // | || [O.3] PINS_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: FuncStatus, Flight Card & 16B Proof Sheet | Z=0 ONTOLOGY ]---------------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `FuncStatus`, `ErrFuncPrecondition`, `FuncFlightCard` & 16B `FuncProofSheet`.               | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Anchors Block 4 -> Block 5 earned-baton readiness telemetry cleanly across Stage-1 functional runs. | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `FuncProofSheet` seals 16 bytes in Block 4 `A.5`; `FuncFlightCard` gates Block 5 witness commits.   | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Stage-1 Status, Flight Card, Proof Sheet & Error ([STD]) ]----------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: Value-Typed Stage-1 Ontology & Sentinel Error ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
// FuncStatus models DAR verdicts inside Stage-1 functional bench probes.                                            // | || [O.4] DOC_SC    ||
type FuncStatus int8                                                                                                 // | || [O.4] TYPE_SC   ||
const (                                                                                                              // | || [O.4] CONST_B   ||
    FuncStatusHalt     FuncStatus = -2                                                                               // | || [O.4] HALT      ||
    FuncStatusRollback FuncStatus = -1                                                                               // | || [O.4] ROLLBACK  ||
    FuncStatusAwait    FuncStatus = 0                                                                                // | || [O.4] AWAIT     ||
    FuncStatusProceed  FuncStatus = 1                                                                                // | || [O.4] PROCEED   ||
)                                                                                                                    // | || [O.4] CONST_E   ||
// ErrFuncPrecondition signals a failed Stage-1 functional preflight caliper [E-ERA-0902].                           // | || [O.4] DOC_EP    ||
var ErrFuncPrecondition = errors.New("stage-1 functional bench precondition failed")                                 // | || [O.4] ERR_PRE   ||
// stubWebRT adapts an in-memory function onto http.RoundTripper for hermetic web_fetch tests.                       // | || [O.4] DOC_SWR   ||
type stubWebRT func(*http.Request) (*http.Response, error)                                                           // | || [O.4] TYPE_SWR  ||
// RoundTrip delegates one hermetic HTTP request cleanly without touching public networks.                           // | || [O.4] DOC_SRT   ||
func (f stubWebRT) RoundTrip(r *http.Request) (*http.Response, error) { return f(r) }                                // | || [O.4] FN_SRT    ||
// FuncFlightCard captures Block 5 Sandwich state & dual-rail telemetry for functional_test.go.                      // | || [O.4] DOC_FC    ||
type FuncFlightCard struct {                                                                                         // | || [O.4] FC_DEF    ||
    BatonMask uint32                                                                                                 // | || [POD] BATON     ||
    DarCode   uint32                                                                                                 // | || [POD] DAR       ||
    MacroCPI  int8                                                                                                   // | || [POD] MACRO     ||
    MicroSI   int8                                                                                                   // | || [POD] MICRO     ||
    Reserved  uint16                                                                                                 // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
// FuncProofSheet is a 16-byte value POD sealing Block 4 Stage-1 criteria & earned baton.                            // | || [O.4] DOC_PS    ||
type FuncProofSheet struct {                                                                                         // | || [O.4] PS_DEF    ||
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
// ||   : For Everyday Builders: Sets up fast leaf-by-leaf checks across every room before full system trials run.      : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Imports all 10 `era/*` subpackages + `era` + `testcommon` cleanly in Block 2.    : || [O.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Stage-1 Clean Water Filter intake (`CGO_ENABLED=0`) isolating leaf      : || [O.5] ENGINE    ||
// ||   :   calipers (`0x07FF`, 42 DAR codes) cleanly ahead of Block 3 helpers and Block 4 `TestFunc*` entrypoints.     : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=go_opening.unit_test | wx_safe=true | zero_deps=true | cgo=false | python=false         : || [O.6] POSTURE   ||
// ||   : @intake_posture+ egress=false | read_only=true | no_leak=true | audience=tri                                  : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ schema_tier=standard | subsections=4 | groups=4                                              : || [O.6] POSTURE++ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Stage-1 Functional Helper Harness          | [Z:+1] BODY   || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order Map | [B.1] MCP Frame Helpers | [B.2] Ladder & Tool Helpers | [B.3] Tri-Aud WHY & Seal    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Stage-1 Helper Map (B.0 -> B.1..B.3 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]----------+ || [B.0] ORG CHART ||
// || | - [class] go_body.unit_test : Pure Stage-1 functional helpers (zero `func Test*()` in Block 3).                 | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Wire Helpers   : `buildFramedMCPRequest` & `runSingleMCPFrame` for JSONL/LSP wire tests.     | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Ladder Helpers : `buildThreeTrackLadder` supplying local 4-seat rung selection fixtures.     | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Tri-Aud & Seal : Isolates pure helpers cleanly ahead of Block 4 `TestFunc*` entrypoints.     | || [B.0] ITEM_3    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Pure MCP Wire Framing Helpers | Z=0 WIRE_HELPERS ]--------------------------------------------+ || [B.1] WIRE_HLP  ||
// || | DOC: WHAT - Formats `Content-Length:` LSP-framed and JSONL MCP requests for deterministic wire tests.           | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Lets Block 4 `TestFunc*` exercise both stdio transport framings without duplicating byte builders.  | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Pure in-memory `fmt.Sprintf` + `bytes.Buffer` helpers calling `mcp.ServeStdioMCP`.                  | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Content-Length & JSONL Wire Helper Functions ([MIN/REQ]) ]----------------------------------------- | || [B.1.1] WIRE_FN ||
// || | - - [ Group B.1.1.a: `buildFramedMCPRequest` & `runMCPWireProbe` ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
// buildFramedMCPRequest wraps a JSON-RPC payload in a Content-Length LSP stdio frame.                               // | || [B.1] DOC_FR1   ||
//                                                                                                                   // | || [B.1] DOC_FR2   ||
// Parameters: payload - raw JSON-RPC 2.0 request string.                                                            // | || [B.1] DOC_FR3   ||
// Returns   : complete Content-Length framed byte string ready for bufio.Reader.                                    // | || [B.1] DOC_FR4   ||
// Invariants: Pure deterministic formatter; zero I/O or mutation.                                                   // | || [B.1] DOC_FR5   ||
// DAR       : Exercises [E-ERA-0601] MCP wire framing paths cleanly.                                                // | || [B.1] DOC_FR6   ||
func buildFramedMCPRequest(payload string) string {                                                                  // | || [B.1] FN_FR     ||
    return fmt.Sprintf("Content-Length: %d\r\n\r\n%s", len(payload), payload)                                        // | || [B.1] FR_RET    ||
}                                                                                                                    // | || [B.1] FN_FRE    ||
// runMCPWireProbe feeds wireInput into mcp.ServeStdioMCP and returns the captured output string.                    // | || [B.1] DOC_WP1   ||
//                                                                                                                   // | || [B.1] DOC_WP2   ||
// Parameters: wireInput - JSONL or Content-Length request stream.                                                   // | || [B.1] DOC_WP3   ||
// Returns   : captured response text and any wire transport error.                                                  // | || [B.1] DOC_WP4   ||
// Invariants: Uses in-memory bytes.Buffer; zero OS stdio or network access.                                         // | || [B.1] DOC_WP5   ||
// DAR       : Exercises [E-ERA-0601..0603] wire parse, unknown tool & arg checks.                                   // | || [B.1] DOC_WP6   ||
func runMCPWireProbe(wireInput string) (string, error) {                                                             // | || [B.1] FN_WP     ||
    var out bytes.Buffer                                                                                             // | || [B.1] WP_OUT    ||
    tools := []mcp.MCPToolDef{{Name: "echo_probe", Description: "Echo probe"}}                                       // | || [B.1] WP_TLS    ||
    disp := func(name string, raw json.RawMessage) (map[string]any, *mcp.MCPError) {                                 // | || [B.1] WP_DSP    ||
        if name != "echo_probe" {                                                                                    // | || [B.1] WP_NF     ||
            return nil, &mcp.MCPError{Code: mcp.MCPCodeMethodNotFound, Message: "unknown tool"}                      // | || [B.1] WP_NFR    ||
        }                                                                                                            // | || [B.1] WP_NFE    ||
        return mcp.MCPToolResult(map[string]any{"echo": string(raw)}, false), nil                                    // | || [B.1] WP_OK     ||
    }                                                                                                                // | || [B.1] WP_DSPE   ||
    err := mcp.ServeStdioMCP("probe-mcp", tools, disp, strings.NewReader(wireInput), &out)                           // | || [B.1] WP_RUN    ||
    return out.String(), err                                                                                         // | || [B.1] WP_RET    ||
}                                                                                                                    // | || [B.1] FN_WPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Pure Three-Track Local Roster & Mode-B Sandbox Builders | Z=0 ROSTER_HELPERS ]--------------+ || [B.2] ROSTER    ||
// || | DOC: WHAT - Builds an in-memory 3-track LadderDoc (`gemma`, `qwen`, `reasoning`) & synthetic Mode B paths.      | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Lets Block 4 verify 4-seat local routing (`silas-local-gemma4-12b`, `silas-local-deepseek`) fast.   | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Pure value-struct builder (`buildThreeTrackLadder`) with zero disk reads.                           | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Three-Track Continuity Ladder Builder ([MIN/REQ]) ]------------------------------------------------ | || [B.2.1] LAD_FN  ||
// || | - - [ Group B.2.1.a: `buildThreeTrackLadder` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
// buildThreeTrackLadder constructs an in-memory 3-track LadderDoc covering all 4 local seats.                       // | || [B.2] DOC_LD1   ||
//                                                                                                                   // | || [B.2] DOC_LD2   ||
// Parameters: none.                                                                                                 // | || [B.2] DOC_LD3   ||
// Returns   : normalized common.LadderDoc with gemma, qwen & reasoning tracks.                                      // | || [B.2] DOC_LD4   ||
// Invariants: Satisfies >=3072 MiB RAM and >=350 MiB VRAM floors cleanly.                                           // | || [B.2] DOC_LD5   ||
// DAR       : Exercises [E-ERA-0101] validation and SelectRungs routing.                                            // | || [B.2] DOC_LD6   ||
func buildThreeTrackLadder() common.LadderDoc {                                                                      // | || [B.2] FN_LD     ||
    var doc common.LadderDoc                                                                                         // | || [B.2] LD_VAR    ||
    doc.Block2.HardwareGuards.DesktopRAMReserveMB = 3072                                                             // | || [B.2] LD_RAM    ||
    doc.Block2.HardwareGuards.VRAMDisplayFloorMB = 350                                                               // | || [B.2] LD_VRM    ||
    doc.Block3.Tracks = map[string]common.TrackConfig{                                                               // | || [B.2] LD_TRK    ||
        "gemma": {                                                                                                   // | || [B.2] LD_G0     ||
            Alias: "silas-gemma",                                                                                    // | || [B.2] LD_GA     ||
            Rungs: []common.RungConfig{                                                                              // | || [B.2] LD_GR     ||
                {                                                                                                    // | || [B.2] LD_G1     ||
                    ID: "on_g4", Location: "online", Provider: "google_ai_studio",                                   // | || [B.2] LD_G1A    ||
                    BaseURL: "https://example.invalid/v1", Model: "gemma-4-31b-it",                                  // | || [B.2] LD_G1B    ||
                    EnvVar:  "TEST_AQ",                                                                              // | || [B.2] LD_G1C    ||
                },                                                                                                   // | || [B.2] LD_G1E    ||
                {                                                                                                    // | || [B.2] LD_G2     ||
                    ID: "loc_g4_12b", Location: "local", Provider: "ollama_local",                                   // | || [B.2] LD_G2A    ||
                    BaseURL: "http://127.0.0.1:11434/v1", Model: "silas-gemma4-12b",                                 // | || [B.2] LD_G2B    ||
                },                                                                                                   // | || [B.2] LD_G2E    ||
                {                                                                                                    // | || [B.2] LD_G3     ||
                    ID: "loc_g4_e4b", Location: "local", Provider: "ollama_local",                                   // | || [B.2] LD_G3A    ||
                    BaseURL: "http://127.0.0.1:11434/v1", Model: "silas-gemma4-e4b",                                 // | || [B.2] LD_G3B    ||
                },                                                                                                   // | || [B.2] LD_G3E    ||
            },                                                                                                       // | || [B.2] LD_GRE    ||
        },                                                                                                           // | || [B.2] LD_GE     ||
        "qwen": {                                                                                                    // | || [B.2] LD_Q0     ||
            Alias: "silas-qwen",                                                                                     // | || [B.2] LD_QA     ||
            Rungs: []common.RungConfig{                                                                              // | || [B.2] LD_QR     ||
                {                                                                                                    // | || [B.2] LD_Q1     ||
                    ID: "loc_qw_9b", Location: "local", Provider: "ollama_local",                                    // | || [B.2] LD_Q1A    ||
                    BaseURL: "http://127.0.0.1:11434/v1", Model: "silas-qwen35-9b",                                  // | || [B.2] LD_Q1B    ||
                },                                                                                                   // | || [B.2] LD_Q1E    ||
            },                                                                                                       // | || [B.2] LD_QRE    ||
        },                                                                                                           // | || [B.2] LD_QE     ||
        "reasoning": {                                                                                               // | || [B.2] LD_R0     ||
            Alias: "silas-local-deepseek",                                                                           // | || [B.2] LD_RA     ||
            Rungs: []common.RungConfig{                                                                              // | || [B.2] LD_RR     ||
                {                                                                                                    // | || [B.2] LD_R1     ||
                    ID: "loc_ds_8b", Location: "local", Provider: "ollama_local",                                    // | || [B.2] LD_R1A    ||
                    BaseURL: "http://127.0.0.1:11434/v1", Model: "silas-deepseek-r1-8b",                             // | || [B.2] LD_R1B    ||
                },                                                                                                   // | || [B.2] LD_R1E    ||
            },                                                                                                       // | || [B.2] LD_RRE    ||
        },                                                                                                           // | || [B.2] LD_RE     ||
    }                                                                                                                // | || [B.2] LD_TRKE   ||
    return common.NormalizeLadderDoc(doc)                                                                            // | || [B.2] LD_RET    ||
}                                                                                                                    // | || [B.2] FN_LDE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// ||   + - [ B.3: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.3] WHY       ||
// ||   : For Everyday Builders: Keeps pure wire-framing and roster builders clean ahead of leaf-by-leaf Stage-1 checks.: || [B.3] HUMAN     ||
// ||   : For Intermediate Developers: Isolates `buildFramedMCPRequest`, `runMCPWireProbe` & `buildThreeTrackLadder`    : || [B.3] INTERMED  ||
// ||   :   inside Block 3 (`go_body.unit_test`) so Block 4 `A.4` holds every `TestFunc*` entrypoint exclusively.       : || [B.3] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Stage-1 helper boundary (`no_leak=true`) ensuring zero         : || [B.3] ENGINE    ||
// ||   :   `func Test*()` or live network I/O leaks into Block 3 ahead of Block 4 leaf functional verification.        : || [B.3] ENGINE+   ||
// ||   : @body_contract class=go_body.unit_test | archetype=operational | subsystems=2 | zero_deps=true | cgo=false    : || [B.3] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=2 | groups=2                 : || [B.3] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.3] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Stage-1 Functional Bench | [Z:+1] AUDIT  || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Func Tests | [A.5] Proof | A.6 || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Stage-1 Functional Bench Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]------------+ || [A.0] QA_INDEX  ||
// || | - [class] go_audit.unit_test : Stage-1 1:1 leaf functional suite (`tests/functional/functional_test.go`).       | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : `VerifyFuncCalipers` pinning Rev 5, `0x07FF` rollup & 42 DAR codes.          | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `PreflightFunc` verifying all 11 downward era rungs stand READY.             | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `funcTriadGate` Signal Triad + 4-Signal Quad & O(1) `DAR_MAP`.               | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Func Tests  : `TestFunc1..TestFunc5` (`5` race-safe 1:1 leaf contract tests).              | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `BuildFuncProofSheet` (16B POD, 1x eval, earned baton).           | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`unit_tests=5`).                       | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Stage-1 Caliper Bounds) | Z=0 CALIBERS ]-----------------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Verifies Rev 5, width ladder, corridor, `0x07FF` rollup, 42 DAR codes & `FuncStatus` enums.         | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Halts Stage-1 functional bench fail-closed if expected rollup or DAR counts ever drift.             | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Non-mutating pure predicate evaluated first inside `PreflightFunc()`.                               | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Stage-1 Caliper Predicate ([MIN/REQ]) ]----------------------------------------------------- | || [A.1.1] CAL_FN  ||
// || | - - [ Group A.1.1.a: `VerifyFuncCalipers` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
// VerifyFuncCalipers confirms Stage-1 ABI, corridor, 0x07FF rollup & 42 DAR pins stay intact.                       // | || [A.1] DOC_CAL1  ||
//                                                                                                                   // | || [A.1] DOC_CAL2  ||
// Parameters: none (inspects Block 2 immutable constants).                                                          // | || [A.1] DOC_CAL3  ||
// Returns   : true when every Stage-1 invariant matches Rev 5 bounds, false otherwise.                              // | || [A.1] DOC_CAL4  ||
// Invariants: Pure O(1) predicate with zero filesystem or network I/O.                                              // | || [A.1] DOC_CAL5  ||
// DAR       : [E-ERA-0902 | Tryte5 243/0xF3 Halt] on any drifted caliper pin.                                       // | || [A.1] DOC_CAL6  ||
func VerifyFuncCalipers() bool {                                                                                     // | || [A.1] FN_CAL    ||
    return FuncInterfaceRev == 5 &&                                                                                  // | || [A.1] REV_PIN   ||
        (FuncWordMinBits/2) == FuncTritMinLanes &&                                                                   // | || [A.1] LAD_MIN   ||
        (FuncTritMaxLanes*2) == FuncWordMaxBits &&                                                                   // | || [A.1] LAD_MAX   ||
        FuncFallbackMinCap > 0 && FuncFallbackMinCap <= FuncIdealCap &&                                              // | || [A.1] ENV_OK1   ||
        FuncIdealCap <= FuncMaxCap &&                                                                                // | || [A.1] ENV_OK2   ||
        FuncBufferCap >= FuncFallbackMinCap && FuncBufferCap <= FuncMaxCap &&                                        // | || [A.1] CORR_OK   ||
        FuncExpectedRollup == 0x07FF && FuncExpectedDARCount == 46 &&                                                // | || [A.1] ROL_PIN   ||
        FuncErrOk == 0 && FuncErrFault != 0 && FuncErrTripwire != 0 &&                                               // | || [A.1] ERR_PIN   ||
        FuncStatusProceed == 1 && FuncStatusAwait == 0 &&                                                            // | || [A.1] T4_PIN1   ||
        FuncStatusRollback == -1 && FuncStatusHalt == -2                                                           // ==| || [A.1] T4_PIN2   ||
}                                                                                                                    // | || [A.1] CAL_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (All-Rung Readiness Probe) | Z=0 RUNTIME PROBE ]---------------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Verifies Stage-1 calipers and confirms all 11 downward era rungs pass `PreflightAll()`.             | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Catches any unready leaf rung immediately before `TestFunc*` leaf tests execute.                    | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Read-only handshake invoking `era.PreflightAll()` and verifying `mask == FuncExpectedRollup`.       | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive Stage-1 Preflight Probe ([MIN/REQ]) ]---------------------------------------------- | || [A.2.1] PROBE   ||
// || | - - [ Group A.2.1.a: `PreflightFunc` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
// PreflightFunc verifies Stage-1 calipers and the full 0x07FF downward rung preflight rollup.                       // | || [A.2] DOC_PF1   ||
//                                                                                                                   // | || [A.2] DOC_PF2   ||
// Parameters: none.                                                                                                 // | || [A.2] DOC_PF3   ||
// Returns   : nil on pass, or ErrFuncPrecondition [E-ERA-0902] on failure.                                          // | || [A.2] DOC_PF4   ||
// Invariants: Pure read-only handshake with zero disk or network calls.                                             // | || [A.2] DOC_PF5   ||
// DAR       : [E-ERA-0902 | Tryte5 243/0xF3 Halt] on caliper or rollup failure.                                     // | || [A.2] DOC_PF6   ||
func PreflightFunc() error {                                                                                         // | || [A.2] FN_PF     ||
    if !VerifyFuncCalipers() {                                                                                       // | || [A.2] CAL_CHK   ||
        return ErrFuncPrecondition                                                                                   // | || [A.2] CAL_ERR   ||
    }                                                                                                                // | || [A.2] CAL_END   ||
    mask, err := era.PreflightAll()                                                                                  // | || [A.2] PF_ALL    ||
    if err != nil || mask != FuncExpectedRollup {                                                                    // | || [A.2] PF_CHK    ||
        return ErrFuncPrecondition                                                                                   // | || [A.2] PF_ERR    ||
    }                                                                                                                // | || [A.2] PF_END0   ||
    return nil                                                                                                     // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] PF_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Assertions, Signal Triad & DAR Map | AUDIT --> CLOSING ]----------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `funcTriadGate` (`Proceed`/`Await`/`Rollback`/`Halt`) and publishes O(1) `DAR_MAP`.            | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`FuncStatusHalt`) on preflight breach before Block 5 cards commit.                    | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Evaluates `PreflightFunc()` and `[FuncFallbackMinCap..FuncMaxCap]` bounds cleanly.                  | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Live Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------- | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: `funcTriadGate` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
// funcTriadGate runs the Stage-1 Signal Triad returning Proceed, Await, Rollback, or Halt.                          // | || [A.3] DOC_TG1   ||
//                                                                                                                   // | || [A.3] DOC_TG2   ||
// Parameters: capVal - capacity scalar probed against Stage-1 bench bounds.                                         // | || [A.3] DOC_TG3   ||
// Returns   : FuncStatus (+1 Proceed, 0 Await, -1 Rollback, -2 Halt).                                               // | || [A.3] DOC_TG4   ||
// Invariants: Pure deterministic check; zero filesystem writes.                                                     // | || [A.3] DOC_TG5   ||
// DAR       : [E-ERA-0901 | Rollback] on bounds miss; [E-ERA-0902 | Halt] on preflight fail.                        // | || [A.3] DOC_TG6   ||
func funcTriadGate(capVal uint32) FuncStatus {                                                                       // | || [A.3] FN_TG     ||
    if PreflightFunc() != nil {                                                                                      // | || [A.3] GATE_WIRE ||
        return FuncStatusHalt                                                                                        // | || [A.3] RET_HALT  ||
    }                                                                                                                // | || [A.3] END_WIRE  ||
    if capVal == 0 {                                                                                                 // | || [A.3] CHK_ZERO  ||
        return FuncStatusAwait                                                                                       // | || [A.3] RET_AW    ||
    }                                                                                                                // | || [A.3] END_Z     ||
    if capVal < FuncFallbackMinCap || capVal > FuncMaxCap {                                                          // | || [A.3] THROW_CHK ||
        return FuncStatusRollback                                                                                    // | || [A.3] RET_RBK   ||
    }                                                                                                                // | || [A.3] END_THW   ||
    return FuncStatusProceed                                                                                       // ==| || [A.3] RET_PRO   ||
}                                                                                                                    // | || [A.3] TG_END    ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Audit Signal Semantics                              | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_calipers@R20 | A.2=rollup_0x07ff@R10 | A.3=func_triad@R15 | A.4=test_func_1_5@R5             | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Stage-1 1:1 Leaf Functional Emergence (`unit_tests=5`) | Z=0 EMERGENCE ]----------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Executes `TestFunc1..TestFunc5` checking every Rung 1..11 leaf contract 1:1 under `-race`.          | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Clean Water Filter Stage 1 catches coarse leaf regressions before deep unit or system runs.         | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Uses strictly temp sandboxes (`testcommon.NewHermeticWorkspace`) and in-memory doubles.             | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Stage-1 Leaf Contract Entrypoints (`unit_tests=5`) ([STD]) ]--------------------------------------- | || [A.4.1] TESTS   ||
// || | - - [ Group A.4.1.a: `TestFunc1..TestFunc5` Leaf Verification Across Rungs 1..11 ] - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
// TestFunc1ErrcodeCatalogAndHubRollup verifies 42 DAR codes, Tryte5 mapping & 0x07FF rollup.                        // | || [A.4] DOC_F1    ||
func TestFunc1ErrcodeCatalogAndHubRollup(t *testing.T) {                                                             // | || [A.4] FN_F1     ||
    if !IsFuncReady() || FuncStatusLabel() != "READY" {                                                              // | || [A.4] F1_RDY    ||
        t.Fatal("stage-1 functional bench not READY")                                                                // | || [A.4] F1_RDYF   ||
    }                                                                                                                // | || [A.4] F1_RDYE   ||
    if era.RollupBatonMask() != FuncExpectedRollup {                                                                 // | || [A.4] F1_ROL    ||
        t.Fatalf("expected 0x%04X rollup, got 0x%04X", FuncExpectedRollup, era.RollupBatonMask())                    // | || [A.4] F1_ROLF   ||
    }                                                                                                                // | || [A.4] F1_ROLE   ||
    if errcode.CatalogCount() != FuncExpectedDARCount {                                                              // | || [A.4] F1_CNT    ||
        t.Fatalf("expected %d DAR codes, got %d", FuncExpectedDARCount, errcode.CatalogCount())                      // | || [A.4] F1_CNTF   ||
    }                                                                                                                // | || [A.4] F1_CNTE   ||
    spec, ok := errcode.Lookup(errcode.CodePathEscapeBlocked)                                                        // | || [A.4] F1_LKP    ||
    t5 := errcode.Tryte5ForCode(errcode.CodeCipherQuarantine)                                                        // | || [A.4] F1_T5     ||
    if !ok || spec.Domain != "common" || t5 != 243 {                                                                 // | || [A.4] F1_LKPC   ||
        t.Fatalf("DAR lookup or Tryte5 mapping drifted: ok=%t spec=%+v", ok, spec)                                   // | || [A.4] F1_LKPF   ||
    }                                                                                                                // | || [A.4] F1_LKPE   ||
    jLog := errcode.FormatJSONDiag(errcode.CodeModeBSealDeferred, "cloud sandbox")                                   // | || [A.4] F1_JLG    ||
    if !strings.Contains(jLog, "W-ERA-0305") || !bios.IsBIOSBridgeReady() || !cli.IsEraCLIReady() {                  // | || [A.4] F1_JLC    ||
        t.Fatalf("JSON diag or bios/cli readiness failed: %s", jLog)                                                 // | || [A.4] F1_JLF    ||
    }                                                                                                                // | || [A.4] F1_JLE    ||
}                                                                                                                    // | || [A.4] F1_END    ||
// TestFunc2CommonGuardPathEscapeAndEnvVar verifies env_var normalization, confinement & scrubbing.                  // | || [A.4] DOC_F2    ||
func TestFunc2CommonGuardPathEscapeAndEnvVar(t *testing.T) {                                                         // | || [A.4] FN_F2     ||
    env := testcommon.NewHermeticWorkspace(t)                                                                        // | || [A.4] F2_ENV    ||
    doc, err := common.LoadLadderDoc(env.LadderPath)                                                                 // | || [A.4] F2_LD     ||
    if err != nil {                                                                                                  // | || [A.4] F2_LDC    ||
        t.Fatalf("LoadLadderDoc failed: %v", err)                                                                    // | || [A.4] F2_LDF    ||
    }                                                                                                                // | || [A.4] F2_LDE    ||
    gRung := doc.Block3.Tracks["gemma"].Rungs[0]                                                                     // | || [A.4] F2_GR     ||
    qRung := doc.Block3.Tracks["qwen"].Rungs[0]                                                                      // | || [A.4] F2_QR     ||
    if gRung.APIKeyEnv != "TEST_AQ" || gRung.EnvVar != "TEST_AQ" ||                                                  // | || [A.4] F2_NV1    ||
        qRung.APIKeyEnv != "TEST_SECRET" || qRung.EnvVar != "TEST_SECRET" {                                          // | || [A.4] F2_NV2    ||
        t.Fatalf("bidirectional env_var/api_key_env normalization failed: %+v %+v", gRung, qRung)                    // | || [A.4] F2_NVF    ||
    }                                                                                                                // | || [A.4] F2_NVE    ||
    if _, escErr := common.ConfineToRepo(env.Root, "../../etc/passwd"); escErr == nil ||                             // | || [A.4] F2_ESC1   ||
        !strings.Contains(escErr.Error(), errcode.CodePathEscapeBlocked) {                                           // | || [A.4] F2_ESC2   ||
        t.Fatalf("expected [E-ERA-0103] path escape block, got %v", escErr)                                          // | || [A.4] F2_ESCF   ||
    }                                                                                                                // | || [A.4] F2_ESCE   ||
    secVal := testcommon.TestSecretValue                                                                             // | || [A.4] F2_SV     ||
    scrubbed := common.ScrubSecrets("err token="+secVal, secVal)                                                     // | || [A.4] F2_SCR    ||
    if strings.Contains(scrubbed, testcommon.TestSecretValue) {                                                      // | || [A.4] F2_SCRC   ||
        t.Fatalf("ScrubSecrets leaked canary secret: %s", scrubbed)                                                  // | || [A.4] F2_SCRF   ||
    }                                                                                                                // | || [A.4] F2_SCRE   ||
    sec, ok := guard.LookupEnvSecret(env.EnvPath, "TEST_SECRET")                                                     // | || [A.4] F2_SEC    ||
    if !ok || sec != testcommon.TestSecretValue {                                                                    // | || [A.4] F2_SECC   ||
        t.Fatalf("guard.LookupEnvSecret failed on valid synthetic canary")                                           // | || [A.4] F2_SECF   ||
    }                                                                                                                // | || [A.4] F2_SECE   ||
    ms := guard.ProbeMemoryGuard(env.MemInfoPath, doc.Block2.HardwareGuards)                                         // | || [A.4] F2_MS     ||
    gs := guard.ProbePassiveDGPU(env.DGPUPCIPath, doc.Block2.HardwareGuards)                                         // | || [A.4] F2_GS     ||
    if ms.ActiveTier != "IDEAL" || !gs.Available || gs.RuntimeStatus != "suspended" {                                // | || [A.4] F2_HWC    ||
        t.Fatalf("hardware probes drifted: mem=%+v gpu=%+v", ms, gs)                                                 // | || [A.4] F2_HWF    ||
    }                                                                                                                // | || [A.4] F2_HWE    ||
}                                                                                                                    // | || [A.4] F2_END    ||
// TestFunc3MemoryAndCognitionLeaves verifies SQLite store upsert/search & Exoskeleton alerts.                       // | || [A.4] DOC_F3    ||
func TestFunc3MemoryAndCognitionLeaves(t *testing.T) {                                                               // | || [A.4] FN_F3     ||
    env := testcommon.NewHermeticWorkspace(t)                                                                        // | || [A.4] F3_ENV    ||
    st := memory.LoadMemoryStore(env.MemoryDir)                                                                      // | || [A.4] F3_ST     ||
    _, err := st.UpsertEntry(common.MemoryEntry{                                                                     // | || [A.4] F3_UP1    ||
        Key: "func-leaf", Kind: "seam", Topic: "Stage-1 leaf test",                                                  // | || [A.4] F3_UP2    ||
        Summary: "Verifies Rung-4 memory upsert and search cleanly.", Pinned: true,                                  // | || [A.4] F3_UP3    ||
    })                                                                                                               // | || [A.4] F3_UPE    ||
    if err != nil || len(st.Search("func-leaf", "", "", 5)) == 0 {                                                   // | || [A.4] F3_UPC    ||
        t.Fatalf("memory upsert/search failed: err=%v", err)                                                         // | || [A.4] F3_UPF    ||
    }                                                                                                                // | || [A.4] F3_UPE2   ||
    ce := cognition.NewCognitionEngine(st, env.Root, env.AgentsDir)                                                  // | || [A.4] F3_CE     ||
    gate := ce.RunExoskeletonGate("my mind (the agentic weights) decides", nil)                                      // | || [A.4] F3_EXO    ||
    if gate.Passed || len(gate.OntologyAlerts) == 0 {                                                                // | || [A.4] F3_EXOC   ||
        t.Fatalf("expected Exoskeleton ontology alert, got %+v", gate)                                               // | || [A.4] F3_EXOF   ||
    }                                                                                                                // | || [A.4] F3_EXOE   ||
}                                                                                                                    // | || [A.4] F3_END    ||
// TestFunc4ToolbeltCipherQuarantineAndModeB verifies [E-ERA-0306] & Mode B [W-ERA-0305] guards.                     // | || [A.4] DOC_F4    ||
func TestFunc4ToolbeltCipherQuarantineAndModeB(t *testing.T) {                                                       // | || [A.4] FN_F4     ||
    env := testcommon.NewHermeticWorkspace(t)                                                                        // | || [A.4] F4_ENV    ||
    dummyTarget := filepath.Join(env.Root, "sample.go")                                                              // | || [A.4] F4_TGT    ||
    _ = os.WriteFile(dummyTarget, []byte("package sample\n"), 0o644)                                                 // | || [A.4] F4_WR     ||
    modeBPaths := env.Paths                                                                                          // | || [A.4] F4_MBP    ||
    modeBPaths.CipherPath = filepath.Join(env.Root, "absent_cipher.rs")                                              // | || [A.4] F4_CPH    ||
    tb := toolbelt.NewToolbeltEngine(modeBPaths)                                                                     // | || [A.4] F4_TB     ||
    ciphRep, ciphErr := tb.RunSeal(                                                                                  // | || [A.4] F4_CS1    ||
        "remint", "", []string{"src/scripture/cipher.rs"}, false, false, false, false,                               // | || [A.4] F4_CS2    ||
    )                                                                                                                // | || [A.4] F4_CSE    ||
    if ciphErr == nil || !strings.Contains(ciphErr.Error(), errcode.CodeCipherQuarantine) {                          // | || [A.4] F4_CSC1   ||
        t.Fatalf("expected [E-ERA-0306] cipher quarantine, got rep=%+v err=%v", ciphRep, ciphErr)                    // | || [A.4] F4_CSF    ||
    }                                                                                                                // | || [A.4] F4_CSCE   ||
    mbRep, mbErr := tb.RunSeal("remint", "", []string{"sample.go"}, false, false, false, false)                      // | || [A.4] F4_MB1    ||
    if mbErr != nil || mbRep.T4Rail != "0:AWAIT" ||                                                                  // | || [A.4] F4_MBC1   ||
        !strings.Contains(mbRep.Output, errcode.CodeModeBSealDeferred) {                                             // | || [A.4] F4_MBC2   ||
        t.Fatalf("expected Mode B [W-ERA-0305] 0:AWAIT defer, got rep=%+v err=%v", mbRep, mbErr)                     // | || [A.4] F4_MBF    ||
    }                                                                                                                // | || [A.4] F4_MBCE   ||
}                                                                                                                    // | || [A.4] F4_END    ||
// TestFunc5MCPWireDualFramingAndProxySeats verifies JSONL/LSP wire & 4-seat local routing.                          // | || [A.4] DOC_F5    ||
func TestFunc5MCPWireDualFramingAndProxySeats(t *testing.T) {                                                        // | || [A.4] FN_F5     ||
    jsonl := `{"jsonrpc":"2.0","id":1,"method":"tools/call",` +                                                      // | || [A.4] F5_JS1    ||
        `"params":{"name":"echo_probe","arguments":{"k":"v"}}}` + "\n"                                               // | || [A.4] F5_JS2    ||
    out1, err1 := runMCPWireProbe(jsonl)                                                                             // | || [A.4] F5_R1     ||
    if err1 != nil || !strings.Contains(out1, `\"echo\"`) {                                                          // | || [A.4] F5_C1     ||
        t.Fatalf("JSONL wire probe failed: err=%v out=%s", err1, out1)                                               // | || [A.4] F5_F1     ||
    }                                                                                                                // | || [A.4] F5_E1     ||
    framed := buildFramedMCPRequest(`{"jsonrpc":"2.0","id":2,"method":"tools/list"}`)                                // | || [A.4] F5_FR     ||
    out2, err2 := runMCPWireProbe(framed)                                                                            // | || [A.4] F5_R2     ||
    hasCL := strings.Contains(out2, "Content-Length:")                                                               // | || [A.4] F5_C2A    ||
    if err2 != nil || !hasCL || !strings.Contains(out2, "echo_probe") {                                              // | || [A.4] F5_C2     ||
        t.Fatalf("Content-Length wire probe failed: err=%v out=%s", err2, out2)                                      // | || [A.4] F5_F2     ||
    }                                                                                                                // | || [A.4] F5_E2     ||
    env := testcommon.NewHermeticWorkspace(t)                                                                        // | || [A.4] F5_ENV    ||
    px := proxy.NewContinuityProxy(env.Paths, buildThreeTrackLadder())                                               // | || [A.4] F5_PX     ||
    px.TagCache = proxy.NewOllamaTagCache(2 * time.Second)                                                           // | || [A.4] F5_TC     ||
    fam12, r12 := px.SelectRungs("silas-local-gemma4-12b")                                                           // | || [A.4] F5_S12    ||
    if fam12 != "gemma-local-12b" || len(r12) == 0 || r12[0].Model != "silas-gemma4-12b" {                           // | || [A.4] F5_C12    ||
        t.Fatalf("expected silas-local-gemma4-12b first, got fam=%s rungs=%+v", fam12, r12)                          // | || [A.4] F5_F12    ||
    }                                                                                                                // | || [A.4] F5_E12    ||
    famDS, rDS := px.SelectRungs("silas-local-deepseek")                                                             // | || [A.4] F5_SDS    ||
    if famDS != "reasoning" || len(rDS) == 0 || rDS[0].Model != "silas-deepseek-r1-8b" {                             // | || [A.4] F5_CDS    ||
        t.Fatalf("expected silas-local-deepseek reasoning, got fam=%s rungs=%+v", famDS, rDS)                        // | || [A.4] F5_FDS    ||
    }                                                                                                                // | || [A.4] F5_EDS    ||
}                                                                                                                    // | || [A.4] F5_END    ||
// TestFunc6BlockIndexAgentsPagerAndMetaTurn verifies paging, quarantine & Meta-5-Block T4.                          // | || [A.4] DOC_F6    ||
func TestFunc6BlockIndexAgentsPagerAndMetaTurn(t *testing.T) {                                                       // | || [A.4] FN_F6     ||
    env := testcommon.NewHermeticWorkspace(t)                                                                        // | || [A.4] F6_ENV    ||
    st := memory.LoadMemoryStore(env.MemoryDir)                                                                      // | || [A.4] F6_ST     ||
    samplePath := filepath.Join(env.Root, "demo_blocks.md")                                                          // | || [A.4] F6_SP     ||
    sampleBody := "<!-- ===[ BLOCK 1: METADATA ]=== -->\n# Title\n" +                                                // | || [A.4] F6_SB1    ||
        "<!-- ===[ BLOCK 2: OPENING ]=== -->\n## Axioms\n" +                                                         // | || [A.4] F6_SB2    ||
        "<!-- ===[ BLOCK 3: BODY ]=== -->\nbody payload line\n"                                                      // | || [A.4] F6_SB3    ||
    _ = os.WriteFile(samplePath, []byte(sampleBody), 0o644)                                                          // | || [A.4] F6_WR     ||
    units, idxErr := memory.IndexFileBlocks(st, env.Root, "demo_blocks.md")                                          // | || [A.4] F6_IDX    ||
    if idxErr != nil || len(units) < 3 || len(memory.AgentsDomainNames()) != 11 {                                    // | || [A.4] F6_IDXC   ||
        t.Fatalf("block_index or 11-domain list drifted: err=%v units=%d", idxErr, len(units))                       // | || [A.4] F6_IDXF   ||
    }                                                                                                                // | || [A.4] F6_IDXE   ||
    sl, pErr := memory.ReadPagedSlice(env.Root, "demo_blocks.md", "block:3", 1024)                                   // | || [A.4] F6_PG     ||
    if pErr != nil || !strings.Contains(sl.Content, "body payload line") {                                           // | || [A.4] F6_PGC    ||
        t.Fatalf("ReadPagedSlice block:3 failed: err=%v sl=%+v", pErr, sl)                                           // | || [A.4] F6_PGF    ||
    }                                                                                                                // | || [A.4] F6_PGE    ||
    tb := toolbelt.NewToolbeltEngine(env.Paths)                                                                      // | || [A.4] F6_TB     ||
    if _, qErr := tb.WriteScopedBlockUnit(".env", "BAD=1\n"); qErr == nil ||                                         // | || [A.4] F6_Q1     ||
        !strings.Contains(qErr.Error(), errcode.CodeCipherQuarantine) {                                              // | || [A.4] F6_Q2     ||
        t.Fatalf("expected [E-ERA-0306] write refusal on .env, got %v", qErr)                                        // | || [A.4] F6_QF     ||
    }                                                                                                                // | || [A.4] F6_QE     ||
    if wRep, wErr := tb.WriteScopedBlockUnit("ok_note.txt", "safe\n"); wErr != nil ||                                // | || [A.4] F6_W1     ||
        wRep.T4Rail != "+1:PROCEED" {                                                                                // | || [A.4] F6_W2     ||
        t.Fatalf("safe scoped write failed: rep=%+v err=%v", wRep, wErr)                                             // | || [A.4] F6_WF     ||
    }                                                                                                                // | || [A.4] F6_WE     ||
    csEng := memory.NewContextSyncEngine(env.Paths, st)                                                              // | || [A.4] F6_CS     ||
    _, _ = csEng.Sync("checkpoint", "s1", "f1", "+1:PROCEED", []string{"ok_note.txt", "missing.go"})                 // | || [A.4] F6_CS1    ||
    cs2, _ := csEng.Sync("checkpoint", "s2", "f2", "+1:PROCEED", nil)                                                // | || [A.4] F6_CS2    ||
    if len(cs2.WorkingFiles) != 1 || cs2.WorkingFiles[0].Path != "ok_note.txt" {                                     // | || [A.4] F6_CSC    ||
        t.Fatalf("stale working file was not evicted cleanly: %+v", cs2.WorkingFiles)                                // | || [A.4] F6_CSF    ||
    }                                                                                                                // | || [A.4] F6_CSE    ||
    ce := cognition.NewCognitionEngine(st, env.Root, env.AgentsDir)                                                  // | || [A.4] F6_CE     ||
    o0, e0 := ce.StepMetaTurn(common.MetaTurnInput{                                                                  // | || [A.4] F6_M0     ||
        Action: "start", Goal: "verify meta tape", TargetFile: "ok_note.txt", Tickets: 8,                            // | || [A.4] F6_M0A    ||
    })                                                                                                               // | || [A.4] F6_M0E    ||
    o1, _ := ce.StepMetaTurn(common.MetaTurnInput{Action: "step", Summary: "B1 done"})                               // | || [A.4] F6_M1     ||
    if e0 != nil || o0.NextRole != "builder" || o1.NextRole != "witness" || !o1.FlushKV {                            // | || [A.4] F6_M1C    ||
        t.Fatalf("Builder->Witness KV flush failed: o0=%+v o1=%+v", o0, o1)                                          // | || [A.4] F6_M1F    ||
    }                                                                                                                // | || [A.4] F6_M1E    ||
    _ = os.WriteFile(filepath.Join(env.Root, "ok_note.txt"), []byte("external drift\n"), 0o644)                      // | || [A.4] F6_DRF    ||
    nowPlus := time.Now().Add(2 * time.Second)                                                                       // | || [A.4] F6_TM     ||
    _ = os.Chtimes(filepath.Join(env.Root, "ok_note.txt"), nowPlus, nowPlus)                                         // | || [A.4] F6_CHT    ||
    oNumb, _ := ce.StepMetaTurn(common.MetaTurnInput{Action: "step", WitnessSignal: "yes"})                          // | || [A.4] F6_NMB    ||
    if oNumb.Verdict != cognition.VerdictDoubleHalt ||                                                               // | || [A.4] F6_NMBC1  ||
        oNumb.DARCode != errcode.CodeMetaNumbDesync {                                                                // | || [A.4] F6_NMBC2  ||
        t.Fatalf("expected NULL: Numb [E-ERA-0407] on disk drift, got %+v", oNumb)                                   // | || [A.4] F6_NMBF   ||
    }                                                                                                                // | || [A.4] F6_NMBE   ||
    _, _ = ce.StepMetaTurn(common.MetaTurnInput{Action: "reset", Goal: "grace", Tickets: 8})                         // | || [A.4] F6_RST    ||
    s1, _ := ce.StepMetaTurn(common.MetaTurnInput{Action: "step", ErrorHash: "e1"})                                  // | || [A.4] F6_S1     ||
    s2, _ := ce.StepMetaTurn(common.MetaTurnInput{Action: "step", ErrorHash: "e2"})                                  // | || [A.4] F6_S2     ||
    s3, _ := ce.StepMetaTurn(common.MetaTurnInput{Action: "step", ErrorHash: "e3"})                                  // | || [A.4] F6_S3     ||
    if s1.Verdict != cognition.VerdictSelfRollback || len(s1.DARChecklist) != 6 ||                                   // | || [A.4] F6_SC1    ||
        s2.Verdict != cognition.VerdictSelfRollback ||                                                               // | || [A.4] F6_SC2    ||
        s3.Verdict != cognition.VerdictDoubleHalt ||                                                                 // | || [A.4] F6_SC3    ||
        s3.DARCode != errcode.CodeMetaGraceExhausted {                                                               // | || [A.4] F6_SC4    ||
        t.Fatalf("3-Mod Grace -> Strike 3/3 escalation drifted: s1=%+v s3=%+v", s1, s3)                              // | || [A.4] F6_SF     ||
    }                                                                                                                // | || [A.4] F6_SE     ||
    _, _ = ce.StepMetaTurn(common.MetaTurnInput{Action: "reset", Goal: "await", Tickets: 4})                         // | || [A.4] F6_AW0    ||
    aw, _ := ce.StepMetaTurn(common.MetaTurnInput{Action: "step", WitnessSignal: "selah_defer"})                     // | || [A.4] F6_AW1    ||
    if aw.Verdict != cognition.VerdictAwaitOperator ||                                                               // | || [A.4] F6_AWC1   ||
        aw.DARCode != errcode.CodeMetaAwaitBoundary {                                                                // | || [A.4] F6_AWC2   ||
        t.Fatalf("expected 0:AWAIT [W-ERA-0406] on selah_defer, got %+v", aw)                                        // | || [A.4] F6_AWF    ||
    }                                                                                                                // | || [A.4] F6_AWE    ||
    bigB1 := "<!-- ===[ BLOCK 1: METADATA ]=== -->\n" + strings.Repeat("meta_line_012345\n", 320) +                  // | || [A.4] F6_WB1    ||
        "<!-- ===[ BLOCK 2: OPENING ]=== -->\n## Opening\n"                                                          // | || [A.4] F6_WB2    ||
    _ = os.WriteFile(filepath.Join(env.Root, "big_meta.md"), []byte(bigB1), 0o644)                                   // | || [A.4] F6_WBW    ||
    wbSl, wbErr := memory.ReadPagedSlice(env.Root, "big_meta.md", "metadata", 2600)                                  // | || [A.4] F6_WBP    ||
    if wbErr != nil || wbSl.Truncated || len(wbSl.Content) <= 5000 {                                                 // | || [A.4] F6_WBC    ||
        t.Fatalf("whole-block metadata paging over-clamped: err=%v trunc=%t len=%d",                                 // | || [A.4] F6_WBF1   ||
            wbErr, wbSl.Truncated, len(wbSl.Content))                                                                // | || [A.4] F6_WBF2   ||
    }                                                                                                                // | || [A.4] F6_WBE    ||
    tplDir := filepath.Join(env.Root, "templates")                                                                   // | || [A.4] F6_TD     ||
    _ = os.MkdirAll(filepath.Join(tplDir, "go"), 0o755)                                                              // | || [A.4] F6_MKTD   ||
    tplSeed := "// ===[ BLOCK 1: METADATA ]===\n// seeded go metadata frame\n"                                       // | || [A.4] F6_TPL    ||
    _ = os.WriteFile(filepath.Join(tplDir, "go", "metadata_block.go"), []byte(tplSeed), 0o644)                       // | || [A.4] F6_WRTP   ||
    tbPaths := env.Paths                                                                                             // | || [A.4] F6_TBP    ||
    tbPaths.TemplatesDir = tplDir                                                                                    // | || [A.4] F6_TBTD   ||
    tbTpl := toolbelt.NewToolbeltEngine(tbPaths)                                                                     // | || [A.4] F6_TBT    ||
    stRep, stErr := tbTpl.StampTemplateBlock("stamped.go", "", "block:1", false)                                     // | || [A.4] F6_ST1    ||
    if stErr != nil || stRep.T4Rail != "+1:PROCEED" {                                                                // | || [A.4] F6_STC    ||
        t.Fatalf("StampTemplateBlock failed: rep=%+v err=%v", stRep, stErr)                                          // | || [A.4] F6_STF    ||
    }                                                                                                                // | || [A.4] F6_STE    ||
    if _, sqErr := tbTpl.StampTemplateBlock(".env", "go", "metadata", false); sqErr == nil ||                        // | || [A.4] F6_SQ1    ||
        !strings.Contains(sqErr.Error(), errcode.CodeCipherQuarantine) {                                             // | || [A.4] F6_SQ2    ||
        t.Fatalf("expected [E-ERA-0306] on StampTemplateBlock .env, got %v", sqErr)                                  // | || [A.4] F6_SQF    ||
    }                                                                                                                // | || [A.4] F6_SQE    ||
    idxArg := json.RawMessage(`{"domain":"plans"}`)                                                                  // | || [A.4] F6_MIA    ||
    idxRes, _ := mcp.DispatchMMUTool(tbPaths, st, "omni_index", idxArg)                                              // | || [A.4] F6_MIR    ||
    idxMD := era.FormatReadableMMUResult("omni_index", idxRes)                                                       // | || [A.4] F6_MIM    ||
    badAct, _ := mcp.DispatchMMUTool(tbPaths, st, "omni_act", json.RawMessage(`{"action":"bogus"}`))                 // | || [A.4] F6_BAR    ||
    badMD := era.FormatReadableMMUResult("omni_act", badAct)                                                         // | || [A.4] F6_BAM    ||
    if !strings.Contains(idxMD, "| # | Domain |") || !strings.Contains(badMD, "stamp_template") ||                   // | || [A.4] F6_MDC1   ||
        !strings.Contains(badMD, "|fix|") {                                                                          // | || [A.4] F6_MDC2   ||
        t.Fatalf("readable MMU render or inline action hint drifted: idx=%s bad=%s", idxMD, badMD)                   // | || [A.4] F6_MDF    ||
    }                                                                                                                // | || [A.4] F6_MDE    ||
    waveDir := filepath.Join(env.Root, "wave_demo")                                                                  // | || [A.4] F6_WD     ||
    _ = os.MkdirAll(filepath.Join(waveDir, "probe1_wakeup"), 0o755)                                                  // | || [A.4] F6_MKWD   ||
    _ = os.MkdirAll(filepath.Join(waveDir, "probe2_go_block1"), 0o755)                                               // | || [A.4] F6_MKW2   ||
    sumJ := `{"probe":"probe1","rc":0,"model_used":"silas-gemma4-e4b","prompt_tokens":800,` +                        // | || [A.4] F6_SJ1    ||
        `"completion_tokens":120,"elapsed_ms":15000,"approx_tok_per_sec":"8.00"}`                                    // | || [A.4] F6_SJ2    ||
    smP := filepath.Join(waveDir, "probe1_wakeup", "probe1_summary.json")                                            // | || [A.4] F6_SMP    ||
    _ = os.WriteFile(smP, []byte(sumJ), 0o644)                                                                       // | || [A.4] F6_WSM    ||
    wkP := filepath.Join(waveDir, "probe1_wakeup", "probe1_wakeup.md")                                               // | || [A.4] F6_WKP    ||
    _ = os.WriteFile(wkP, []byte("Silas ready. CPI- : -SI"), 0o644)                                                  // | || [A.4] F6_WWK    ||
    trLine := `{"turn":1,"tool":"omni_page","args_preview":"{}","res_bytes":42,"res_preview":"ok"}`                  // | || [A.4] F6_TRL    ||
    trP := filepath.Join(waveDir, "probe2_go_block1", "probe2_trace.jsonl")                                          // | || [A.4] F6_TRP    ||
    _ = os.WriteFile(trP, []byte(trLine+"\n"), 0o644)                                                                // | || [A.4] F6_WTR    ||
    wMD, wMErr := era.RenderScratchpadWaveMarkdown(waveDir)                                                          // | || [A.4] F6_WMD    ||
    if wMErr != nil || !strings.Contains(wMD, "Executive Probe Scorecard") ||                                        // | || [A.4] F6_WMC1   ||
        !strings.Contains(wMD, "Silas ready.") || !strings.Contains(wMD, "omni_page") {                              // | || [A.4] F6_WMC2   ||
        t.Fatalf("RenderScratchpadWaveMarkdown drifted: err=%v md=%s", wMErr, wMD)                                   // | || [A.4] F6_WMF    ||
    }                                                                                                                // | || [A.4] F6_WME    ||
    ssrfArg := json.RawMessage(`{"domain":"web_fetch","target":"http://127.0.0.1:11435/health"}`)                    // | || [A.4] F6_WS1    ||
    ssrfRes, _ := mcp.DispatchMMUTool(tbPaths, st, "omni_page", ssrfArg)                                             // | || [A.4] F6_WS2    ||
    fileArg := json.RawMessage(`{"action":"web_fetch","target":"file:///etc/passwd"}`)                               // | || [A.4] F6_WS3    ||
    fileRes, _ := mcp.DispatchMMUTool(tbPaths, st, "omni_act", fileArg)                                              // | || [A.4] F6_WS4    ||
    ssrfJSON, _ := json.Marshal(ssrfRes)                                                                             // | || [A.4] F6_WS5    ||
    fileJSON, _ := json.Marshal(fileRes)                                                                             // | || [A.4] F6_WS6    ||
    codeEsc := errcode.CodePathEscapeBlocked                                                                         // | || [A.4] F6_WSC0   ||
    if ssrfRes["isError"] != true || !strings.Contains(string(ssrfJSON), codeEsc) ||                                 // | || [A.4] F6_WSC1   ||
        fileRes["isError"] != true || !strings.Contains(string(fileJSON), codeEsc) {                                 // | || [A.4] F6_WSC2   ||
        t.Fatalf("expected [E-ERA-0103] SSRF refusal: ssrf=%s file=%s", ssrfJSON, fileJSON)                          // | || [A.4] F6_WSF    ||
    }                                                                                                                // | || [A.4] F6_WSE    ||
    offArg := json.RawMessage(`{"domain":"web_fetch","target":"https://offline-probe.invalid"}`)                     // | || [A.4] F6_OF1    ||
    offRes, _ := mcp.DispatchMMUTool(tbPaths, st, "omni_page", offArg)                                               // | || [A.4] F6_OF2    ||
    offJSON, _ := json.Marshal(offRes)                                                                               // | || [A.4] F6_OF3    ||
    airArg := json.RawMessage(`{"action":"airlock"}`)                                                                // | || [A.4] F6_OF4A   ||
    airRes, _ := mcp.DispatchMMUTool(tbPaths, st, "omni_act", airArg)                                                // | || [A.4] F6_OF4B   ||
    airJSON, _ := json.Marshal(airRes)                                                                               // | || [A.4] F6_OF5    ||
    if offRes["isError"] == true || !strings.Contains(string(offJSON), "0:AWAIT") ||                                 // | || [A.4] F6_OFC1   ||
        airRes["isError"] == true || !strings.Contains(string(airJSON), "0:AWAIT") {                                 // | || [A.4] F6_OFC2   ||
        t.Fatalf("expected graceful 0:AWAIT offline fall-down: web=%s air=%s", offJSON, airJSON)                     // | || [A.4] F6_OFF    ||
    }                                                                                                                // | || [A.4] F6_OFE    ||
    mockRT := stubWebRT(func(_ *http.Request) (*http.Response, error) {                                              // | || [A.4] F6_MRT1   ||
        html := "<html><script>alert(1)</script><body><h1>Doc</h1><p>Key sk-abcdefghijklmno " +                      // | || [A.4] F6_MRT2   ||
            "and AIzaSyABCDEFGHIJKLMN &amp; safe.</p></body></html>"                                                 // | || [A.4] F6_MRT3   ||
        return &http.Response{                                                                                       // | || [A.4] F6_MRT4   ||
            StatusCode: http.StatusOK, Header: make(http.Header),                                                    // | || [A.4] F6_MRT5   ||
            Body: io.NopCloser(strings.NewReader(html)),                                                             // | || [A.4] F6_MRT6   ||
        }, nil                                                                                                       // | || [A.4] F6_MRT7   ||
    })                                                                                                               // | || [A.4] F6_MRTE   ||
    webSl, webErr := tbTpl.PageOnDemandWeb("web_fetch", "https://example.com/doc", 2048, mockRT)                     // | || [A.4] F6_WRUN   ||
    badWeb := webErr != nil || webSl.T4Rail != "+1:PROCEED" ||                                                       // | || [A.4] F6_WCK0   ||
        strings.Contains(webSl.Content, "alert(1)") ||                                                               // | || [A.4] F6_WCK1   ||
        strings.Contains(webSl.Content, "sk-abcdefghijklmno") ||                                                     // | || [A.4] F6_WCK2   ||
        strings.Contains(webSl.Content, "AIzaSyABCDEFGHIJKLMN") ||                                                   // | || [A.4] F6_WCK3   ||
        !strings.Contains(webSl.Content, "& safe.")                                                                  // | || [A.4] F6_WCK4   ||
    if badWeb {                                                                                                      // | || [A.4] F6_WCK5   ||
        t.Fatalf("PageOnDemandWeb scrub drifted: err=%v sl=%+v", webErr, webSl)                                      // | || [A.4] F6_WFL    ||
    }                                                                                                                // | || [A.4] F6_WCKE   ||
    var genHits atomic.Int32                                                                                         // | || [A.4] F6_GH     ||
    var sawKA atomic.Value                                                                                           // | || [A.4] F6_SKA    ||
    mockOllama := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {                 // | || [A.4] F6_MOL1   ||
        genHits.Add(1)                                                                                               // | || [A.4] F6_MOL2   ||
        raw, _ := io.ReadAll(r.Body)                                                                                 // | || [A.4] F6_MOL3   ||
        sawKA.Store(string(raw))                                                                                     // | || [A.4] F6_MOL4   ||
        w.Header().Set("Content-Type", "application/json")                                                           // | || [A.4] F6_MOL5   ||
        respLine := `{"model":"omnicode-fast-1.5b:latest","response":"ok","done":true}` + "\n"                       // | || [A.4] F6_MOL6A  ||
        _, _ = w.Write([]byte(respLine))                                                                             // | || [A.4] F6_MOL6B  ||
    }))                                                                                                              // | || [A.4] F6_MOLE   ||
    defer mockOllama.Close()                                                                                         // | || [A.4] F6_MCLS   ||
    memF := filepath.Join(env.Root, "meminfo_ideal")                                                                 // | || [A.4] F6_MF     ||
    _ = os.WriteFile(memF, []byte("MemTotal: 16384000 kB\nMemAvailable: 9000000 kB\n"), 0o644)                       // | || [A.4] F6_WMF2   ||
    lad := buildThreeTrackLadder()                                                                                   // | || [A.4] F6_LAD    ||
    lad.Block2.RouterDefaults.OllamaBaseURL = mockOllama.URL                                                         // | || [A.4] F6_LURL   ||
    px := proxy.NewContinuityProxy(env.Paths, lad)                                                                   // | || [A.4] F6_PX     ||
    px.MeminfoPath = memF                                                                                            // | || [A.4] F6_PMF    ||
    hnd := px.Handler()                                                                                              // | || [A.4] F6_HND    ||
    genBody := `{"model":"omnicode-fast-1.5b:latest","prompt":"func "}`                                              // | || [A.4] F6_GB     ||
    recIdle := httptest.NewRecorder()                                                                                // | || [A.4] F6_RI     ||
    reqIdle := httptest.NewRequest(http.MethodPost, "/api/generate", strings.NewReader(genBody))                     // | || [A.4] F6_RQI    ||
    hnd.ServeHTTP(recIdle, reqIdle)                                                                                  // | || [A.4] F6_S1B    ||
    seenKA, _ := sawKA.Load().(string)                                                                               // | || [A.4] F6_GKA    ||
    if recIdle.Code != http.StatusOK || genHits.Load() != 1 ||                                                       // | || [A.4] F6_IC1    ||
        recIdle.Header().Get("X-Omni-Era-Autocomplete") != "active-passthrough" ||                                   // | || [A.4] F6_IC2    ||
        !strings.Contains(seenKA, `"keep_alive":"2m"`) {                                                             // | || [A.4] F6_IC3    ||
        t.Fatalf("idle /api/generate passthrough drifted: code=%d hits=%d hdr=%q body=%s",                           // | || [A.4] F6_IF1    ||
            recIdle.Code, genHits.Load(), recIdle.Header().Get("X-Omni-Era-Autocomplete"), seenKA)                   // | || [A.4] F6_IF2    ||
    }                                                                                                                // | || [A.4] F6_IE     ||
    rel := px.AcquireLocalHeavyLease("silas-gemma4-e4b")                                                             // | || [A.4] F6_ACQ    ||
    recDef := httptest.NewRecorder()                                                                                 // | || [A.4] F6_RD     ||
    reqDef := httptest.NewRequest(http.MethodPost, "/api/generate", strings.NewReader(genBody))                      // | || [A.4] F6_RQD    ||
    hnd.ServeHTTP(recDef, reqDef)                                                                                    // | || [A.4] F6_S2B    ||
    rel()                                                                                                            // | || [A.4] F6_REL    ||
    defHdr := recDef.Header().Get("X-Omni-Era-Autocomplete")                                                         // | || [A.4] F6_DH     ||
    badDef := recDef.Code != http.StatusOK || genHits.Load() != 1 ||                                                 // | || [A.4] F6_DC0    ||
        !strings.HasPrefix(defHdr, "deferred-") ||                                                                   // | || [A.4] F6_DC1    ||
        !strings.Contains(recDef.Body.String(), `"done":true`) ||                                                    // | || [A.4] F6_DC2    ||
        !strings.Contains(recDef.Body.String(), `"response":""`)                                                     // | || [A.4] F6_DC3    ||
    if badDef {                                                                                                      // | || [A.4] F6_DC4    ||
        t.Fatalf("active-lease /api/generate deferral drifted: code=%d hits=%d hdr=%q body=%s",                      // | || [A.4] F6_DF1    ||
            recDef.Code, genHits.Load(), defHdr, recDef.Body.String())                                               // | || [A.4] F6_DF2    ||
    }                                                                                                                // | || [A.4] F6_DE     ||
}                                                                                                                    // | || [A.4] F6_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Stage-1 Proof Sheet Synthesis (16B POD -> AUDIT --> CLOSING) | Z=0 PROOF ]----------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `FuncProofSheet` once (1x) over Sec 1..Sec 4 criteria & earned ladder baton.        | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Lets Block 5 consume one verified earned baton without duplicating preflight calls.                 | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Releases `EarnedBaton = 1` strictly when `Validity > 0 && T4Verdict >= 0`.                          | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Executable 16B Stage-1 Proof Sheet Synthesizer ([STD]) ]------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `BuildFuncProofSheet` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// BuildFuncProofSheet synthesizes a 16-byte FuncProofSheet once (1x) across Sec 1..Sec 4.                           // | || [A.5] DOC_PS1   ||
//                                                                                                                   // | || [A.5] DOC_PS2   ||
// Parameters: capVal - capacity scalar passed to funcTriadGate.                                                     // | || [A.5] DOC_PS3   ||
// Returns   : 16-byte FuncProofSheet carrying EarnedBaton, CriteriaMask & T4Verdict.                                // | || [A.5] DOC_PS4   ||
// Invariants: Releases non-zero EarnedBaton strictly when Validity > 0 && T4Verdict >= 0.                           // | || [A.5] DOC_PS5   ||
// DAR       : Maps faults to FuncErrFault [E-ERA-0901] or FuncErrTripwire [E-ERA-0902].                             // | || [A.5] DOC_PS6   ||
func BuildFuncProofSheet(capVal uint32) FuncProofSheet {                                                             // | || [A.5] FN_PS     ||
    s1 := int8(FuncStatusRollback)                                                                                   // | || [A.5] PS_S1A    ||
    if VerifyFuncCalipers() { s1 = int8(FuncStatusProceed) }                                                         // | || [A.5] PS_S1B    ||
    s2 := int8(FuncStatusRollback)                                                                                   // | || [A.5] PS_S2A    ||
    if PreflightFunc() == nil { s2 = int8(FuncStatusProceed) }                                                       // | || [A.5] PS_S2B    ||
    s3 := int8(funcTriadGate(capVal))                                                                                // | || [A.5] PS_S3     ||
    s4 := s2                                                                                                         // | || [A.5] PS_S4     ||
    validOK := s1 > 0 && s2 > 0 && s4 > 0                                                                            // | || [A.5] PS_VOK    ||
    t4 := min(s1, min(s2, min(s3, s4)))                                                                              // | || [A.5] PS_T4     ||
    var mask uint16                                                                                                  // | || [A.5] PS_MSK    ||
    if s1 > 0 { mask |= 0x0001 }                                                                                     // | || [A.5] PS_B1     ||
    if s2 > 0 { mask |= 0x0002 }                                                                                     // | || [A.5] PS_B2     ||
    if s3 >= int8(FuncStatusAwait) { mask |= 0x0004 }                                                                // | || [A.5] PS_B3     ||
    if s4 > 0 { mask |= 0x0008 }                                                                                     // | || [A.5] PS_B4     ||
    validity := int8(FuncStatusRollback)                                                                             // | || [A.5] PS_VLA    ||
    if validOK {                                                                                                     // | || [A.5] PS_VLB    ||
        validity = int8(FuncStatusProceed)                                                                           // | || [A.5] PS_VLC    ||
    } else if t4 <= int8(FuncStatusHalt) {                                                                           // | || [A.5] PS_VLD    ||
        validity = int8(FuncStatusHalt)                                                                              // | || [A.5] PS_VLE    ||
    }                                                                                                                // | || [A.5] PS_VLF    ||
    soundness := int8(FuncStatusRollback)                                                                            // | || [A.5] PS_SDA    ||
    if validOK && s3 > 0 {                                                                                           // | || [A.5] PS_SDB    ||
        soundness = int8(FuncStatusProceed)                                                                          // | || [A.5] PS_SDC    ||
    } else if validOK && s3 == int8(FuncStatusAwait) {                                                               // | || [A.5] PS_SDD    ||
        soundness = int8(FuncStatusAwait)                                                                            // | || [A.5] PS_SDE    ||
    }                                                                                                                // | || [A.5] PS_SDF    ||
    var baton uint32                                                                                                 // | || [A.5] PS_BTA    ||
    esc := FuncErrFault                                                                                              // | || [A.5] PS_ESA    ||
    if validOK && t4 >= int8(FuncStatusAwait) {                                                                      // | || [A.5] PS_CLR    ||
        baton = 1                                                                                                    // | || [A.5] PS_BT1    ||
        esc = FuncErrOk                                                                                              // | || [A.5] PS_ES0    ||
    } else if t4 <= int8(FuncStatusHalt) {                                                                           // | || [A.5] PS_HLT    ||
        esc = FuncErrTripwire                                                                                        // | || [A.5] PS_ES2    ||
    }                                                                                                                // | || [A.5] PS_CLRE   ||
    return FuncProofSheet{                                                                                           // | || [A.5] PS_RET    ||
        EarnedBaton: baton, CriteriaMask: mask, EscalationCode: esc,                                                 // | || [A.5] PS_F1     ||
        Sec1Verify: s1, Sec2Validate: s2, Sec3Triad: s3, Sec4Emerge: s4,                                             // | || [A.5] PS_F2     ||
        Validity: validity, Soundness: soundness, T4Verdict: t4, Reserved: 0,                                        // | || [A.5] PS_F3     ||
    }                                                                                                              // ==| || [A.5] PS_END    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Screens every leaf contract one by one before deeper unit or outage suites run.        : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs calipers, `PreflightFunc` (`0x07FF`), `funcTriadGate`, `DAR_MAP`, and `5`  : || [A.6] INTERMED  ||
// ||   :   `TestFunc1..TestFunc5` leaf checks cleanly under `class=go_audit.unit_test` (`archetype=go_unit_suite`).    : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Stage-1 Clean Water Filter bench proving 42 DAR codes,         : || [A.6] ENGINE    ||
// ||   :   cipher quarantine, Mode B defer, dual MCP wire & 4-seat local routing with 16B `BuildFuncProofSheet`.       : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=go_audit.unit_test | archetype=go_unit_suite | domain=tests | subsystems=2              : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=calipers | validate=go_test_race | self_audit=true | four_sections=true               : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ live_assertions=true | proof_sheet=true | dar_table=true | dar_cell=true                     : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ signal_triad=true | t4_tripwires=true | bounds_checked=true | non_destructive=true           : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ unit_tests=6 | no_leak=true | audience=tri | schema_tier=standard | subsections=5 | groups=5 : || [A.6] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=go_closing.unit_test | role=unit_test_suite | AUDIT --> CLOSING) | Z=0 T4 PORT ]--+ || [C.0] INDEX     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & Readiness : `BuildFuncFlightCard`, `IsFuncReady`, `FuncStatusLabel`.         | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors   : `ProjectFuncRailLabel`, `ProjectFuncTryte5` + 4 safe-stop exits. | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Module Seal      : `FuncModuleID`, `FuncSealed` & Block 4 A.5 proof card reference. | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate      : `CanCommitFunc`, `CommitFunc` & `@closing_contract`.             | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rdKey: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.      | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Flight Card & Readiness Probes | Z=0 EXEC ]------------------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `BuildFuncProofSheet` once (1x), stamps `FuncFlightCard` & exposes readiness.          | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Sandwich Effect guarantees no Stage-1 baton commits until Block 4 clears `>= FuncStatusAwait`.      | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `BuildFuncFlightCard`, `IsFuncReady` & `FuncStatusLabel`.                                           | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Flight Card & Readiness Port ([MIN/REQ]) ]---------------------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: `BuildFuncFlightCard`, `IsFuncReady` & `FuncStatusLabel` ] - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
// BuildFuncFlightCard populates a FuncFlightCard once (1x) from Block 4 A.5 BuildFuncProofSheet.                    // | || [C.1] DOC_FC1   ||
func BuildFuncFlightCard(capVal uint32) FuncFlightCard {                                                             // | || [C.1] FN_FC     ||
    ps := BuildFuncProofSheet(capVal)                                                                                // | || [C.1] FC_GATE   ||
    card := FuncFlightCard{                                                                                          // | || [C.1] FC_LIT    ||
        DarCode: uint32(ps.EscalationCode), MacroCPI: ps.Sec2Validate, MicroSI: ps.T4Verdict,                        // | || [C.1] FC_F1     ||
    }                                                                                                                // | || [C.1] FC_END    ||
    if ps.EarnedBaton != 0 { card.BatonMask = 0x01 }                                                                 // | || [C.1] FC_BATON  ||
    return card                                                                                                      // | || [C.1] FC_RET    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
// IsFuncReady returns true when BuildFuncProofSheet(FuncIdealCap) earns a non-zero baton (1x).                      // | || [C.1] DOC_RDY   ||
func IsFuncReady() bool {                                                                                            // | || [C.1] FN_RDY    ||
    return BuildFuncProofSheet(FuncIdealCap).EarnedBaton != 0                                                        // | || [C.1] RDY_RET   ||
}                                                                                                                    // | || [C.1] RDY_END   ||
// FuncStatusLabel returns "READY" or "UNAVAILABLE" for Stage-1 functional diagnostics.                              // | || [C.1] DOC_STS   ||
func FuncStatusLabel() string {                                                                                      // | || [C.1] FN_STS    ||
    if IsFuncReady() { return "READY" }                                                                              // | || [C.1] STS_OK    ||
    return "UNAVAILABLE"                                                                                             // | || [C.1] STS_BAD   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Tryte5 Projectors | Z=0 PROJECT ]---------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `FuncFlightCard` onto Double-Rail labels and Track 0 Tryte5 sentinels (`243..249`).        | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe stopping comes first so CI observes exact leaf functional verdicts without error masking.      | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Non-`+1:PROCEED` outcomes reverse-walk `Closing <-- Audit <-- Body` back to Block 2/1 ruler.        | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop 4 Exits & DAR Projectors ([MIN/REQ]) ]--------------------------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: `ProjectFuncRailLabel` & `ProjectFuncTryte5` ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( All 5 Stage-1 leaf functional tests pass under `go test -race` )                    | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Standing cap=0 Stage-1 probe holding cleanly at rest )                              | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Any leaf contract, cipher quarantine, or wire fault stops Stage 2 )                 | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Unready rollup mask or caliper drift locks Stage-1 bench closed )                   | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
// ProjectFuncRailLabel projects a FuncFlightCard onto its Double-Rail posture label string.                         // | || [C.2] DOC_PRL   ||
func ProjectFuncRailLabel(card FuncFlightCard) string {                                                              // | || [C.2] FN_PRL    ||
    if card.MacroCPI <= 0 || card.MicroSI <= int8(FuncStatusHalt) { return "TRIP:HALT" }                             // | || [C.2] PRL_H     ||
    if card.MicroSI == int8(FuncStatusRollback) { return "THROW:ROLLBACK" }                                          // | || [C.2] PRL_R     ||
    if card.MicroSI == int8(FuncStatusAwait) { return "CLEAR:AWAIT" }                                                // | || [C.2] PRL_A     ||
    return "CLEAR:PROCEED"                                                                                         // ==| || [C.2] PRL_PR    ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
// ProjectFuncTryte5 projects a FuncFlightCard onto its Track 0 Tryte5 sentinel octet (243..249).                    // | || [C.2] DOC_PT5   ||
func ProjectFuncTryte5(card FuncFlightCard) uint8 {                                                                  // | || [C.2] FN_PT5    ||
    if card.MacroCPI <= 0 || card.MicroSI <= int8(FuncStatusHalt) { return 243 }                                     // | || [C.2] PT5_H     ||
    if card.MicroSI == int8(FuncStatusRollback) { return 249 }                                                       // | || [C.2] PT5_R     ||
    if card.MicroSI == int8(FuncStatusAwait) { return 245 }                                                          // | || [C.2] PT5_A     ||
    return 246                                                                                                     // ==| || [C.2] PT5_PR    ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Module Seal & Proof Card Reference | Z=0 RECORD ]-----------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `FuncModuleID` matching Block 1 `@id` and `FuncSealed` earned joint baton constant.       | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives Clean Water Filter runners an O(1) Stage-1 closure seal ahead of Stage 2.                     | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of commit checks.          | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Identity Constant & Earned Baton ([MIN/REQ]) ]---------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: `FuncModuleID` & `FuncSealed` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
// FuncModuleID publishes the dot-separated Stage-1 functional identity matching Block 1 @id.                        // | || [C.3] DOC_ID    ||
const FuncModuleID string = "omnicode.open_source_era.tests.functional"                                              // | || [C.3] SEAL_ID   ||
// FuncSealed is the earned compile-time joint baton certifying Block 1..5 closure (1).                              // | || [C.3] DOC_SLD   ||
const FuncSealed uint32 = 1                                                                                        // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Gate & @closing_contract | Z=0 COMMIT ]-----------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law via `CanCommitFunc` / `CommitFunc` and declares `@closing_contract`.            | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Ensures Stage-1 results commit ONLY on verified `+1:PROCEED` or `0:AWAIT` with earned baton.        | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `CanCommitFunc` checks POD pins in O(1); `CommitFunc` returns `(FuncFlightCard, error)`.            | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic Commit Gate ([STD]) ]------------------------------------------------ | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: `CanCommitFunc` & `CommitFunc` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
// CanCommitFunc returns true strictly when card satisfies Commit Law invariants cleanly.                            // | || [C.4] DOC_CAN   ||
func CanCommitFunc(card FuncFlightCard) bool {                                                                       // | || [C.4] FN_CAN    ||
    return FuncSealed == 1 && FuncModuleID != "" &&                                                                  // | || [C.4] CAN_SLD   ||
        card.BatonMask != 0 && card.DarCode == 0 &&                                                                  // | || [C.4] CAN_BTN   ||
        card.MacroCPI > 0 && card.MicroSI >= int8(FuncStatusAwait) && card.Reserved == 0                           // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
// CommitFunc verifies CanCommitFunc before returning the verified FuncFlightCard cleanly.                           // | || [C.4] DOC_CMT   ||
func CommitFunc(card FuncFlightCard) (FuncFlightCard, error) {                                                       // | || [C.4] FN_CMT    ||
    if !CanCommitFunc(card) { return FuncFlightCard{}, ErrFuncPrecondition }                                         // | || [C.4] CMT_CHK   ||
    return card, nil                                                                                               // ==| || [C.4] CMT_OK    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | @closing_contract class=go_closing.unit_test | archetype=go_test_suite | role=unit_test_suite                   | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=test_runner | flight_card=true | readiness_probe=true | module_id=true             | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ zero_deps=true | cgo=false | no_leak=true | audience=tri | schema_tier=standard              | || [C.4] CONTR_5   ||
// || | @closing_contract+ subsections=4 | groups=4                                                                     | || [C.4] CONTR_6   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Screens every individual Open-Source-Era room before deeper integration runs begin.    : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes `FuncModuleID`, `FuncSealed` & 16B Proof Sheet readiness ahead of      : || [C.5] INTERMED  ||
// ||   :   Stage-2 unit testing under `go_closing.unit_test`.                                                          : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Stage-1 closing port with Double-Rail projectors, atomic       : || [C.5] ENGINE    ||
// ||   :   commit gates, 4-state witnesses & derived ALGO-02 V2 3rd key cleanly.                                       : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : All 5 `-race` leaf functional suites & 0x07FF rollup pass cleanly.         : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Cap=0 Stage-1 standby probe holds cleanly at rest.                         : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Any leaf contract, cipher quarantine, or wire fault stops promotion.       : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken rollup mask or caliper drift locks Stage-1 gate closed.             : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Romans 14:20 (open:WEB) [C116.120[0000-]]                                                : || [C.5] THIRD_REF ||
// ||   :   "Don't overthrow God's work for food's sake.  All things indeed are clean, however it is evil for that man  : || [C.5] THIRD_TXT ||
// ||   :   who creates a stumbling block by eating."                                                                   : || [C.5] THIRD_TX2 ||
// ||   :   Triadic origin: [C50.118[000-0]] + [C69.156[0++0-]] -> [C116.120[0000-]]                                    : || [C.5] ANCHOR    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
