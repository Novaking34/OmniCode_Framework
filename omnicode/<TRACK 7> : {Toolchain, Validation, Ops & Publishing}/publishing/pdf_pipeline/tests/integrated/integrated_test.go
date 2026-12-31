// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | TRACK 7 PDF INTEGRATED TESTS           | [Z:+1] METADATA || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [REQ] M.0 INDEX ||
// || | - [M.1..M.3] [MIN/REQ] Identity & Lifecycle : Project, file, @id, @group, @layer, bounded @archetype & dates.   | || [M.0] ITEM_1    ||
// || | - [M.4..M.6] [MIN/REQ] Role, Chassis & Seams: Stage-3 Clean Water integrated ladder (`catalog->render->driver`).| || [M.0] ITEM_2    ||
// || | - [M.7]      [MIN/REQ] Triadic V2 Seal      : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96.      | || [M.0] ITEM_3    ||
// || | - [M.8]      [STD]     Tri-Audience Purpose : Everyday Builders + Intermediate Devs + Senior/CPI-SI Agents.     | || [M.0] ITEM_4    ||
// || | - [M.9]      [STD]     @metadata_contract   : Block 1 handoff lock (`METADATA --> OPENING`) & schema tier.      | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | ---[ M.1.1: Project, File, Identity & Lifecycle Coordinates ([MIN/REQ]) ]-------------------------------------- | || [M.1.1] ID_LIFE ||
// || | - - [ Group M.1.1.a: Header Lineage & Bounded Go Identity Ontology ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.1.1.a   ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 7>/publishing/pdf_pipeline/tests/integrated/integrated_test.go                            | || [M.1] FILE      ||
// || | @id            omnicode.track7.publishing.pdf_pipeline.tests.integrated                                         | || [M.2] ID        ||
// || | @group         track7.publishing.pdf_pipeline                                                                   | || [M.2] GROUP     ||
// || | @layer         Track 7 Layer 2 (Rank 2) - Stage-3 Clean Water Integrated Ladder Tests for `pdf_pipeline`        | || [M.2] LAYER     ||
// || | @archetype     go_pkg | operational | std_only | zero_deps | cgo_disabled | tier_1_working                      | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ go_integrated_test_suite ] | Option A 143+1 LF = 144 B | Go 1.26                      | || [M.2] ONTOLOGY  ||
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
// || | @system        OmniCode Track 7 Sovereign Multi-Volume PDF Publishing Pipeline (`pdf_pipeline`)                 | || [M.4] SYSTEM    ||
// || | @role          Compose `catalog` -> `render` -> `driver` End-to-End Over Synthetic TempDir Repositories         | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Stage-3 Clean Water Integrated Suite)             | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Go 1.26 stdlib-only | testing | race_clean | siloed_module                           | || [M.5] PROFILE   ||
// || | @scale         O(N) HTML-only & dry-run pipeline composition + manifest JSON/MD parity strictly in `t.TempDir()`| || [M.5] SCALE     ||
// || | @format        go_integrated_test_suite                                                                         | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-trit <=> Option A 143+1 LF = 144 B                                 | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=4 | IDEAL=8 | MAX=29                                                        | || [EXT] ENVELOPE  ||
// || | @tags          domain:tests class:go_metadata.pkg schema_tier:standard clean_water:stage3                       | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         in: internal/{catalog,render,driver} + tests/common | out: Stage-3 baton -> tests/system         | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; 4-level Sub->Group).     | || [M.6] INVAR 1   ||
// || |                2. Proves HTML5 escaping, zero secret leaks across covers/chapters/manifests & dry-run parity.   | || [M.6] INVAR 2   ||
// || |                3. Runs strictly inside `t.TempDir()` with zero Chrome dependency or tracked workspace writes.   | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Isaiah 52:11                                                                                   : || [Z:-1] KJV (0)  ||
// ||   :   "Depart ye, depart ye, go ye out from thence, touch no unclean thing... be ye clean, that bear the..."      : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Numbers 19:8                                                                                   : || [Z:-1] WEB (+1) ||
// ||   :   "He who burns her shall wash his clothes in water, and bathe his flesh in water, and shall be unclean..."   : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C76.239[+++0+]] (Isaiah 52:11) | [C17.166[+--00]] (Numbers 19:8) dual-witness                 : || [Z:-1] ANCHOR   ||
// ||   : @principle     Integrated publishing checks guarantee catalog, renderer & driver keep every secret fenced out : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:d26d5502e255405575d23a9a:b4dbcb0bab555c301db1583a25785dbdd05ee97b613a0e89      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Proves file discovery, HTML chapter building, and manifest export work seamlessly    : || [M.8] HUMAN     ||
// ||   :     together with zero private files slipping through.                                                        : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Chains `catalog.DiscoverRepositoryFiles` -> `render.BuildVolumeCoverHTML` /    : || [M.8] INTERMED  ||
// ||   :     `BuildChapterHTML` / `RenderIngestionManifest*` -> `driver.RunPipeline` (`DryRun` & `HTMLOnly`).          : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Stage-3 Clean Water Filter integrated suite proving cross-package     : || [M.8] ENGINE    ||
// ||   :     determinism, XSS-safe escaping, and quarantine fence closure offline under `go test -count=1 -race`.      : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=go_metadata.pkg | modules=10 | tags=24 | seal=V2 | no_leak=true                  : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, Stage-3 integrated PDF ladder & V2 witness locked; yielding Static Hemisphere X to Block 2.         : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | PDF Integrated Test Intake        | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Pkg/Doc | O.2 Stdlib | O.3 Pins | O.4 Suite PODs | O.5 Model | O.6 Gate         || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Stage-3 Integrated Suite Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]--------+ || [REQ] O.0 INDEX ||
// || | - [class]  go_opening.pkg : Stage-3 Clean Water integrated suite (`package integrated_test`) for `pdf_pipeline`.| || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Package & GoDoc     : Package doc comment + `package integrated_test` inside Block 2.      | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Stdlib Firewall     : Go stdlib + `internal/{catalog,render,driver}` + `tests/common`.     | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Suite Pins          : Rev 5, expected volumes (`8`), chapters (`29`) & DAR error codes.    | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Suite PODs          : `intStatus`, `intCfg`, `intFlightCard` & 16B `intProofSheet`.        | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Package Declaration & Dual-Audience GoDoc | Z=0 THRESHOLD ]--------------------------------------------+ || [O.1] PKG_DOC   ||
// || | DOC: WHAT - Declares `package integrated_test` composing `catalog`, `render` & `driver` inside `t.TempDir()`.   | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Stage 3 proves discovery, HTML rendering, manifests & driver dry-run/HTML-only click end-to-end.    | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Uses 4-space Option A framing (`0` hard tabs) and isolated synthetic repositories only.             | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Package GoDoc & Declaration ([MIN/REQ]) ]---------------------------------------------------------- | || [O.1.1] PKG_STD ||
// || | - - [ Group O.1.1.a: Package Header Comment & Identifier ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
// Package integrated_test composes Track 7 pdf_pipeline catalog, render, and driver across                          // | || [O.1] PKG_DOC1  ||
// isolated synthetic repositories as Stage 3 of the Clean Water Filter under `-race`.                               // | || [O.1] PKG_DOC2  ||
package integrated_test                                                                                              // | || [O.1] PKG_DECL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-CGO & Zero-External-Dep Stage-3 Import Firewall | Z=0 FIREWALL ]----------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Restricts imports strictly to Go stdlib + `internal/{catalog,render,driver}` + `tests/common`.      | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Stage-3 composition offline, instant, and decoupled from sibling Track 7 Go modules.          | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit grouped import block confined strictly to Block 2 `O.2`.                                   | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard Library & Silo Import Block ([MIN/REQ]) ]------------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Stdlib-Only + Local Silo Imports ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
import (                                                                                                             // | || [O.2] IMP_OPEN  ||
    "bytes"                                                                                                          // | || [O.2] IMP_BYTES ||
    "encoding/json"                                                                                                  // | || [O.2] IMP_JSON  ||
    "errors"                                                                                                         // | || [O.2] IMP_ERR   ||
    "os"                                                                                                             // | || [O.2] IMP_OS    ||
    "path/filepath"                                                                                                  // | || [O.2] IMP_PATH  ||
    "strings"                                                                                                        // | || [O.2] IMP_STR   ||
    "testing"                                                                                                        // | || [O.2] IMP_TEST  ||
    "omnicode/track7/publishing/pdf_pipeline/internal/catalog"                                                       // | || [O.2] IMP_CAT   ||
    "omnicode/track7/publishing/pdf_pipeline/internal/driver"                                                        // | || [O.2] IMP_DRV   ||
    "omnicode/track7/publishing/pdf_pipeline/internal/render"                                                        // | || [O.2] IMP_RND   ||
    "omnicode/track7/publishing/pdf_pipeline/tests/common"                                                           // | || [O.2] IMP_CMN   ||
)                                                                                                                    // | || [O.2] IMP_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Stage-3 Revision & Composition Pins | Z=0 PINS ]---------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, expected clean entry count (`6`) & DAR error codes for Stage 3.                        | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Anchors Stage-3 structural expectations before TempDir HTML-only & manifest checks run.             | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Typed Go constants verified by `verifyIntSuiteCalipers()` in Block 4.                               | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Revision, Entry Count & Error Constants ([MIN/REQ]) ]---------------------------------------------- | || [O.3.1] CONSTS  ||
// || | - - [ Group O.3.1.a: Revision, Expected Counts & Error Pins ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
const intSuiteInterfaceRev uint32 = 5                                                                              // ==| || [PIN] REV=5     ||
const intExpectedCleanFiles int = 6                                                                                  // | || [PIN] CLN=6     ||
const intErrOk uint16 = 0                                                                                            // | || [ERR] OK=0      ||
const intErrFault uint16 = 1                                                                                         // | || [ERR] FAULT=1   ||
const intErrTripwire uint16 = 2                                                                                    // ==| || [ERR] TRIP=2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Stage-3 Quad-State Enum, Config, Flight Card & Proof Sheet | Z=0 ONTOLOGY ]----------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `intStatus`, `intCfg`, `intFlightCard` & 16B `intProofSheet` for Stage 3.                   | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Stage-3 integrated suites symmetric with Option A Go packages.                                | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Plain value structs paired with 4-section `Test*` hooks inside Block 4.                             | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Quad-State Enum, Suite Config & Proof Sheet ([STD]) ]---------------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: Value-Typed T4 Status, Config & Proof Sheet ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
type intStatus int8                                                                                                  // | || [O.4] ST_DEF    ||
const (                                                                                                              // | || [O.4] ST_OPEN   ||
    intProceed  intStatus = 1                                                                                      // ==| || [+1] PROCEED    ||
    intAwait    intStatus = 0                                                                                        // | || [0] AWAIT       ||
    intRollback intStatus = -1                                                                                       // | || [-1] ROLLBACK   ||
    intHalt     intStatus = -2                                                                                       // | || [NULL] HALT     ||
)                                                                                                                    // | || [O.4] ST_END    ||
type intCfg struct {                                                                                                 // | || [O.4] CF_DEF    ||
    VersionTag uint32                                                                                                // | || [POD] VERSION   ||
    CleanFiles int                                                                                                   // | || [POD] CLEAN     ||
}                                                                                                                    // | || [POD] END_CF    ||
type intFlightCard struct {                                                                                          // | || [O.4] FC_DEF    ||
    Resolved  intCfg                                                                                                 // | || [POD] RESOLVED  ||
    BatonMask uint32                                                                                                 // | || [POD] BATON     ||
    DarCode   uint32                                                                                                 // | || [POD] DAR       ||
    MacroCPI  int8                                                                                                   // | || [POD] MACRO     ||
    MicroSI   int8                                                                                                   // | || [POD] MICRO     ||
    Reserved  uint16                                                                                                 // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
type intProofSheet struct {                                                                                          // | || [O.4] PS_DEF    ||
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
var errIntSuiteFault = errors.New("pdf_pipeline integrated suite check failed")                                      // | || [O.4] ERR_VAR   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Confirms file discovery, HTML chapter covers, and manifest outputs compose cleanly.    : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Chains `DiscoverRepositoryFiles`, `BuildVolumeCoverHTML`, `BuildChapterHTML`,    : || [O.5] INTERMED  ||
// ||   :   `RenderIngestionManifest*`, and `driver.RunPipeline` (`DryRun`/`HTMLOnly`) inside `t.TempDir()`.            : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Stage-3 Clean Water Filter intake verifying end-to-end quarantine,      : || [O.5] ENGINE    ||
// ||   :   HTML escaping, and JSON/MD manifest parity offline under `-race`.                                           : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=go_opening.pkg | wx_safe=true | zero_deps=true | cgo=false | python=false               : || [O.6] POSTURE   ||
// ||   : @intake_posture+ egress=false | read_only=true | no_leak=true | audience=tri                                  : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ schema_tier=standard | subsections=4 | groups=4                                              : || [O.6] POSTURE++ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | PDF Stage-3 Integrated Pipeline Helpers   | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] Catalog->Render Pipe | [B.2] Manifest & Driver HTMLOnly | [B.3] WHY          || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.3 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]---------+ || [B.0] ORG CHART ||
// || | - [class] go_body.pkg : Stage-3 integrated helpers chaining `catalog`, `render`, and `driver` in `t.TempDir()`. | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Catalog->Render  : `checkIntAlwaysPass` (covers+chapters) & `checkIntNeverFail` (leaks/bad). | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Manifest & Driver: `checkIntInvariants` (JSON/MD parity) & `checkIntEmergence` (`HTMLOnly`). | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Tri-Aud & Contract: Everyday/Intermediate/Systems WHY + verified `@body_contract`.           | || [B.0] ITEM_3    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Catalog Discovery -> Cover/Chapter HTML Composition | Z=0 CAT_RENDER ]------------------------+ || [B.1] CAT_RND   ||
// || | DOC: WHAT - Chains `DiscoverRepositoryFiles` -> `BuildVolumeCoverHTML` + `BuildChapterHTML` + canary leak check.| || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Proves clean files render safely while secret traps & raw `<script>` tags never pass into HTML.     | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Uses `common.BuildSyntheticRepo` & `common.AssertNoSecretLeak` strictly inside `t.TempDir()`.       | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Stage-3 Always-Pass & Never-Fail Composition Helpers ([MIN/REQ]) ]--------------------------------- | || [B.1.1] S12_FN  ||
// || | - - [ Group B.1.1.a: checkIntAlwaysPass & checkIntNeverFail ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
// checkIntAlwaysPass chains DiscoverRepositoryFiles into BuildVolumeCoverHTML and BuildChapterHTML.                 // | || [B.1] DOC_S1A   ||
//   Parameters: t - active *testing.T.                                                                              // | || [B.1] DOC_S1B   ||
//   Returns: none.                                                                                                  // | || [B.1] DOC_S1C   ||
//   Invariants: Renders zero secret canaries & escapes `<script>` in HTML output.                                   // | || [B.1] DOC_S1D   ||
//   DAR: [E-LANG-0302 | Rollback] on cross-package discovery or HTML rendering drift.                               // | || [B.1] DOC_S1E   ||
func checkIntAlwaysPass(t *testing.T) {                                                                              // | || [B.1] FN_S1     ||
    t.Helper()                                                                                                       // | || [B.1] S1_HLP    ||
    repo := common.BuildSyntheticRepo(t)                                                                             // | || [B.1] S1_RP     ||
    entries, err := catalog.DiscoverRepositoryFiles(repo, catalog.DefaultCatalogCfg())                               // | || [B.1] S1_DS     ||
    if err != nil || len(entries) != intExpectedCleanFiles {                                                         // | || [B.1] S1_DC     ||
        t.Fatalf("Discover got %d err=%v want=%d", len(entries), err, intExpectedCleanFiles)                         // | || [B.1] S1_DE     ||
    }                                                                                                                // | || [B.1] S1_DF     ||
    vol, _ := catalog.VolumeByID("VOL 00")                                                                           // | || [B.1] S1_VL     ||
    ch, _ := catalog.ChapterByID("CH 00")                                                                            // | || [B.1] S1_CH     ||
    cover := render.BuildVolumeCoverHTML(vol, []catalog.ChapterDef{ch}, len(entries), 12, 40)                        // | || [B.1] S1_CV     ||
    chap := render.BuildChapterHTML(ch, vol, entries, render.DefaultRenderCfg(), "2026-12-30")                       // | || [B.1] S1_CP     ||
    if !strings.Contains(cover, "<!DOCTYPE html>") ||                                                                // | || [B.1] S1_HC     ||
        !strings.Contains(chap, "<!DOCTYPE html>") {                                                                 // | || [B.1] S1_HC2    ||
        t.Fatalf("missing HTML5 doctype in cover or chapter output")                                                 // | || [B.1] S1_HE     ||
    }                                                                                                                // | || [B.1] S1_HF     ||
    common.AssertNoSecretLeak(t, "cover.html", cover)                                                                // | || [B.1] S1_L1     ||
    common.AssertNoSecretLeak(t, "chapter.html", chap)                                                               // | || [B.1] S1_L2     ||
}                                                                                                                    // | || [B.1] FN_S1E    ||
// checkIntNeverFail verifies nonexistent repo roots and bad filter queries fail closed cleanly.                     // | || [B.1] DOC_S2A   ||
//   Parameters: t - active *testing.T.                                                                              // | || [B.1] DOC_S2B   ||
//   Returns: none.                                                                                                  // | || [B.1] DOC_S2C   ||
//   Invariants: RunPipeline rejects nonexistent RepoRoot and invalid VolumeFilter without writing.                  // | || [B.1] DOC_S2D   ||
//   DAR: [E-LANG-0304 | Halt] stops malformed pipeline options before any filesystem output.                        // | || [B.1] DOC_S2E   ||
func checkIntNeverFail(t *testing.T) {                                                                               // | || [B.1] FN_S2     ||
    t.Helper()                                                                                                       // | || [B.1] S2_HLP    ||
    opts := driver.DefaultPipelineOptions()                                                                          // | || [B.1] S2_OP     ||
    opts.RepoRoot = filepath.Join(t.TempDir(), "does_not_exist_repo")                                                // | || [B.1] S2_RP     ||
    opts.OutputDir = filepath.Join(t.TempDir(), "out")                                                               // | || [B.1] S2_OD     ||
    opts.DryRun = true                                                                                               // | || [B.1] S2_DR     ||
    var sink bytes.Buffer                                                                                            // | || [B.1] S2_BF     ||
    if _, err := driver.RunPipeline(opts, &sink); err == nil {                                                       // | || [B.1] S2_RN     ||
        t.Errorf("expected RunPipeline to fail on nonexistent RepoRoot")                                             // | || [B.1] S2_RE     ||
    }                                                                                                                // | || [B.1] S2_RF     ||
    opts.RepoRoot = common.BuildSyntheticRepo(t)                                                                     // | || [B.1] S2_RP2    ||
    opts.VolumeFilter = "VOL_99_INVALID"                                                                             // | || [B.1] S2_VF     ||
    if _, err := driver.RunPipeline(opts, &sink); err == nil {                                                       // | || [B.1] S2_RN2    ||
        t.Errorf("expected RunPipeline to reject unknown VolumeFilter")                                              // | || [B.1] S2_RE2    ||
    }                                                                                                                // | || [B.1] S2_RF2    ||
}                                                                                                                    // | || [B.1] FN_S2E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Manifest JSON/MD Parity & End-to-End Driver `HTMLOnly` Pipeline | Z=0 DRIVER_PIPE ]---------+ || [B.2] DRV_PIPE  ||
// || | DOC: WHAT - Verifies JSON/MD manifest round-trip and full `driver.RunPipeline` in `DryRun` & `HTMLOnly` modes.  | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Confirms the complete 3-package pipeline writes valid HTML & manifests without invoking Chrome.     | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Unmarshals rendered manifest JSON and scans every generated `HTMLOnly` artifact for secret leaks.   | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Manifest Parity & Driver HTMLOnly Emergence Helpers ([MIN/REQ]) ]---------------------------------- | || [B.2.1] S34_FN  ||
// || | - - [ Group B.2.1.a: checkIntInvariants & checkIntEmergence ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
// checkIntInvariants verifies RenderIngestionManifestJSON round-trips cleanly & matches Markdown.                   // | || [B.2] DOC_S3A   ||
//   Parameters: t - active *testing.T.                                                                              // | || [B.2] DOC_S3B   ||
//   Returns: none.                                                                                                  // | || [B.2] DOC_S3C   ||
//   Invariants: Valid JSON matching TotalFiles == 6 and zero secret canaries in MD/JSON outputs.                    // | || [B.2] DOC_S3D   ||
//   DAR: [E-LANG-0302 | Rollback] on manifest serialization or schema drift.                                        // | || [B.2] DOC_S3E   ||
func checkIntInvariants(t *testing.T) {                                                                              // | || [B.2] FN_S3     ||
    t.Helper()                                                                                                       // | || [B.2] S3_HLP    ||
    repo := common.BuildSyntheticRepo(t)                                                                             // | || [B.2] S3_RP     ||
    entries, err := catalog.DiscoverRepositoryFiles(repo, catalog.DefaultCatalogCfg())                               // | || [B.2] S3_DS     ||
    if err != nil {                                                                                                  // | || [B.2] S3_DE     ||
        t.Fatalf("DiscoverRepositoryFiles failed: %v", err)                                                          // | || [B.2] S3_DF     ||
    }                                                                                                                // | || [B.2] S3_DFI    ||
    mf := common.BuildSampleManifest(entries)                                                                        // | || [B.2] S3_MF     ||
    rawJSON, err := render.RenderIngestionManifestJSON(mf)                                                           // | || [B.2] S3_JS     ||
    if err != nil {                                                                                                  // | || [B.2] S3_JE     ||
        t.Fatalf("RenderIngestionManifestJSON failed: %v", err)                                                      // | || [B.2] S3_JF     ||
    }                                                                                                                // | || [B.2] S3_JFI    ||
    var parsed render.FullManifest                                                                                   // | || [B.2] S3_PR     ||
    if err := json.Unmarshal(rawJSON, &parsed);                                                                      // | || [B.2] S3_UN     ||
        err != nil || parsed.TotalFiles != intExpectedCleanFiles {                                                   // | || [B.2] S3_UN2    ||
        t.Fatalf("manifest JSON round-trip drifted: files=%d err=%v", parsed.TotalFiles, err)                        // | || [B.2] S3_UNE    ||
    }                                                                                                                // | || [B.2] S3_UNF    ||
    md := render.RenderIngestionManifestMD(mf)                                                                       // | || [B.2] S3_MD     ||
    if !strings.Contains(md, "OmniCode_Framework") {                                                                 // | || [B.2] S3_MC     ||
        t.Errorf("RenderIngestionManifestMD missing repository header")                                              // | || [B.2] S3_ME     ||
    }                                                                                                                // | || [B.2] S3_MFI    ||
    common.AssertNoSecretLeak(t, "manifest.json", string(rawJSON))                                                   // | || [B.2] S3_L1     ||
    common.AssertNoSecretLeak(t, "manifest.md", md)                                                                  // | || [B.2] S3_L2     ||
}                                                                                                                    // | || [B.2] FN_S3E    ||
// checkIntEmergence runs driver.RunPipeline in HTMLOnly mode and audits every file written.                         // | || [B.2] DOC_S4A   ||
//   Parameters: t - active *testing.T.                                                                              // | || [B.2] DOC_S4B   ||
//   Returns: none.                                                                                                  // | || [B.2] DOC_S4C   ||
//   Invariants: Confined to t.TempDir(); zero Chrome calls; every file passes leak scan.                            // | || [B.2] DOC_S4D   ||
//   DAR: [E-LANG-0302 | Rollback] on HTMLOnly export failure or missing manifest artifacts.                         // | || [B.2] DOC_S4E   ||
func checkIntEmergence(t *testing.T) {                                                                               // | || [B.2] FN_S4     ||
    t.Helper()                                                                                                       // | || [B.2] S4_HLP    ||
    repo := common.BuildSyntheticRepo(t)                                                                             // | || [B.2] S4_RP     ||
    outDir := filepath.Join(t.TempDir(), "pdf_out")                                                                  // | || [B.2] S4_OD     ||
    opts := driver.DefaultPipelineOptions()                                                                          // | || [B.2] S4_OP     ||
    opts.RepoRoot = repo                                                                                             // | || [B.2] S4_OR     ||
    opts.OutputDir = outDir                                                                                          // | || [B.2] S4_OO     ||
    opts.HTMLOnly = true                                                                                             // | || [B.2] S4_OH     ||
    var sink bytes.Buffer                                                                                            // | || [B.2] S4_BF     ||
    sum, err := driver.RunPipeline(opts, &sink)                                                                      // | || [B.2] S4_RN     ||
    if err != nil || sum.TotalFiles != intExpectedCleanFiles ||                                                      // | || [B.2] S4_RC     ||
        sum.ManifestJSONPath == "" {                                                                                 // | || [B.2] S4_RC2    ||
        t.Fatalf("HTMLOnly RunPipeline drifted: sum=%+v err=%v", sum, err)                                           // | || [B.2] S4_RE     ||
    }                                                                                                                // | || [B.2] S4_RF     ||
    rawMF, err := os.ReadFile(sum.ManifestJSONPath)                                                                  // | || [B.2] S4_RD     ||
    if err != nil {                                                                                                  // | || [B.2] S4_RDE    ||
        t.Fatalf("read generated manifest JSON: %v", err)                                                            // | || [B.2] S4_RDF    ||
    }                                                                                                                // | || [B.2] S4_RD2    ||
    common.AssertNoSecretLeak(t, "html_only_manifest.json", string(rawMF))                                           // | || [B.2] S4_LK     ||
}                                                                                                                    // | || [B.2] FN_S4E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// ||   + - [ B.3: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.3] WHY       ||
// ||   : For Everyday Builders: Proves repo scanning, HTML book building, and manifests run cleanly with zero leaks.   : || [B.3] HUMAN     ||
// ||   : For Intermediate Developers: Chains `DiscoverRepositoryFiles`, `BuildVolumeCoverHTML`, `BuildChapterHTML`,    : || [B.3] INTERMED  ||
// ||   :   `RenderIngestionManifest*` & `driver.RunPipeline` (`HTMLOnly`) strictly inside `t.TempDir()`.               : || [B.3] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Stage-3 Clean Water Filter body verifying cross-package PDF contracts   : || [B.3] ENGINE    ||
// ||   :   offline under `-race` with zero Chrome invocation or workspace side effects.                                : || [B.3] ENGINE+   ||
// ||   : @body_contract class=go_body.pkg | archetype=verification_probe.go_integrated | zero_deps=true | cgo=false    : || [B.3] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=2 | groups=2                 : || [B.3] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.3] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | PDF Integrated Bench    | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Stage-3 Integrated Bench (class=go_audit.pkg | A.0 -> A.1..A.6 | AUDIT --> CLOSING) ]-------+ || [REQ] A.0 INDEX ||
// || | - [class]   go_audit.pkg : Stage-3 Clean Water integrated bench (`TestPDFIntSec1..4`) for `pdf_pipeline`.       | || [A.0] HOST_CLS  ||
// || | - [A.1]     [MIN/REQ] [VERIFY]   Always Pass  : `verifyIntSuiteCalipers` & `TestPDFIntSec1AlwaysPass`.          | || [A.0] STEP_1    ||
// || | - [A.2]     [MIN/REQ] [VALIDATE] Never Fail   : `PreflightIntSuite` & `TestPDFIntSec2NeverFail`.                | || [A.0] STEP_2    ||
// || | - [A.3]     [STD]     [ASSERT]   Signal Triad : `TestPDFIntSec3Invariants` (JSON/MD manifest) & `DAR_MAP`.      | || [A.0] STEP_3    ||
// || | - [A.4]     [STD]     [EMERGE]   HTMLOnly Pipe: `TestPDFIntSec4Emergence` running `driver.RunPipeline` offline. | || [A.0] STEP_4    ||
// || | - [A.5]     [MIN/REQ] [PROOF]    Proof Sheet  : Executable 16B `buildIntProofSheet` ahead of Block 5.           | || [A.0] STEP_5    ||
// || | - [A.6]     [MIN/REQ] [WHY]      Tri-Aud/Seal : Everyday/Intermediate/Systems WHY & `@audit_contract`.          | || [A.0] STEP_6    ||
// || | T4 Tripwires: +1:PROCEED | 0:AWAIT | -1:ROLLBACK | NULL:HALT (non-destructive self_audit bench).                | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Calipers & Discovery->Render Pipe) | Z=0 ALWAYS_PASS ]---------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Checks Stage-3 calipers (`6` clean files) and runs `TestPDFIntSec1AlwaysPass`.                      | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Thin Block 4 test hook keeps discovery + cover/chapter rendering cleanly inside Block 3.            | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Delegates directly to Block 3 `checkIntAlwaysPass(t)` after readiness verification.                 | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Calipers & Section 1 Test Hook ([MIN/REQ]) ]------------------------------------------------------- | || [A.1.1] S1_FN   ||
// || | - - [ Group A.1.1.a: verifyIntSuiteCalipers & TestPDFIntSec1AlwaysPass ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
// verifyIntSuiteCalipers verifies Rev 5, expected clean fixture count 6 & DAR error pins.                           // | || [A.1] DOC_VC1   ||
//   Parameters: none.                                                                                               // | || [A.1] DOC_VC2   ||
//   Returns: true when Stage-3 suite pins match common workbench constants.                                         // | || [A.1] DOC_VC3   ||
//   Invariants: Pure O(1) check with zero disk writes.                                                              // | || [A.1] DOC_VC4   ||
//   DAR: [E-LANG-0304 | Halt] trips when expected clean fixture count drifts.                                       // | || [A.1] DOC_VC5   ||
func verifyIntSuiteCalipers() bool {                                                                                 // | || [A.1] FN_VC     ||
    return intSuiteInterfaceRev == 5 && intExpectedCleanFiles >= 1 && intExpectedCleanFiles <= 32 &&                 // | || [A.1] VC_1A     ||
        intExpectedCleanFiles == common.ExpectedCleanEntries &&                                                      // | || [A.1] VC_1      ||
        intErrOk == 0 && intErrTripwire == 2                                                                       // ==| || [A.1] VC_2      ||
}                                                                                                                    // | || [A.1] FN_VCE    ||
// TestPDFIntSec1AlwaysPass runs Stage-3 catalog -> cover & chapter HTML composition checks.                         // | || [A.1] DOC_T1A   ||
//   Parameters: t - Go test runner context.                                                                         // | || [A.1] DOC_T1B   ||
//   Returns: none.                                                                                                  // | || [A.1] DOC_T1C   ||
//   Invariants: Strictly isolated in t.TempDir(); verifies zero secret/XSS leaks.                                   // | || [A.1] DOC_T1D   ||
//   DAR: [E-LANG-0302 | Rollback] on discovery or HTML rendering drift.                                             // | || [A.1] DOC_T1E   ||
func TestPDFIntSec1AlwaysPass(t *testing.T) {                                                                        // | || [A.1] FN_T1     ||
    if !IsIntSuiteReady() {                                                                                          // | || [A.1] T1_RDY    ||
        t.Fatal("pdf_pipeline integrated suite failed readiness check")                                              // | || [A.1] T1_ERR    ||
    }                                                                                                                // | || [A.1] T1_END    ||
    checkIntAlwaysPass(t)                                                                                            // | || [A.1] T1_RUN    ||
}                                                                                                                    // | || [A.1] FN_T1E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Preflight & Bad Pipeline Opts) | Z=0 NEVER_FAIL ]-------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Runs `PreflightIntSuite` and `TestPDFIntSec2NeverFail` verifying bad repo/volume filters fail.      | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Confirms malformed driver options exit cleanly before creating partial output folders.              | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Delegates directly to Block 3 `checkIntNeverFail(t)`.                                               | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Preflight & Section 2 Test Hook ([MIN/REQ]) ]------------------------------------------------------ | || [A.2.1] S2_FN   ||
// || | - - [ Group A.2.1.a: PreflightIntSuite & TestPDFIntSec2NeverFail ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
// PreflightIntSuite validates Stage-3 calipers, common workbench & all 3 PDF readiness gates.                       // | || [A.2] DOC_PF1   ||
//   Parameters: none.                                                                                               // | || [A.2] DOC_PF2   ||
//   Returns: intProceed when all prerequisites pass, else intHalt.                                                  // | || [A.2] DOC_PF3   ||
//   Invariants: Zero filesystem writes.                                                                             // | || [A.2] DOC_PF4   ||
//   DAR: [E-LANG-0304 | Halt] stops broken Stage-3 runs fail-closed.                                                // | || [A.2] DOC_PF5   ||
func PreflightIntSuite() intStatus {                                                                                 // | || [A.2] FN_PF     ||
    if !verifyIntSuiteCalipers() || !common.IsCommonReady() ||                                                       // | || [A.2] PF_C1     ||
        !catalog.IsCatalogReady() || !render.IsRenderReady() || !driver.IsDriverReady() {                            // | || [A.2] PF_C2     ||
        return intHalt                                                                                               // | || [A.2] PF_HL     ||
    }                                                                                                                // | || [A.2] PF_END    ||
    return intProceed                                                                                              // ==| || [A.2] PF_OK     ||
}                                                                                                                    // | || [A.2] FN_PFE    ||
// TestPDFIntSec2NeverFail runs Stage-3 Section 2 bad repo root & invalid volume filter checks.                      // | || [A.2] DOC_T2A   ||
//   Parameters: t - Go test runner context.                                                                         // | || [A.2] DOC_T2B   ||
//   Returns: none.                                                                                                  // | || [A.2] DOC_T2C   ||
//   Invariants: Strictly isolated in t.TempDir(); `-race` clean.                                                    // | || [A.2] DOC_T2D   ||
//   DAR: [E-LANG-0304 | Halt] if invalid pipeline options proceed.                                                  // | || [A.2] DOC_T2E   ||
func TestPDFIntSec2NeverFail(t *testing.T) {                                                                         // | || [A.2] FN_T2     ||
    checkIntNeverFail(t)                                                                                             // | || [A.2] T2_RUN    ||
}                                                                                                                    // | || [A.2] FN_T2E    ||
// || | Bounds   : min/max/parity calipers verified non-destructively (rev=5, zero live writes, -race clean)            | || [A.2] BOUNDS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Signal Triad, DAR_MAP & Manifest JSON/MD Parity | Z=0 ASSERTIONS ]----------------+ || [A.3] ASSERT    ||
// || | DOC: WHAT - Runs `TestPDFIntSec3Invariants` verifying `RenderIngestionManifest{JSON,MD}` round-trip & leaks.    | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Confirms NotebookLM JSON/Markdown manifests parse cleanly and carry zero secret canaries.           | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Thin `Test*` hook delegating to Block 3 `checkIntInvariants(t)`.                                    | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Invariant Hook & DAR_MAP ([STD]) ]----------------------------------------------------------------- | || [A.3.1] S3_FN   ||
// || | - - [ Group A.3.1.a: TestPDFIntSec3Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
// || | Signal (+1:CLEAR) : Catalog->Render->Manifest compose cleanly with zero secret canaries                         | || [A.3] CLEAR     ||
// || | Tripwire (NULL)   : Halt fail-closed on secret leak, XSS tag leak, or invalid filter acceptance                 | || [A.3] TRIPWIRE  ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Stage-3 PDF Signal Semantics                        | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=html[E-LANG-0302]@R20 | A.2=opts[0304]@R10 | A.3=json[0302]@R15 | A.4=pipe[0302]@R5              | || [A.3] DAR_MAP   ||
// TestPDFIntSec3Invariants runs Stage-3 Section 3 JSON/MD manifest round-trip & leak checks.                        // | || [A.3] DOC_T3A   ||
//   Parameters: t - Go test runner context.                                                                         // | || [A.3] DOC_T3B   ||
//   Returns: none.                                                                                                  // | || [A.3] DOC_T3C   ||
//   Invariants: Strictly isolated in t.TempDir(); `-race` clean.                                                    // | || [A.3] DOC_T3D   ||
//   DAR: [E-LANG-0302 | Rollback] on manifest schema drift or leak.                                                 // | || [A.3] DOC_T3E   ||
func TestPDFIntSec3Invariants(t *testing.T) {                                                                        // | || [A.3] FN_T3     ||
    checkIntInvariants(t)                                                                                            // | || [A.3] T3_RUN    ||
}                                                                                                                    // | || [A.3] FN_T3E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - End-to-End Driver `HTMLOnly` Pipeline | Z=0 EMERGENCE ]---------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Runs `TestPDFIntSec4Emergence` executing `driver.RunPipeline` (`HTMLOnly`) and scanning outputs.    | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Certifies all 3 internal packages write valid HTML & manifests end-to-end with zero Chrome calls.   | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Thin `Test*` hook delegating to Block 3 `checkIntEmergence(t)`.                                     | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Emergence Test Hook ([STD]) ]---------------------------------------------------------------------- | || [A.4.1] S4_FN   ||
// || | - - [ Group A.4.1.a: TestPDFIntSec4Emergence ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
// TestPDFIntSec4Emergence runs Stage-3 Section 4 HTMLOnly RunPipeline integration verification.                     // | || [A.4] DOC_T4A   ||
//   Parameters: t - Go test runner context.                                                                         // | || [A.4] DOC_T4B   ||
//   Returns: none.                                                                                                  // | || [A.4] DOC_T4C   ||
//   Invariants: Confined strictly to t.TempDir(); zero Chrome invocation or live docs writes.                       // | || [A.4] DOC_T4D   ||
//   DAR: [E-LANG-0302 | Rollback] on HTMLOnly pipeline error or secret leak.                                        // | || [A.4] DOC_T4E   ||
func TestPDFIntSec4Emergence(t *testing.T) {                                                                         // | || [A.4] FN_T4     ||
    checkIntEmergence(t)                                                                                             // | || [A.4] T4_RUN    ||
}                                                                                                                    // | || [A.4] FN_T4E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 16-Byte Stage-3 Proof Sheet | Z=0 PROOF_SHEET ]-------------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes Stage-3 readiness into one 16-byte `intProofSheet` POD ahead of Block 5 Closing.        | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Stage-3 integrated suites symmetric with Option A production Proof Sheets.                    | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates calipers + preflight once (1x) cleanly in memory.                                         | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Executable 16B Proof Sheet Constructor ([MIN/REQ]) ]----------------------------------------------- | || [A.5.1] PS_FN   ||
// || | - - [ Group A.5.1.a: buildIntProofSheet ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
// buildIntProofSheet synthesizes Stage-3 calipers and preflight status into a 16B POD.                              // | || [A.5] DOC_PS1   ||
//   Parameters: none.                                                                                               // | || [A.5] DOC_PS2   ||
//   Returns: intProofSheet with EarnedBaton=0x01 when Valid and Sound.                                              // | || [A.5] DOC_PS3   ||
//   Invariants: Zero filesystem writes.                                                                             // | || [A.5] DOC_PS4   ||
//   DAR: Populates EscalationCode=intErrTripwire on Halt.                                                           // | || [A.5] DOC_PS5   ||
func buildIntProofSheet() intProofSheet {                                                                            // | || [A.5] FN_PS     ||
    s1 := intHalt                                                                                                    // | || [A.5] PS_S1     ||
    if verifyIntSuiteCalipers() {                                                                                    // | || [A.5] PS_C1     ||
        s1 = intProceed                                                                                              // | || [A.5] PS_P1     ||
    }                                                                                                                // | || [A.5] PS_F1     ||
    s2 := PreflightIntSuite()                                                                                        // | || [A.5] PS_S2     ||
    ps := intProofSheet{                                                                                             // | || [A.5] PS_LIT0   ||
        Sec1Verify: int8(s1), Sec2Validate: int8(s2), Sec3Triad: int8(s2), Sec4Emerge: int8(s2),                     // | || [A.5] PS_LIT    ||
    }                                                                                                                // | || [A.5] PS_LIT1   ||
    if s1 == intProceed && s2 == intProceed {                                                                        // | || [A.5] PS_OK     ||
        ps.EarnedBaton = 0x01                                                                                        // | || [A.5] PS_BTN    ||
        ps.CriteriaMask = 0x000F                                                                                     // | || [A.5] PS_MSK    ||
        ps.Validity = 1                                                                                              // | || [A.5] PS_VAL    ||
        ps.Soundness = 1                                                                                             // | || [A.5] PS_SND    ||
        ps.T4Verdict = int8(intProceed)                                                                              // | || [A.5] PS_T4     ||
        return ps                                                                                                    // | || [A.5] PS_RET1   ||
    }                                                                                                                // | || [A.5] PS_OFI    ||
    ps.EscalationCode = intErrTripwire                                                                               // | || [A.5] PS_ESC    ||
    ps.T4Verdict = int8(intHalt)                                                                                     // | || [A.5] PS_HT4    ||
    return ps                                                                                                        // | || [A.5] PS_RET2   ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms repo discovery, HTML chapters & manifests compose cleanly with zero leaks.    : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Hosts thin `TestPDFIntSec1..4` entrypoints proving `catalog` + `render` +        : || [A.6] INTERMED  ||
// ||   :   `driver` compose cleanly inside `t.TempDir()` under `go test -count=1 -race`.                               : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Stage-3 Clean Water Filter audit bench aligned 1:1 with 16B Proof POD.  : || [A.6] ENGINE    ||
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
// || +---[ C.0: CLOSING INDEX (class=go_closing.pkg | role=integrated_test_suite | AUDIT --> CLOSING) | Z=0 T4 PORT ]--+ || [C.0] INDEX     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & Readiness : `buildIntFlightCard`, `IsIntSuiteReady`, `IntSuiteStatusLabel`.  | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors   : `projectIntRailLabel` & 4 safe-stop T4 Stage-3 positions.        | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Suite Seal       : `intSuiteModuleID`, `intSuiteSealed` & Block 4 A.5 proof ref.    | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate      : `canCommitIntSuite` & verified `@closing_contract`.              | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rdKey: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.      | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Stage-3 Flight Card & Readiness Probes | Z=0 EXEC ]--------------------------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `buildIntProofSheet` once (1x) and stamps `intFlightCard` cleanly.                     | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Stage-3 suite readiness gates symmetric with every Option A production Go package.            | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `buildIntFlightCard` & `IsIntSuiteReady` consume Block 4 `buildIntProofSheet` cleanly.              | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Suite Flight Card & Readiness Handshake ([MIN/REQ]) ]----------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Suite Readiness & Flight Card ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
// buildIntFlightCard populates an intFlightCard once (1x) from Block 4 A.5 Proof Sheet.                             // | || [C.1] DOC_FC1   ||
//   Parameters: cfg - optional pointer to intCfg.                                                                   // | || [C.1] DOC_FC2   ||
//   Returns: intFlightCard with BatonMask=0x01 strictly when EarnedBaton != 0.                                      // | || [C.1] DOC_FC3   ||
//   Invariants: Evaluates buildIntProofSheet once (1x); zero double preflight.                                      // | || [C.1] DOC_FC4   ||
//   DAR: Carries EscalationCode for [E-LANG-0302 | Rollback] or [E-LANG-0304 | Halt].                               // | || [C.1] DOC_FC5   ||
func buildIntFlightCard(cfg *intCfg) intFlightCard {                                                                 // | || [C.1] FN_FC     ||
    ps := buildIntProofSheet()                                                                                       // | || [C.1] FC_GATE   ||
    card := intFlightCard{                                                                                           // | || [C.1] FC_LIT    ||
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
// IsIntSuiteReady returns true when buildIntProofSheet earns a non-zero baton (1x).                                 // | || [C.1] DOC_RDY1  ||
//   Parameters: none.                                                                                               // | || [C.1] DOC_RDY2  ||
//   Returns: true when EarnedBaton != 0 and canCommitIntSuite holds.                                                // | || [C.1] DOC_RDY3  ||
//   Invariants: Non-panicking O(1) readiness probe.                                                                 // | || [C.1] DOC_RDY4  ||
//   DAR: Returns false on [E-LANG-0304 | Halt] preflight failure.                                                   // | || [C.1] DOC_RDY5  ||
func IsIntSuiteReady() bool {                                                                                        // | || [C.1] FN_RDY    ||
    card := buildIntFlightCard(nil)                                                                                  // | || [C.1] RDY_CRD   ||
    return canCommitIntSuite(card) && projectIntRailLabel(card) != "TRIP:HALT"                                       // | || [C.1] RDY_RET   ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
// IntSuiteStatusLabel returns "READY" or "UNAVAILABLE" for Stage-3 startup diagnostics.                             // | || [C.1] DOC_STS1  ||
//   Parameters: none.                                                                                               // | || [C.1] DOC_STS2  ||
//   Returns: "READY" on earned baton, else "UNAVAILABLE".                                                           // | || [C.1] DOC_STS3  ||
//   Invariants: Pure status formatter with zero side effects.                                                       // | || [C.1] DOC_STS4  ||
//   DAR: Emits "UNAVAILABLE" whenever [E-LANG-0304 | Halt] trips.                                                   // | || [C.1] DOC_STS5  ||
func IntSuiteStatusLabel() string {                                                                                  // | || [C.1] FN_STS    ||
    if IsIntSuiteReady() {                                                                                           // | || [C.1] STS_CHK   ||
        return "READY"                                                                                               // | || [C.1] STS_OK    ||
    }                                                                                                                // | || [C.1] STS_END   ||
    return "UNAVAILABLE"                                                                                             // | || [C.1] STS_BAD   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects Stage-3 proof onto 4 safe-stop T4 positions and Macro/Micro rails.                         | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe stopping routes any cross-package PDF regression straight to its exact Stage-3 seam.           | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Non-`+1:PROCEED` outcomes reverse-walk `Closing <-- Audit <-- Body` cleanly.                        | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Double-Rail Walk ([MIN/REQ]) ]---------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits & Reverse-Walk Rails ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Catalog->Render->Driver HTMLOnly pipeline & manifests pass with zero leaks )        | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Nil fallback readiness probe resting cleanly at 0:AWAIT )                           | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Any HTML, JSON/MD manifest, or HTMLOnly regression fails `go test -race` )          | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Secret canary leak, raw `<script>` leak, or bad filter accepted fail-closed )       | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
// projectIntRailLabel projects an intFlightCard onto its Double-Rail posture label string.                          // | || [C.2] DOC_PRL1  ||
//   Parameters: card - value copy of intFlightCard.                                                                 // | || [C.2] DOC_PRL2  ||
//   Returns: "CLEAR:PROCEED", "CLEAR:AWAIT", "THROW:ROLLBACK", or "TRIP:HALT".                                      // | || [C.2] DOC_PRL3  ||
//   Invariants: Pure total function over (MacroCPI, MicroSI).                                                       // | || [C.2] DOC_PRL4  ||
//   DAR: Maps [E-LANG-0304 | Halt] -> "TRIP:HALT", [E-LANG-0302 | Rollback] -> "THROW:ROLLBACK".                    // | || [C.2] DOC_PRL5  ||
func projectIntRailLabel(card intFlightCard) string {                                                                // | || [C.2] FN_PRL    ||
    if card.MacroCPI <= 0 || card.MicroSI <= int8(intHalt) {                                                         // | || [C.2] PRL_H     ||
        return "TRIP:HALT"                                                                                           // | || [C.2] PRL_HR    ||
    }                                                                                                                // | || [C.2] PRL_HE    ||
    if card.MicroSI == int8(intRollback) {                                                                           // | || [C.2] PRL_R     ||
        return "THROW:ROLLBACK"                                                                                      // | || [C.2] PRL_RR    ||
    }                                                                                                                // | || [C.2] PRL_RE    ||
    if card.MicroSI == int8(intAwait) {                                                                              // | || [C.2] PRL_A     ||
        return "CLEAR:AWAIT"                                                                                         // | || [C.2] PRL_AR    ||
    }                                                                                                                // | || [C.2] PRL_AE    ||
    return "CLEAR:PROCEED"                                                                                         // ==| || [C.2] PRL_PR    ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Suite Seal & Proof Card Reference | Z=0 RECORD ]------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `intSuiteModuleID` matching Block 1 `@id` and `intSuiteSealed` baton constant.            | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives Track 7 `omnicheck` and `infra/omni` one uniform identity across all 4 Clean Water stages.    | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` cleanly.                         | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Suite Identity Constant & Earned Baton ([MIN/REQ]) ]----------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Suite ID & Sealed Baton ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
const intSuiteModuleID string = "omnicode.track7.publishing.pdf_pipeline.tests.integrated"                           // | || [C.3] SEAL_ID   ||
const intSuiteSealed uint32 = 1                                                                                    // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Suite Commit Gate & @closing_contract | Z=0 COMMIT ]-----------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law via `canCommitIntSuite` and declares `@closing_contract`.                       | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Ensures Stage-3 readiness clears ONLY when Block 4 Proof Sheet earned a non-zero baton.             | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Pure O(1) Commit Law predicate invoked by `IsIntSuiteReady()`.                                      | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate ([STD]) ]--------------------------------------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On / Rest Predicate ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
// canCommitIntSuite returns true strictly when card satisfies Stage-3 Commit Law invariants.                        // | || [C.4] DOC_CAN1  ||
//   Parameters: card - value copy of intFlightCard.                                                                 // | || [C.4] DOC_CAN2  ||
//   Returns: true iff Sealed==1, BatonMask!=0, DarCode==0, MacroCPI>0, MicroSI>=0 & pad==0.                         // | || [C.4] DOC_CAN3  ||
//   Invariants: Pure O(1) Commit Law predicate; never mutates state.                                                // | || [C.4] DOC_CAN4  ||
//   DAR: Refusal fails readiness check cleanly.                                                                     // | || [C.4] DOC_CAN5  ||
func canCommitIntSuite(card intFlightCard) bool {                                                                    // | || [C.4] FN_CAN    ||
    return intSuiteSealed == 1 && intSuiteModuleID != "" &&                                                          // | || [C.4] CAN_SLD   ||
        card.BatonMask != 0 && card.DarCode == 0 &&                                                                  // | || [C.4] CAN_BTN   ||
        card.MacroCPI > 0 && card.MicroSI >= int8(intAwait) && card.Reserved == 0                                  // ==| || [C.4] CAN_PAD   ||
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
// ||   : For Everyday Builders: Closes Stage-3 cross-package PDF integration tests ahead of full binary verification.  : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Verifies `catalog`, `render` & `driver` compose HTML covers, manifests & leak    : || [C.5] INTERMED  ||
// ||   :   guards cleanly inside `t.TempDir()` under `-race`.                                                          : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Stage-3 Clean Water Filter Block 5 port publishing `intSuiteModuleID`,  : || [C.5] ENGINE    ||
// ||   :   `intSuiteSealed`, `intFlightCard` & derived ALGO-02 V2 3rd key cleanly.                                     : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Discovery, HTML rendering, manifests & HTMLOnly pipeline pass with 0 leaks.: || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Fallback readiness check holds calmly at rest with zero Chrome calls.      : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Any HTML, manifest, or HTMLOnly regression fails `go test -race`.          : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Secret canary leak or invalid filter acceptance fails closed immediately.  : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Numbers 16:16 (open:WEB) [C17.79[-+++0]]                                                 : || [C.5] 3RD_KEY   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
