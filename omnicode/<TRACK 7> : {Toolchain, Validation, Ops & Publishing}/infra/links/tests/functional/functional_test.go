// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | TRACK 7 LINKS FUNCTIONAL TESTS         | [Z:+1] METADATA || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [REQ] M.0 INDEX ||
// || | - [M.1..M.3] [MIN/REQ] Identity & Lifecycle : Project, file, @id, @group, @layer, bounded @archetype & dates.   | || [M.0] ITEM_1    ||
// || | - [M.4..M.6] [MIN/REQ] Role, Chassis & Seams: Stage-1 Clean Water functional screen over `infra/links` files.   | || [M.0] ITEM_2    ||
// || | - [M.7]      [MIN/REQ] Triadic V2 Seal      : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96.      | || [M.0] ITEM_3    ||
// || | - [M.8]      [STD]     Tri-Audience Purpose : Everyday Builders + Intermediate Devs + Senior/CPI-SI Agents.     | || [M.0] ITEM_4    ||
// || | - [M.9]      [STD]     @metadata_contract   : Block 1 handoff lock (`METADATA --> OPENING`) & schema tier.      | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | ---[ M.1.1: Project, File, Identity & Lifecycle Coordinates ([MIN/REQ]) ]-------------------------------------- | || [M.1.1] ID_LIFE ||
// || | - - [ Group M.1.1.a: Header Lineage & Bounded Go Identity Ontology ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.1.1.a   ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 7>/infra/links/tests/functional/functional_test.go                                        | || [M.1] FILE      ||
// || | @id            omnicode.track7.infra.links.tests.functional                                                     | || [M.2] ID        ||
// || | @group         track7.infra.links                                                                               | || [M.2] GROUP     ||
// || | @layer         Track 7 Layer 3 (Rank 3) - Stage-1 Clean Water Functional Screen for `infra/links`               | || [M.2] LAYER     ||
// || | @archetype     go_pkg | operational | std_only | zero_deps | cgo_disabled | tier_1_working                      | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ go_functional_test_suite ] | Option A 143+1 LF = 144 B | Go 1.26                      | || [M.2] ONTOLOGY  ||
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
// || | @role          Screen Every `internal/atlas` File (`types`, `collect`, `render`) Proof Sheet & Core Surface     | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Stage-1 Clean Water Functional Suite)             | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Go 1.26 stdlib-only | testing | race_clean | siloed_module                           | || [M.5] PROFILE   ||
// || | @scale         O(1)..O(N) fast surface screen verifying 3/3 atlas files before deep unit & integrated stages    | || [M.5] SCALE     ||
// || | @format        go_functional_test_suite                                                                         | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-trit <=> Option A 143+1 LF = 144 B                                 | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=3 | IDEAL=4 | MAX=16                                                        | || [EXT] ENVELOPE  ||
// || | @tags          domain:tests class:go_metadata.pkg schema_tier:standard clean_water:stage1                       | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         in: internal/atlas + tests/common | out: Stage-1 baton -> tests/unit | zero live `.links/` write | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; 4-level Sub->Group).     | || [M.6] INVAR 1   ||
// || |                2. Screens every `internal/atlas/*.go` Proof Sheet, Flight Card, Tryte5 rail & commit gate.      | || [M.6] INVAR 2   ||
// || |                3. Runs 100% offline with zero network calls and zero writes outside `t.TempDir()`.              | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Leviticus 11:32                                                                                : || [Z:-1] KJV (0)  ||
// ||   :   "...whatsoever vessel it be, wherein any work is done, it must be put into water... so it shall be..."      : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Numbers 19:18                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "...a clean person shall take hyssop, and dip it in the water, and sprinkle it on the tent, and on all..."  : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C12.113[00-0+]] (Leviticus 11:32) | [C17.176[+-00+]] (Numbers 19:18) dual-witness             : || [Z:-1] ANCHOR   ||
// ||   : @principle     Stage-1 functional screening checks every source file surface cleanly before deep unit dives   : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:b012ecc9c175c52374a05ba2:3a17b5da0edb2fb534396c607b8c48ae331b7f2b789c17d6      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Runs a rapid front-door health check on each links builder file before deeper tests. : || [M.8] HUMAN     ||
// ||   :   For Intermediate Developers: Verifies `types.go`, `collect.go`, and `render.go` calipers, Proof Sheets,     : || [M.8] INTERMED  ||
// ||   :     Flight Cards, and basic formatting helpers (`FormatSize`, `StatusBadge`, `SHA256Hex`, `IsBinaryExt`).     : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Stage-1 Clean Water Filter suite (`functional -> unit -> integrated   : || [M.8] ENGINE    ||
// ||   :     -> system`) converging 3/3 `internal/atlas` file batons cleanly under `go test -count=1 -race`.           : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=go_metadata.pkg | modules=10 | tags=24 | seal=V2 | no_leak=true                  : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, Stage-1 Clean Water surface screen & V2 witness locked; yielding Static Hemisphere X to Block 2.    : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Links Functional Test Intake      | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Pkg/Doc | O.2 Stdlib | O.3 Pins | O.4 Suite PODs | O.5 Model | O.6 Gate         || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Stage-1 Functional Suite Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]--------+ || [REQ] O.0 INDEX ||
// || | - [class]  go_opening.pkg : Stage-1 Clean Water functional screen (`package functional_test`) for `infra/links`.| || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Package & GoDoc     : Package doc comment + `package functional_test` inside Block 2.      | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Stdlib Firewall     : Go stdlib (`errors`, `strings`, `testing`) + `atlas` + `common`.     | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Suite Pins          : Rev 5, expected atlas file count (`3`), mask (`0x07`) & DAR codes.   | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Suite PODs          : `funcStatus`, `funcCfg`, `funcFlightCard` & 16B `funcProofSheet`.    | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Package Declaration & Dual-Audience GoDoc | Z=0 THRESHOLD ]--------------------------------------------+ || [O.1] PKG_DOC   ||
// || | DOC: WHAT - Declares `package functional_test` screening all 3 `internal/atlas` files cleanly.                  | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Clean Water Stage 1 catches broken calipers, Proof Sheets, or pure helper surfaces upfront.         | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Uses 4-space Option A framing (`0` hard tabs) and zero disk or network side effects.                | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Package GoDoc & Declaration ([MIN/REQ]) ]---------------------------------------------------------- | || [O.1.1] PKG_STD ||
// || | - - [ Group O.1.1.a: Package Header Comment & Identifier ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
// Package functional_test screens every internal/atlas file surface (types, collect, render)                        // | || [O.1] PKG_DOC1  ||
// as Stage 1 of the Clean Water Filter for Track 7 infra/links under `-race`.                                       // | || [O.1] PKG_DOC2  ||
package functional_test                                                                                              // | || [O.1] PKG_DECL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-CGO & Zero-External-Dep Stage-1 Import Firewall | Z=0 FIREWALL ]----------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Restricts imports strictly to Go stdlib + `internal/atlas` + silo-local `tests/common`.             | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Preserves zero-dep execution and strict silo isolation from sibling Track 7 Go modules.             | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit grouped import block confined strictly to Block 2 `O.2`.                                   | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard Library & Silo Import Block ([MIN/REQ]) ]------------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Stdlib-Only + Local Silo Imports ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
import (                                                                                                             // | || [O.2] IMP_OPEN  ||
    "errors"                                                                                                         // | || [O.2] IMP_ERR   ||
    "strings"                                                                                                        // | || [O.2] IMP_STR   ||
    "testing"                                                                                                        // | || [O.2] IMP_TEST  ||
    "omnicode/track7/infra/links/internal/atlas"                                                                     // | || [O.2] IMP_ATL   ||
    "omnicode/track7/infra/links/tests/common"                                                                       // | || [O.2] IMP_CMN   ||
)                                                                                                                    // | || [O.2] IMP_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Stage-1 Revision & Expected Mask Pins | Z=0 PINS ]-------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, expected atlas file baton mask (`0x07`), file count (`3`) & DAR error codes.           | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees every `internal/atlas` source file contributes its bit before Stage 1 passes.            | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Typed Go constants verified by `verifyFuncSuiteCalipers()` in Block 4.                              | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Revision, Baton Mask & Error Constants ([MIN/REQ]) ]----------------------------------------------- | || [O.3.1] CONSTS  ||
// || | - - [ Group O.3.1.a: Revision, Expected Baton Mask & Error Pins ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
const funcSuiteInterfaceRev uint32 = 5                                                                             // ==| || [PIN] REV=5     ||
const funcExpectedAtlasFiles uint32 = 3                                                                              // | || [PIN] FILES=3   ||
const funcExpectedBatonMask uint32 = 0x07                                                                            // | || [PIN] MASK=07   ||
const funcErrOk uint16 = 0                                                                                           // | || [ERR] OK=0      ||
const funcErrFault uint16 = 1                                                                                        // | || [ERR] FAULT=1   ||
const funcErrTripwire uint16 = 2                                                                                   // ==| || [ERR] TRIP=2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Stage-1 Quad-State Enum, Config, Flight Card & Proof Sheet | Z=0 ONTOLOGY ]----------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `funcStatus`, `funcCfg`, `funcFlightCard` & 16B `funcProofSheet` for Stage 1.               | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Stage-1 functional suites structurally symmetric with Option A Go packages.                   | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Plain value structs paired with 4-section `Test*` hooks inside Block 4.                             | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Quad-State Enum, Suite Config & Proof Sheet ([STD]) ]---------------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: Value-Typed T4 Status, Config & Proof Sheet ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
type funcStatus int8                                                                                                 // | || [O.4] ST_DEF    ||
const (                                                                                                              // | || [O.4] ST_OPEN   ||
    funcProceed  funcStatus = 1                                                                                    // ==| || [+1] PROCEED    ||
    funcAwait    funcStatus = 0                                                                                      // | || [0] AWAIT       ||
    funcRollback funcStatus = -1                                                                                     // | || [-1] ROLLBACK   ||
    funcHalt     funcStatus = -2                                                                                     // | || [NULL] HALT     ||
)                                                                                                                    // | || [O.4] ST_END    ||
type funcCfg struct {                                                                                                // | || [O.4] CF_DEF    ||
    VersionTag uint32                                                                                                // | || [POD] VERSION   ||
    FileMask   uint32                                                                                                // | || [POD] MASK      ||
}                                                                                                                    // | || [POD] END_CF    ||
type funcFlightCard struct {                                                                                         // | || [O.4] FC_DEF    ||
    Resolved  funcCfg                                                                                                // | || [POD] RESOLVED  ||
    BatonMask uint32                                                                                                 // | || [POD] BATON     ||
    DarCode   uint32                                                                                                 // | || [POD] DAR       ||
    MacroCPI  int8                                                                                                   // | || [POD] MACRO     ||
    MicroSI   int8                                                                                                   // | || [POD] MICRO     ||
    Reserved  uint16                                                                                                 // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
type funcProofSheet struct {                                                                                         // | || [O.4] PS_DEF    ||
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
var errFuncSuiteFault = errors.New("links functional suite screen failed")                                           // | || [O.4] ERR_VAR   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Confirms each links source file passes its own quick health check before deeper runs.  : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Imports strictly Go stdlib + `internal/atlas` + `tests/common` to screen all 3   : || [O.5] INTERMED  ||
// ||   :   files (`types.go`, `collect.go`, `render.go`) across 4 Clean Water sections under `-race`.                  : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Stage-1 functional intake enforcing per-file Proof Sheet convergence    : || [O.5] ENGINE    ||
// ||   :   (`0x07`), Tryte5 projection checks, and pure helper verification with zero I/O or network traffic.          : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=go_opening.pkg | wx_safe=true | zero_deps=true | cgo=false | python=false               : || [O.6] POSTURE   ||
// ||   : @intake_posture+ egress=false | read_only=true | no_leak=true | audience=tri                                  : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ schema_tier=standard | subsections=4 | groups=4                                              : || [O.6] POSTURE++ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Links Stage-1 Functional Screen Helpers   | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] Types & Collect Screen | [B.2] Render & Surface Screen | [B.3] WHY           || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.3 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]---------+ || [B.0] ORG CHART ||
// || | - [class] go_body.pkg : Stage-1 Clean Water per-file screen helpers over `types.go`, `collect.go`, `render.go`. | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   File Screens     : `screenTypesFile`, `screenCollectFile`, `screenRenderFile` (`0x07`).      | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Surface & Traps  : `checkFuncAlwaysPass`, `checkFuncNeverFail`, `checkFuncInvariants`.       | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Tri-Aud & Contract: Everyday/Intermediate/Systems WHY + verified `@body_contract`.           | || [B.0] ITEM_3    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Per-File Stage-1 Baton Screens (`types`, `collect`, `render`) | Z=0 FILE_SCREENS ]------------+ || [B.1] SCREENS   ||
// || | DOC: WHAT - Verifies calipers, Proof Sheets, Flight Cards, Tryte5 rails & Commit gates for each atlas file.     | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Stage 1 screens every source file 1:1 and converges earned bits into the `0x07` folder baton.       | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Calls exported `Verify*Calipers`, `Build*ProofSheet`, `Build*FlightCard`, and `Commit*Card`.        | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Per-File Baton Converger ([MIN/REQ]) ]------------------------------------------------------------- | || [B.1.1] SCR_FN  ||
// || | - - [ Group B.1.1.a: screenAtlasFileBatons ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
// screenAtlasFileBatons screens types, collect & render and converges their 3 baton bits.                           // | || [B.1] DOC_SC1   ||
//   Parameters: t - active *testing.T.                                                                              // | || [B.1] DOC_SC2   ||
//   Returns: uint32 bitmask (bit 0=types, bit 1=collect, bit 2=render; expect 0x07).                                // | || [B.1] DOC_SC3   ||
//   Invariants: Zero disk writes; exercises Proof Sheet, Flight Card, Tryte5 & Commit gates 1:1.                    // | || [B.1] DOC_SC4   ||
//   DAR: [E-LANG-0302 | Rollback] reports which exact atlas file failed Stage-1 screening.                          // | || [B.1] DOC_SC5   ||
func screenAtlasFileBatons(t *testing.T) uint32 {                                                                    // | || [B.1] FN_SC     ||
    t.Helper()                                                                                                       // | || [B.1] SC_HLP    ||
    var mask uint32                                                                                                  // | || [B.1] SC_MSK    ||
    tPS := atlas.BuildTypesProofSheet()                                                                              // | || [B.1] SC_TPS    ||
    tFC := atlas.BuildTypesFlightCard()                                                                              // | || [B.1] SC_TFC    ||
    if atlas.VerifyTypesCalipers() && tPS.EarnedBaton != 0 && atlas.CanCommitTypes(tFC) &&                           // | || [B.1] SC_TC1    ||
        atlas.CommitTypesCard(tFC) == nil &&                                                                         // | || [B.1] SC_TC2A   ||
        atlas.ProjectTypesRailLabel(tFC) == "CLEAR:PROCEED" &&                                                       // | || [B.1] SC_TC2    ||
        atlas.ProjectTypesTryte5(tFC) == 0xF6 && atlas.TypesStatusLabel() == "READY" {                               // | || [B.1] SC_TC3    ||
        mask |= 0x01                                                                                                 // | || [B.1] SC_TB     ||
    }                                                                                                                // | || [B.1] SC_TE     ||
    cPS := atlas.BuildCollectProofSheet()                                                                            // | || [B.1] SC_CPS    ||
    cFC := atlas.BuildCollectFlightCard()                                                                            // | || [B.1] SC_CFC    ||
    if atlas.VerifyCollectCalipers() && cPS.EarnedBaton != 0 && atlas.CanCommitCollect(cFC) &&                       // | || [B.1] SC_CC1    ||
        atlas.CommitCollectCard(cFC) == nil &&                                                                       // | || [B.1] SC_CC2A   ||
        atlas.ProjectCollectRailLabel(cFC) == "CLEAR:PROCEED" &&                                                     // | || [B.1] SC_CC2    ||
        atlas.ProjectCollectTryte5(cFC) == 0xF6 && atlas.CollectStatusLabel() == "READY" {                           // | || [B.1] SC_CC3    ||
        mask |= 0x02                                                                                                 // | || [B.1] SC_CB     ||
    }                                                                                                                // | || [B.1] SC_CE     ||
    rPS := atlas.BuildRenderProofSheet()                                                                             // | || [B.1] SC_RPS    ||
    rFC := atlas.BuildRenderFlightCard()                                                                             // | || [B.1] SC_RFC    ||
    if atlas.VerifyRenderCalipers() && rPS.EarnedBaton != 0 && atlas.CanCommitRender(rFC) &&                         // | || [B.1] SC_RC1    ||
        atlas.CommitRenderCard(rFC) == nil &&                                                                        // | || [B.1] SC_RC2A   ||
        atlas.ProjectRenderRailLabel(rFC) == "CLEAR:PROCEED" &&                                                      // | || [B.1] SC_RC2    ||
        atlas.ProjectRenderTryte5(rFC) == 0xF6 && atlas.RenderStatusLabel() == "READY" {                             // | || [B.1] SC_RC3    ||
        mask |= 0x04                                                                                                 // | || [B.1] SC_RB     ||
    }                                                                                                                // | || [B.1] SC_RE     ||
    return mask                                                                                                      // | || [B.1] SC_RET    ||
}                                                                                                                    // | || [B.1] FN_SCE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Stage-1 Four-Section Clean Water Helpers | Z=0 SEC_HELPERS ]--------------------------------+ || [B.2] SEC_HLP   ||
// || | DOC: WHAT - Runs Always-Pass, Never-Fail, Invariant & Emergence surface screens over `internal/atlas`.          | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Block 4 `TestLinksFuncSec1..4` thin while exercising pure formatting & commit failure modes.  | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Uses `common.BuildSyntheticEntries()` and zero-valued FlightCards to test pass and rejection paths. | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Functional Sections 1..4 Screen Helpers ([MIN/REQ]) ]---------------------------------------------- | || [B.2.1] S14_FN  ||
// || | - - [ Group B.2.1.a: checkFuncSec1..checkFuncSec4 ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
// checkFuncAlwaysPass verifies 3/3 file batons (0x07) & pure formatting helpers on nominal inputs.                  // | || [B.2] DOC_S1A   ||
//   Parameters: t - active *testing.T.                                                                              // | || [B.2] DOC_S1B   ||
//   Returns: none.                                                                                                  // | || [B.2] DOC_S1C   ||
//   Invariants: Zero disk I/O; checks FormatSize, IsBinaryExt & IsCleanRoomPath.                                    // | || [B.2] DOC_S1D   ||
//   DAR: [E-LANG-0302 | Rollback] on any missing file baton bit or helper regression.                               // | || [B.2] DOC_S1E   ||
func checkFuncAlwaysPass(t *testing.T) {                                                                             // | || [B.2] FN_S1     ||
    t.Helper()                                                                                                       // | || [B.2] S1_HLP    ||
    if !common.IsCommonReady() {                                                                                     // | || [B.2] S1_CMN    ||
        t.Fatal("links tests/common workbench not ready")                                                            // | || [B.2] S1_CMNF   ||
    }                                                                                                                // | || [B.2] S1_CMNE   ||
    if got := screenAtlasFileBatons(t); got != funcExpectedBatonMask {                                               // | || [B.2] S1_MSK    ||
        t.Fatalf("Stage-1 atlas baton mask=0x%02X want=0x%02X", got, funcExpectedBatonMask)                          // | || [B.2] S1_MSKF   ||
    }                                                                                                                // | || [B.2] S1_MSKE   ||
    if atlas.FormatSize(512) != "512 B" || atlas.FormatSize(2048) != "2.0 KiB" {                                     // | || [B.2] S1_FSZ    ||
        t.Errorf("FormatSize nominal output drifted")                                                                // | || [B.2] S1_FSZE   ||
    }                                                                                                                // | || [B.2] S1_FSZF   ||
    if !atlas.IsBinaryExt("manual.pdf") || atlas.IsBinaryExt("prelude.h") {                                          // | || [B.2] S1_BIN    ||
        t.Errorf("IsBinaryExt classification drifted")                                                               // | || [B.2] S1_BINE   ||
    }                                                                                                                // | || [B.2] S1_BINF   ||
    t7Mod := atlas.Track7Prefix + "infra/links/go.mod"                                                               // | || [B.2] S1_T7P    ||
    if !atlas.IsCleanRoomPath("AGENTS.md") || !atlas.IsCleanRoomPath(t7Mod) {                                        // | || [B.2] S1_CLN    ||
        t.Errorf("IsCleanRoomPath rejected valid clean-room paths")                                                  // | || [B.2] S1_CLNE   ||
    }                                                                                                                // | || [B.2] S1_CLNF   ||
}                                                                                                                    // | || [B.2] FN_S1E    ||
// checkFuncNeverFail verifies zero-valued FlightCards refuse Commit and project TRIP:HALT (0xF3).                   // | || [B.2] DOC_S2A   ||
//   Parameters: t - active *testing.T.                                                                              // | || [B.2] DOC_S2B   ||
//   Returns: none.                                                                                                  // | || [B.2] DOC_S2C   ||
//   Invariants: Zero-valued cards MUST fail CanCommit* and Commit*Card fail-closed.                                 // | || [B.2] DOC_S2D   ||
//   DAR: [E-LANG-0304 | Halt] prevents unverified FlightCards from committing silently.                             // | || [B.2] DOC_S2E   ||
func checkFuncNeverFail(t *testing.T) {                                                                              // | || [B.2] FN_S2     ||
    t.Helper()                                                                                                       // | || [B.2] S2_HLP    ||
    var badT atlas.TypesFlightCard                                                                                   // | || [B.2] S2_BT     ||
    var badC atlas.CollectFlightCard                                                                                 // | || [B.2] S2_BC     ||
    var badR atlas.RenderFlightCard                                                                                  // | || [B.2] S2_BR     ||
    if atlas.CanCommitTypes(badT) || atlas.CommitTypesCard(badT) == nil ||                                           // | || [B.2] S2_TC     ||
        atlas.ProjectTypesRailLabel(badT) != "TRIP:HALT" || atlas.ProjectTypesTryte5(badT) != 0xF3 {                 // | || [B.2] S2_TR     ||
        t.Errorf("zero TypesFlightCard did not fail-closed")                                                         // | || [B.2] S2_TE     ||
    }                                                                                                                // | || [B.2] S2_TF     ||
    if atlas.CanCommitCollect(badC) || atlas.CommitCollectCard(badC) == nil ||                                       // | || [B.2] S2_CC     ||
        atlas.ProjectCollectTryte5(badC) != 0xF3 {                                                                   // | || [B.2] S2_CR     ||
        t.Errorf("zero CollectFlightCard did not fail-closed")                                                       // | || [B.2] S2_CE     ||
    }                                                                                                                // | || [B.2] S2_CF     ||
    if atlas.CanCommitRender(badR) || atlas.CommitRenderCard(badR) == nil ||                                         // | || [B.2] S2_RC     ||
        atlas.ProjectRenderTryte5(badR) != 0xF3 {                                                                    // | || [B.2] S2_RR     ||
        t.Errorf("zero RenderFlightCard did not fail-closed")                                                        // | || [B.2] S2_RE     ||
    }                                                                                                                // | || [B.2] S2_RF     ||
}                                                                                                                    // | || [B.2] FN_S2E    ||
// checkFuncInvariants verifies SHA256Hex determinism, StatusBadge tags, and WriteTable markdown.                    // | || [B.2] DOC_S3A   ||
//   Parameters: t - active *testing.T.                                                                              // | || [B.2] DOC_S3B   ||
//   Returns: none.                                                                                                  // | || [B.2] DOC_S3C   ||
//   Invariants: SHA256Hex always returns 64 lowercase hex digits; WriteTable emits markdown rows.                   // | || [B.2] DOC_S3D   ||
//   DAR: [E-LANG-0302 | Rollback] on hash length or table badge formatting drift.                                   // | || [B.2] DOC_S3E   ||
func checkFuncInvariants(t *testing.T) {                                                                             // | || [B.2] FN_S3     ||
    t.Helper()                                                                                                       // | || [B.2] S3_HLP    ||
    h1 := atlas.SHA256Hex([]byte("omnicode-links-stage1"))                                                           // | || [B.2] S3_H1     ||
    h2 := atlas.SHA256Hex([]byte("omnicode-links-stage1"))                                                           // | || [B.2] S3_H2     ||
    if len(h1) != 64 || h1 != h2 {                                                                                   // | || [B.2] S3_HC     ||
        t.Fatalf("SHA256Hex unstable or wrong length: %q", h1)                                                       // | || [B.2] S3_HE     ||
    }                                                                                                                // | || [B.2] S3_HF     ||
    entries := common.BuildSyntheticEntries()                                                                        // | || [B.2] S3_EN     ||
    if len(entries) != common.ExpectedRootFixtures {                                                                 // | || [B.2] S3_EC     ||
        t.Fatalf("expected %d root fixtures, got %d", common.ExpectedRootFixtures, len(entries))                     // | || [B.2] S3_EE     ||
    }                                                                                                                // | || [B.2] S3_EF     ||
    var sb strings.Builder                                                                                           // | || [B.2] S3_SB     ||
    atlas.WriteTable(&sb, entries, "")                                                                               // | || [B.2] S3_WT     ||
    if !strings.Contains(sb.String(), "README.md") || atlas.StatusBadge(entries[0]) == "" {                          // | || [B.2] S3_WC     ||
        t.Errorf("WriteTable or StatusBadge produced empty output")                                                  // | || [B.2] S3_WE     ||
    }                                                                                                                // | || [B.2] S3_WF     ||
}                                                                                                                    // | || [B.2] FN_S3E    ||
// checkFuncEmergence confirms all 3 atlas module IDs & sealed batons converge cleanly to Stage 2.                   // | || [B.2] DOC_S4A   ||
//   Parameters: t - active *testing.T.                                                                              // | || [B.2] DOC_S4B   ||
//   Returns: none.                                                                                                  // | || [B.2] DOC_S4C   ||
//   Invariants: All 3 *Sealed constants == 1 & *ModuleID values share track7.infra.links.                           // | || [B.2] DOC_S4D   ||
//   DAR: [E-LANG-0302 | Rollback] on module seal or namespace drift.                                                // | || [B.2] DOC_S4E   ||
func checkFuncEmergence(t *testing.T) {                                                                              // | || [B.2] FN_S4     ||
    t.Helper()                                                                                                       // | || [B.2] S4_HLP    ||
    if atlas.TypesSealed != 1 || atlas.CollectSealed != 1 || atlas.RenderSealed != 1 {                               // | || [B.2] S4_SL     ||
        t.Fatalf("expected all 3 atlas files sealed == 1")                                                           // | || [B.2] S4_SLE    ||
    }                                                                                                                // | || [B.2] S4_SLF    ||
    ids := []string{atlas.TypesModuleID, atlas.CollectModuleID, atlas.RenderModuleID}                                // | || [B.2] S4_IDS    ||
    for _, id := range ids {                                                                                         // | || [B.2] S4_LP     ||
        if !strings.HasPrefix(id, "omnicode.track7.infra.links.") {                                                  // | || [B.2] S4_ID     ||
            t.Errorf("unexpected atlas module ID namespace: %q", id)                                                 // | || [B.2] S4_IDE    ||
        }                                                                                                            // | || [B.2] S4_IDF    ||
    }                                                                                                                // | || [B.2] S4_LPE    ||
}                                                                                                                    // | || [B.2] FN_S4E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// ||   + - [ B.3: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.3] WHY       ||
// ||   : For Everyday Builders: Runs fast front-door checks on each links source file before heavier tests begin.      : || [B.3] HUMAN     ||
// ||   : For Intermediate Developers: Converges `types.go`, `collect.go`, and `render.go` Proof Sheets (`0x07`) and    : || [B.3] INTERMED  ||
// ||   :   checks zero-valued FlightCard rejection, SHA-256 stability, and markdown table emission in memory.          : || [B.3] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Stage-1 Clean Water Filter body separating screening logic cleanly      : || [B.3] ENGINE    ||
// ||   :   from Block 4 thin `Test*` entrypoints under zero-dep Go 1.26 `-race`.                                       : || [B.3] ENGINE+   ||
// ||   : @body_contract class=go_body.pkg | archetype=verification_probe.go_functional | zero_deps=true | cgo=false    : || [B.3] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=2 | groups=2                 : || [B.3] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.3] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Links Functional Bench  | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Stage-1 Functional Bench (class=go_audit.pkg | A.0 -> A.1..A.6 | AUDIT --> CLOSING) ]-------+ || [REQ] A.0 INDEX ||
// || | - [class]   go_audit.pkg : Stage-1 Clean Water functional bench (`TestLinksFuncSec1..4`) for `infra/links`.     | || [A.0] HOST_CLS  ||
// || | - [A.1]     [MIN/REQ] [VERIFY]   Always Pass  : `verifyFuncSuiteCalipers` & `TestLinksFuncSec1AlwaysPass`.      | || [A.0] STEP_1    ||
// || | - [A.2]     [MIN/REQ] [VALIDATE] Never Fail   : `PreflightFuncSuite` & `TestLinksFuncSec2NeverFail`.            | || [A.0] STEP_2    ||
// || | - [A.3]     [STD]     [ASSERT]   Signal Triad : `TestLinksFuncSec3Invariants`, Quad-State signals & `DAR_MAP`.  | || [A.0] STEP_3    ||
// || | - [A.4]     [STD]     [EMERGE]   Baton Seam   : `TestLinksFuncSec4Emergence` converging `0x07` to Stage 2.      | || [A.0] STEP_4    ||
// || | - [A.5]     [MIN/REQ] [PROOF]    Proof Sheet  : Executable 16B `buildFuncProofSheet` ahead of Block 5.          | || [A.0] STEP_5    ||
// || | - [A.6]     [MIN/REQ] [WHY]      Tri-Aud/Seal : Everyday/Intermediate/Systems WHY & `@audit_contract`.          | || [A.0] STEP_6    ||
// || | T4 Tripwires: +1:PROCEED | 0:AWAIT | -1:ROLLBACK | NULL:HALT (non-destructive self_audit bench).                | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Calipers & Stage-1 Surface Screen) | Z=0 ALWAYS_PASS ]---------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Checks suite calipers (`0x07`) and runs `TestLinksFuncSec1AlwaysPass` over 3/3 atlas files.         | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Thin Block 4 test hook keeps screening logic cleanly separated in Block 3.                          | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Delegates directly to Block 3 `checkFuncAlwaysPass(t)` after caliper verification.                  | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Calipers & Section 1 Test Hook ([MIN/REQ]) ]------------------------------------------------------- | || [A.1.1] S1_FN   ||
// || | - - [ Group A.1.1.a: verifyFuncSuiteCalipers & TestLinksFuncSec1AlwaysPass ] - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
// verifyFuncSuiteCalipers verifies Rev 5, 3-file baton mask 0x07 & DAR error pins.                                  // | || [A.1] DOC_VC1   ||
//   Parameters: none.                                                                                               // | || [A.1] DOC_VC2   ||
//   Returns: true when Stage-1 suite pins hold.                                                                     // | || [A.1] DOC_VC3   ||
//   Invariants: Pure O(1) check with zero disk writes.                                                              // | || [A.1] DOC_VC4   ||
//   DAR: [E-LANG-0304 | Halt] trips on expected file mask drift.                                                    // | || [A.1] DOC_VC5   ||
func verifyFuncSuiteCalipers() bool {                                                                                // | || [A.1] FN_VC     ||
    return funcSuiteInterfaceRev == 5 &&                                                                             // | || [A.1] VC_1A     ||
        funcExpectedAtlasFiles >= 3 && funcExpectedAtlasFiles <= 8 &&                                                // | || [A.1] VC_1      ||
        funcExpectedBatonMask == 0x07 && funcErrOk == 0 && funcErrTripwire == 2                                    // ==| || [A.1] VC_2      ||
}                                                                                                                    // | || [A.1] FN_VCE    ||
// TestLinksFuncSec1AlwaysPass runs Stage-1 Section 1 screening over types, collect & render.                        // | || [A.1] DOC_T1A   ||
//   Parameters: t - Go test runner context.                                                                         // | || [A.1] DOC_T1B   ||
//   Returns: none.                                                                                                  // | || [A.1] DOC_T1C   ||
//   Invariants: Zero disk writes; `-race` clean.                                                                    // | || [A.1] DOC_T1D   ||
//   DAR: [E-LANG-0302 | Rollback] on any missing file baton or pure helper fault.                                   // | || [A.1] DOC_T1E   ||
func TestLinksFuncSec1AlwaysPass(t *testing.T) {                                                                     // | || [A.1] FN_T1     ||
    if !IsFuncSuiteReady() {                                                                                         // | || [A.1] T1_RDY    ||
        t.Fatal("links functional suite failed readiness check")                                                     // | || [A.1] T1_ERR    ||
    }                                                                                                                // | || [A.1] T1_END    ||
    checkFuncAlwaysPass(t)                                                                                           // | || [A.1] T1_RUN    ||
}                                                                                                                    // | || [A.1] FN_T1E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Preflight & Fail-Closed Cards) | Z=0 NEVER_FAIL ]-------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Runs `PreflightFuncSuite` and `TestLinksFuncSec2NeverFail` verifying zero-card Commit refusal.      | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Confirms unverified FlightCards always project `TRIP:HALT` (`0xF3`) cleanly.                        | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Delegates directly to Block 3 `checkFuncNeverFail(t)`.                                              | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Preflight & Section 2 Test Hook ([MIN/REQ]) ]------------------------------------------------------ | || [A.2.1] S2_FN   ||
// || | - - [ Group A.2.1.a: PreflightFuncSuite & TestLinksFuncSec2NeverFail ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
// PreflightFuncSuite validates Stage-1 calipers & silo workbench readiness cleanly.                                 // | || [A.2] DOC_PF1   ||
//   Parameters: none.                                                                                               // | || [A.2] DOC_PF2   ||
//   Returns: funcProceed when calipers & common workbench are ready, else funcHalt.                                 // | || [A.2] DOC_PF3   ||
//   Invariants: Zero filesystem I/O.                                                                                // | || [A.2] DOC_PF4   ||
//   DAR: [E-LANG-0304 | Halt] stops broken Stage-1 execution fail-closed.                                           // | || [A.2] DOC_PF5   ||
func PreflightFuncSuite() funcStatus {                                                                               // | || [A.2] FN_PF     ||
    if !verifyFuncSuiteCalipers() || !common.IsCommonReady() || !atlas.IsTypesReady() {                              // | || [A.2] PF_CK     ||
        return funcHalt                                                                                              // | || [A.2] PF_HL     ||
    }                                                                                                                // | || [A.2] PF_END    ||
    return funcProceed                                                                                             // ==| || [A.2] PF_OK     ||
}                                                                                                                    // | || [A.2] FN_PFE    ||
// TestLinksFuncSec2NeverFail runs Stage-1 Section 2 fail-closed FlightCard checks.                                  // | || [A.2] DOC_T2A   ||
//   Parameters: t - Go test runner context.                                                                         // | || [A.2] DOC_T2B   ||
//   Returns: none.                                                                                                  // | || [A.2] DOC_T2C   ||
//   Invariants: Zero disk writes; `-race` clean.                                                                    // | || [A.2] DOC_T2D   ||
//   DAR: [E-LANG-0304 | Halt] if any unverified card commits silently.                                              // | || [A.2] DOC_T2E   ||
func TestLinksFuncSec2NeverFail(t *testing.T) {                                                                      // | || [A.2] FN_T2     ||
    checkFuncNeverFail(t)                                                                                            // | || [A.2] T2_RUN    ||
}                                                                                                                    // | || [A.2] FN_T2E    ||
// || | Bounds   : min/max/parity calipers verified non-destructively (rev=5, zero live writes, -race clean)            | || [A.2] BOUNDS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Signal Triad, DAR_MAP & Pure Helper Invariants | Z=0 ASSERTIONS ]-----------------+ || [A.3] ASSERT    ||
// || | DOC: WHAT - Runs `TestLinksFuncSec3Invariants` over `SHA256Hex`, `StatusBadge` & `WriteTable`.                  | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Confirms digest width and Markdown rendering stay deterministic across runs.                        | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Thin `Test*` hook delegating to Block 3 `checkFuncInvariants(t)`.                                   | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Invariant Hook & DAR_MAP ([STD]) ]----------------------------------------------------------------- | || [A.3.1] S3_FN   ||
// || | - - [ Group A.3.1.a: TestLinksFuncSec3Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
// || | Signal (+1:CLEAR) : 3/3 atlas file batons (0x07), SHA-256 & badges hold                                         | || [A.3] CLEAR     ||
// || | Tripwire (NULL)   : Halt fail-closed if any unverified FlightCard commits                                       | || [A.3] TRIPWIRE  ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Stage-1 Links Signal Semantics                      | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=batons[E-LANG-0302]@R20 | A.2=cards[0304]@R10 | A.3=hash[0302]@R15 | A.4=seals[0302]@R5          | || [A.3] DAR_MAP   ||
// TestLinksFuncSec3Invariants runs Stage-1 Section 3 SHA-256 & WriteTable invariant checks.                         // | || [A.3] DOC_T3A   ||
//   Parameters: t - Go test runner context.                                                                         // | || [A.3] DOC_T3B   ||
//   Returns: none.                                                                                                  // | || [A.3] DOC_T3C   ||
//   Invariants: Zero disk writes; `-race` clean.                                                                    // | || [A.3] DOC_T3D   ||
//   DAR: [E-LANG-0302 | Rollback] on hash or markdown table formatting drift.                                       // | || [A.3] DOC_T3E   ||
func TestLinksFuncSec3Invariants(t *testing.T) {                                                                     // | || [A.3] FN_T3     ||
    checkFuncInvariants(t)                                                                                           // | || [A.3] T3_RUN    ||
}                                                                                                                    // | || [A.3] FN_T3E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Stage-1 Module Seal Convergence | Z=0 EMERGENCE ]---------------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Runs `TestLinksFuncSec4Emergence` confirming all 3 atlas seals & namespaces converge cleanly.       | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Certifies Stage-1 Clean Water screen passed before Stage-2 unit testing climbs higher.              | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Thin `Test*` hook delegating to Block 3 `checkFuncEmergence(t)`.                                    | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Emergence Test Hook ([STD]) ]---------------------------------------------------------------------- | || [A.4.1] S4_FN   ||
// || | - - [ Group A.4.1.a: TestLinksFuncSec4Emergence ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.4.1.a   ||
// TestLinksFuncSec4Emergence runs Stage-1 Section 4 sealed baton convergence verification.                          // | || [A.4] DOC_T4A   ||
//   Parameters: t - Go test runner context.                                                                         // | || [A.4] DOC_T4B   ||
//   Returns: none.                                                                                                  // | || [A.4] DOC_T4C   ||
//   Invariants: Zero disk writes; `-race` clean.                                                                    // | || [A.4] DOC_T4D   ||
//   DAR: [E-LANG-0302 | Rollback] on module seal or namespace drift.                                                // | || [A.4] DOC_T4E   ||
func TestLinksFuncSec4Emergence(t *testing.T) {                                                                      // | || [A.4] FN_T4     ||
    checkFuncEmergence(t)                                                                                            // | || [A.4] T4_RUN    ||
}                                                                                                                    // | || [A.4] FN_T4E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 16-Byte Stage-1 Proof Sheet | Z=0 PROOF_SHEET ]-------------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes Stage-1 readiness into one 16-byte `funcProofSheet` POD ahead of Block 5 Closing.       | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Stage-1 test suites symmetric with Option A production Proof Sheets.                          | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates calipers + preflight once (1x) cleanly in memory.                                         | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Executable 16B Proof Sheet Constructor ([MIN/REQ]) ]----------------------------------------------- | || [A.5.1] PS_FN   ||
// || | - - [ Group A.5.1.a: buildFuncProofSheet ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// buildFuncProofSheet synthesizes Stage-1 calipers and preflight status into a 16B POD.                             // | || [A.5] DOC_PS1   ||
//   Parameters: none.                                                                                               // | || [A.5] DOC_PS2   ||
//   Returns: funcProofSheet with EarnedBaton=0x01 when Valid and Sound.                                             // | || [A.5] DOC_PS3   ||
//   Invariants: Zero filesystem writes.                                                                             // | || [A.5] DOC_PS4   ||
//   DAR: Populates EscalationCode=funcErrTripwire on Halt.                                                          // | || [A.5] DOC_PS5   ||
func buildFuncProofSheet() funcProofSheet {                                                                          // | || [A.5] FN_PS     ||
    s1 := funcHalt                                                                                                   // | || [A.5] PS_S1     ||
    if verifyFuncSuiteCalipers() {                                                                                   // | || [A.5] PS_C1     ||
        s1 = funcProceed                                                                                             // | || [A.5] PS_P1     ||
    }                                                                                                                // | || [A.5] PS_F1     ||
    s2 := PreflightFuncSuite()                                                                                       // | || [A.5] PS_S2     ||
    ps := funcProofSheet{                                                                                            // | || [A.5] PS_LIT0   ||
        Sec1Verify: int8(s1), Sec2Validate: int8(s2), Sec3Triad: int8(s2), Sec4Emerge: int8(s2),                     // | || [A.5] PS_LIT    ||
    }                                                                                                                // | || [A.5] PS_LIT1   ||
    if s1 == funcProceed && s2 == funcProceed {                                                                      // | || [A.5] PS_OK     ||
        ps.EarnedBaton = 0x01                                                                                        // | || [A.5] PS_BTN    ||
        ps.CriteriaMask = 0x000F                                                                                     // | || [A.5] PS_MSK    ||
        ps.Validity = 1                                                                                              // | || [A.5] PS_VAL    ||
        ps.Soundness = 1                                                                                             // | || [A.5] PS_SND    ||
        ps.T4Verdict = int8(funcProceed)                                                                             // | || [A.5] PS_T4     ||
        return ps                                                                                                    // | || [A.5] PS_RET1   ||
    }                                                                                                                // | || [A.5] PS_OFI    ||
    ps.EscalationCode = funcErrTripwire                                                                              // | || [A.5] PS_ESC    ||
    ps.T4Verdict = int8(funcHalt)                                                                                    // | || [A.5] PS_HT4    ||
    return ps                                                                                                        // | || [A.5] PS_RET2   ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Runs four rapid front-door checks on the links files before heavier tests execute.     : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Hosts thin `TestLinksFuncSec1..4` entrypoints converging `0x07` file batons      : || [A.6] INTERMED  ||
// ||   :   cleanly under `go test -count=1 -race` with zero disk or network side effects.                              : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Stage-1 Clean Water Filter audit bench matching Option A 16B Proof POD. : || [A.6] ENGINE    ||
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
// || +---[ C.0: CLOSING INDEX (class=go_closing.pkg | role=functional_test_suite | AUDIT --> CLOSING) | Z=0 T4 PORT ]--+ || [C.0] INDEX     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & Readiness : `buildFuncFlightCard`, `IsFuncSuiteReady`, `FuncSuiteStatusLabel`| || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors   : `projectFuncRailLabel` & 4 safe-stop T4 Stage-1 positions.       | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Suite Seal       : `funcSuiteModuleID`, `funcSuiteSealed` & Block 4 A.5 proof ref.  | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate      : `canCommitFuncSuite` & verified `@closing_contract`.             | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rdKey: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.      | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Stage-1 Flight Card & Readiness Probes | Z=0 EXEC ]--------------------------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `buildFuncProofSheet` once (1x) and stamps `funcFlightCard` cleanly.                   | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Stage-1 suite readiness gates symmetric with every Option A production Go package.            | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `buildFuncFlightCard` & `IsFuncSuiteReady` consume Block 4 `buildFuncProofSheet` cleanly.           | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Suite Flight Card & Readiness Handshake ([MIN/REQ]) ]----------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Suite Readiness & Flight Card ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
// buildFuncFlightCard populates a funcFlightCard once (1x) from Block 4 A.5 Proof Sheet.                            // | || [C.1] DOC_FC1   ||
//   Parameters: cfg - optional pointer to funcCfg.                                                                  // | || [C.1] DOC_FC2   ||
//   Returns: funcFlightCard with BatonMask=0x01 strictly when EarnedBaton != 0.                                     // | || [C.1] DOC_FC3   ||
//   Invariants: Evaluates buildFuncProofSheet once (1x); zero double preflight.                                     // | || [C.1] DOC_FC4   ||
//   DAR: Carries EscalationCode for [E-LANG-0302 | Rollback] or [E-LANG-0304 | Halt].                               // | || [C.1] DOC_FC5   ||
func buildFuncFlightCard(cfg *funcCfg) funcFlightCard {                                                              // | || [C.1] FN_FC     ||
    ps := buildFuncProofSheet()                                                                                      // | || [C.1] FC_GATE   ||
    card := funcFlightCard{                                                                                          // | || [C.1] FC_LIT    ||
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
// IsFuncSuiteReady returns true when buildFuncProofSheet earns a non-zero baton (1x).                               // | || [C.1] DOC_RDY1  ||
//   Parameters: none.                                                                                               // | || [C.1] DOC_RDY2  ||
//   Returns: true when EarnedBaton != 0 and canCommitFuncSuite holds.                                               // | || [C.1] DOC_RDY3  ||
//   Invariants: Non-panicking O(1) readiness probe.                                                                 // | || [C.1] DOC_RDY4  ||
//   DAR: Returns false on [E-LANG-0304 | Halt] preflight failure.                                                   // | || [C.1] DOC_RDY5  ||
func IsFuncSuiteReady() bool {                                                                                       // | || [C.1] FN_RDY    ||
    card := buildFuncFlightCard(nil)                                                                                 // | || [C.1] RDY_CRD   ||
    return canCommitFuncSuite(card) && projectFuncRailLabel(card) != "TRIP:HALT"                                     // | || [C.1] RDY_RET   ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
// FuncSuiteStatusLabel returns "READY" or "UNAVAILABLE" for Stage-1 startup diagnostics.                            // | || [C.1] DOC_STS1  ||
//   Parameters: none.                                                                                               // | || [C.1] DOC_STS2  ||
//   Returns: "READY" on earned baton, else "UNAVAILABLE".                                                           // | || [C.1] DOC_STS3  ||
//   Invariants: Pure status formatter with zero side effects.                                                       // | || [C.1] DOC_STS4  ||
//   DAR: Emits "UNAVAILABLE" whenever [E-LANG-0304 | Halt] trips.                                                   // | || [C.1] DOC_STS5  ||
func FuncSuiteStatusLabel() string {                                                                                 // | || [C.1] FN_STS    ||
    if IsFuncSuiteReady() {                                                                                          // | || [C.1] STS_CHK   ||
        return "READY"                                                                                               // | || [C.1] STS_OK    ||
    }                                                                                                                // | || [C.1] STS_END   ||
    return "UNAVAILABLE"                                                                                             // | || [C.1] STS_BAD   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects Stage-1 proof onto 4 safe-stop T4 positions and Macro/Micro rails.                         | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe stopping routes any red Stage-1 file screen straight to its broken `internal/atlas` file.      | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Non-`+1:PROCEED` outcomes reverse-walk `Closing <-- Audit <-- Body` cleanly.                        | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Double-Rail Walk ([MIN/REQ]) ]---------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits & Reverse-Walk Rails ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( All 3 atlas files earn Stage-1 batons `0x07` cleanly )                              | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Nil fallback readiness probe resting cleanly at 0:AWAIT )                           | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Any file baton, SHA-256, or helper regression caught by `go test` )                 | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Zero FlightCard commits silently or calipers drift fail-closed )                    | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
// projectFuncRailLabel projects a funcFlightCard onto its Double-Rail posture label string.                         // | || [C.2] DOC_PRL1  ||
//   Parameters: card - value copy of funcFlightCard.                                                                // | || [C.2] DOC_PRL2  ||
//   Returns: "CLEAR:PROCEED", "CLEAR:AWAIT", "THROW:ROLLBACK", or "TRIP:HALT".                                      // | || [C.2] DOC_PRL3  ||
//   Invariants: Pure total function over (MacroCPI, MicroSI).                                                       // | || [C.2] DOC_PRL4  ||
//   DAR: Maps [E-LANG-0304 | Halt] -> "TRIP:HALT", [E-LANG-0302 | Rollback] -> "THROW:ROLLBACK".                    // | || [C.2] DOC_PRL5  ||
func projectFuncRailLabel(card funcFlightCard) string {                                                              // | || [C.2] FN_PRL    ||
    if card.MacroCPI <= 0 || card.MicroSI <= int8(funcHalt) {                                                        // | || [C.2] PRL_H     ||
        return "TRIP:HALT"                                                                                           // | || [C.2] PRL_HR    ||
    }                                                                                                                // | || [C.2] PRL_HE    ||
    if card.MicroSI == int8(funcRollback) {                                                                          // | || [C.2] PRL_R     ||
        return "THROW:ROLLBACK"                                                                                      // | || [C.2] PRL_RR    ||
    }                                                                                                                // | || [C.2] PRL_RE    ||
    if card.MicroSI == int8(funcAwait) {                                                                             // | || [C.2] PRL_A     ||
        return "CLEAR:AWAIT"                                                                                         // | || [C.2] PRL_AR    ||
    }                                                                                                                // | || [C.2] PRL_AE    ||
    return "CLEAR:PROCEED"                                                                                         // ==| || [C.2] PRL_PR    ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Suite Seal & Proof Card Reference | Z=0 RECORD ]------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `funcSuiteModuleID` matching Block 1 `@id` and `funcSuiteSealed` baton constant.          | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives Track 7 `omnicheck` and `infra/omni` one uniform identity across all 4 Clean Water stages.    | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` cleanly.                         | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Suite Identity Constant & Earned Baton ([MIN/REQ]) ]----------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Suite ID & Sealed Baton ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
const funcSuiteModuleID string = "omnicode.track7.infra.links.tests.functional"                                      // | || [C.3] SEAL_ID   ||
const funcSuiteSealed uint32 = 1                                                                                   // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Suite Commit Gate & @closing_contract | Z=0 COMMIT ]-----------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law via `canCommitFuncSuite` and declares `@closing_contract`.                      | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Ensures Stage-1 readiness clears ONLY when Block 4 Proof Sheet earned a non-zero baton.             | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Pure O(1) Commit Law predicate invoked by `IsFuncSuiteReady()`.                                     | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate ([STD]) ]--------------------------------------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On / Rest Predicate ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
// canCommitFuncSuite returns true strictly when card satisfies Stage-1 Commit Law invariants.                       // | || [C.4] DOC_CAN1  ||
//   Parameters: card - value copy of funcFlightCard.                                                                // | || [C.4] DOC_CAN2  ||
//   Returns: true iff Sealed==1, BatonMask!=0, DarCode==0, MacroCPI>0, MicroSI>=0 & pad==0.                         // | || [C.4] DOC_CAN3  ||
//   Invariants: Pure O(1) Commit Law predicate; never mutates state.                                                // | || [C.4] DOC_CAN4  ||
//   DAR: Refusal fails readiness check cleanly.                                                                     // | || [C.4] DOC_CAN5  ||
func canCommitFuncSuite(card funcFlightCard) bool {                                                                  // | || [C.4] FN_CAN    ||
    return funcSuiteSealed == 1 && funcSuiteModuleID != "" &&                                                        // | || [C.4] CAN_SLD   ||
        card.BatonMask != 0 && card.DarCode == 0 &&                                                                  // | || [C.4] CAN_BTN   ||
        card.MacroCPI > 0 && card.MicroSI >= int8(funcAwait) && card.Reserved == 0                                 // ==| || [C.4] CAN_PAD   ||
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
// ||   : For Everyday Builders: Closes Stage-1 links surface screening before deeper unit and sync tests run.          : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Converges `types.go`, `collect.go`, and `render.go` batons (`0x07`) under `-race`: || [C.5] INTERMED  ||
// ||   :   strictly offline with zero external test frameworks.                                                        : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Stage-1 Clean Water Filter Block 5 port publishing `funcSuiteModuleID`, : || [C.5] ENGINE    ||
// ||   :   `funcSuiteSealed`, `funcFlightCard` & derived ALGO-02 V2 3rd key cleanly.                                   : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : All 3 `internal/atlas` files clear Stage-1 screening (`0x07`) cleanly.     : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Fallback readiness check holds calmly at rest with zero repo writes.       : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Any file baton, SHA-256, or table formatting drift fails `go test -race`.  : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Any unverified FlightCard commit bypass halts fail-closed immediately.     : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Daniel 8:21 (open:WEB) [C90.117[000--]]                                                  : || [C.5] 3RD_KEY   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
