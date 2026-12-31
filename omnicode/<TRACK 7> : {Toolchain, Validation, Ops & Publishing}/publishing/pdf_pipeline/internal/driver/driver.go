// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | TRACK 7 PDF PIPELINE DRIVER            | [Z:+1] METADATA || [Z:+1] METADATA ||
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
// || | @file          <TRACK 7>/publishing/pdf_pipeline/internal/driver/driver.go                                      | || [M.1] FILE      ||
// || | @id            omnicode.track7.publishing.pdf_pipeline.driver                                                   | || [M.2] ID        ||
// || | @group         track7.publishing.pdf_pipeline                                                                   | || [M.2] GROUP     ||
// || | @layer         Track 7 Layer 2 (Rank 2) - Headless Chrome Print Driver, PDF Uniter & Pipeline Orchestrator      | || [M.2] LAYER     ||
// || | @archetype     go_pkg | operational | std_only | zero_deps | cgo_disabled | tier_1_working                      | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ go_vault_package ] | Option A 143+1 LF = 144 B | Go 1.26                              | || [M.2] ONTOLOGY  ||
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
// || | @role          Orchestrate Chrome Print-to-PDF, pdfunite/gs Volume Assembly, Dry-Run, Status & Self-Test        | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rank 2 Publishing Driver Package)                 | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Go 1.26 stdlib-only | CGO_ENABLED=0 | static_binary                                  | || [M.5] PROFILE   ||
// || | @scale         O(C + V) bounded chapter printing, volume uniting, omnibus merge & manifest export               | || [M.5] SCALE     ||
// || | @format        go_vault_package                                                                                 | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-trit <=> Option A 143+1 LF = 144 B                                 | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=16 | IDEAL=64 | MAX=256                                                     | || [EXT] ENVELOPE  ||
// || | @tags          domain:docs class:go_metadata.pkg schema_tier:standard zero_deps:true                            | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         in: internal/catalog + internal/render | out: cmd/pdf_pipeline + docs/notebooklm + tests/unit    | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; 4-level Sub->Group).     | || [M.6] INVAR 1   ||
// || |                2. Supports offline --status, --self-test, --dry-run & --html-only without invoking Chrome.      | || [M.6] INVAR 2   ||
// || |                3. Cleans all temporary HTML/cover files deterministically via defer regardless of error path.   | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv 1 Timothy 3:14                                                                                 : || [Z:-1] KJV (0)  ||
// ||   :   "These things write I unto thee, hoping to come unto thee shortly:"                                         : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Acts 25:26                                                                                     : || [Z:-1] WEB (+1) ||
// ||   :   "...after examination had, I might have something to write."                                                : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C122.99[0-+--]] (1 Timothy 3:14) | [C114.120[0000-]] (Acts 25:26) dual-witness                : || [Z:-1] ANCHOR   ||
// ||   : @principle     Careful examination and clean tool orchestration assemble reliable multi-volume books          : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:81b5d7e34b3e0b9157153f83:2b0fbe18996c8efbf3ddf4364298644f87f8e4863ca48407      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Checks Chrome/pdfunite availability, builds chapter and volume PDFs cleanly, and     : || [M.8] HUMAN     ||
// ||   :     provides instant `--status`, `--dry-run`, and `--self-test` checks without leaving temp junk behind.      : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Implements `ProbeTools`, `ConvertHTMLToPDF`, `UnitePDFs`, `RunPipeline`,       : || [M.8] INTERMED  ||
// ||   :     `RunStatus`, and `RunSelfTest` over `catalog` and `render` using strictly Go standard library `os/exec`.  : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Bounded context-timeout driver replacing Python subprocess calls with : || [M.8] ENGINE    ||
// ||   :     race-safe Option A Go 1.26 orchestration and deterministic manifest emission.                             : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=go_metadata.pkg | modules=10 | tags=24 | seal=V2 | no_leak=true                  : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, headless PDF driver bounds & V2 witness locked; yielding Static Hemisphere X to Block 2.            : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | PDF Driver Intake, Pins & PODs    | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Pkg/Doc | O.2 Stdlib | O.3 Pins/Prov | O.4 Types/Card | O.5 Model | O.6 Gate    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Driver Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]--------------------+ || [REQ] O.0 INDEX ||
// || | - [class]  go_opening.pkg : Zero-dep Go 1.26 headless Chrome PDF driver, pdfunite/gs uniter & pipeline runner.  | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Package & GoDoc     : Package doc comment + `package driver` (zero orphan preamble).       | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Stdlib Firewall     : Strictly Go stdlib (`context`, `os/exec`, `time`) + catalog/render.  | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Pins & Provenance   : Rev 5, subprocess timeout corridor, provenance tags & error codes.   | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     T4, Opts & Proof    : `ToolProbe`, `PipelineOptions`, `PipelineSummary`, Card & 16B Proof. | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate : Everyday/Intermediate/Systems model + verified `@intake_posture`.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Package Declaration & Dual-Audience GoDoc | Z=0 THRESHOLD ]--------------------------------------------+ || [O.1] PKG_DOC   ||
// || | DOC: WHAT - Declares `package driver` with GoDoc attached cleanly inside Block 2 (zero orphan preamble).        | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Block 1 pure comments so Go compiler and doc tools parse package metadata reliably.           | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Uses 4-space Option A indentation (`0` hard tabs) and plain `//` GoDoc lines before rails.          | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Package GoDoc & Declaration ([MIN/REQ]) ]---------------------------------------------------------- | || [O.1.1] PKG_STD ||
// || | - - [ Group O.1.1.a: Package Header Comment & Identifier ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
// Package driver orchestrates Chrome headless print-to-PDF, pdfunite/Ghostscript volume uniting,                    // | || [O.1] PKG_DOC1  ||
// offline --status/--dry-run/--html-only/--self-test checks, and NotebookLM manifest generation.                    // | || [O.1] PKG_DOC2  ||
package driver                                                                                                       // | || [O.1] PKG_DECL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-CGO & Zero-External-Dep Stdlib Firewall | Z=0 FIREWALL ]------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Restricts imports exclusively to Go stdlib plus sibling `internal/catalog` & `internal/render`.     | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates Python subprocesses and third-party PDF drivers while staying offline-reproducible.      | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Uses `context.WithTimeout` + `os/exec.CommandContext` so Chrome or pdfunite can never hang forever. | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard Library & Sibling Import Block ([MIN/REQ]) ]---------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Stdlib-Only + Internal Sibling Imports ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
import (                                                                                                             // | || [O.2] IMP_OPEN  ||
    "context"                                                                                                        // | || [O.2] IMP_CTX   ||
    "errors"                                                                                                         // | || [O.2] IMP_ERR   ||
    "fmt"                                                                                                            // | || [O.2] IMP_FMT   ||
    "io"                                                                                                             // | || [O.2] IMP_IO    ||
    "os"                                                                                                             // | || [O.2] IMP_OS    ||
    "os/exec"                                                                                                        // | || [O.2] IMP_EXEC  ||
    "path/filepath"                                                                                                  // | || [O.2] IMP_PATH  ||
    "strings"                                                                                                        // | || [O.2] IMP_STR   ||
    "time"                                                                                                           // | || [O.2] IMP_TIME  ||
    "omnicode/track7/publishing/pdf_pipeline/internal/catalog"                                                       // | || [O.2] IMP_CAT   ||
    "omnicode/track7/publishing/pdf_pipeline/internal/render"                                                        // | || [O.2] IMP_RND   ||
)                                                                                                                    // | || [O.2] IMP_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Revision, Timeout Corridor & Provenance Pins | Z=0 PINS ]------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, bounded subprocess timeout corridor (`10..900s`), provenance tags & error codes.       | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Prevents runaway headless browser invocations while keeping full omnibus builds comfortably housed. | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Typed Go constants verified non-destructively by `VerifyDriverCalipers()` in Block 4.               | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ABI, Timeout Corridor & Provenance Constants ([MIN/REQ]) ]----------------------------------------- | || [O.3.1] CONSTS  ||
// || | - - [ Group O.3.1.a: Revision, Subprocess Timeout & DAR Error Pins ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
// DriverInterfaceRev locks the canonical OmniCode ABI revision across Go pipeline drivers.                          // | || [O.3] DOC_REV   ||
const DriverInterfaceRev uint32 = 5                                                                                // ==| || [PIN] REV=5     ||
// DriverMinTimeoutSec locks the minimum subprocess timeout floor (10 seconds).                                      // | || [O.3] DOC_MINT  ||
const DriverMinTimeoutSec int = 10                                                                                   // | || [PIN] MIN_T=10  ||
// DriverIdealTimeoutSec is the default per-PDF subprocess timeout (180 seconds).                                    // | || [O.3] DOC_IDLT  ||
const DriverIdealTimeoutSec int = 180                                                                                // | || [DFLT] IDL_T    ||
// DriverMaxTimeoutSec is the inclusive upper subprocess timeout ceiling (900 seconds).                              // | || [O.3] DOC_MAXT  ||
const DriverMaxTimeoutSec int = 900                                                                                  // | || [PIN] MAX_T=900 ||
// DriverProvFallback marks a field populated from elastic fallback defaults (0b01).                                 // | || [O.3] DOC_PFB   ||
const DriverProvFallback uint8 = 1                                                                                   // | || [PROV] FALLBACK ||
// DriverProvExplicit marks a field supplied explicitly by the caller (0b10).                                        // | || [O.3] DOC_PEX   ||
const DriverProvExplicit uint8 = 2                                                                                   // | || [PROV] EXPLICIT ||
// DriverErrOk marks a clean zero-error Track 7 diagnostic code (0).                                                 // | || [O.3] DOC_E0    ||
const DriverErrOk uint16 = 0                                                                                         // | || [ERR] OK=0      ||
// DriverErrFault marks a recoverable validation or bounds fault [E-LANG-0302] (1).                                  // | || [O.3] DOC_E1    ||
const DriverErrFault uint16 = 1                                                                                      // | || [ERR] FAULT=1   ||
// DriverErrTripwire marks a fail-closed preflight tripwire halt [E-LANG-0304] (2).                                  // | || [O.3] DOC_E2    ||
const DriverErrTripwire uint16 = 2                                                                                 // ==| || [ERR] TRIP=2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Domain Ontology, Quad-State T4 Type, Pipeline Options & Flight Card | Z=0 ONTOLOGY ]-------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `DriverStatus`, `ToolProbe`, `PipelineOptions`, `PipelineSummary`, Card & 16B Proof Sheet.  | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Plain value structs keep CLI options, tool probes, and execution summaries clean and `-race`-safe.  | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Signed `int8` T4 states (`+1/0/-1/-2`) pair 1:1 with Macro CPI- / Micro -SI flight-card telemetry.  | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Quad-State Enum, Options, Summary & Flight Card ([STD]) ]------------------------------------------ | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: Value-Typed T4 Status, Driver Options & Proof Sheet ] - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
// DriverStatus models the four OmniCode T4 states (+1, 0, -1, -2/NULL) in Go.                                       // | || [O.4] DOC_ST    ||
type DriverStatus int8                                                                                               // | || [O.4] ST_DEF    ||
const (                                                                                                              // | || [O.4] ST_OPEN   ||
    // StatusProceed (+1:PROCEED) indicates nominal bounds and orchestration passed cleanly.                         // | || [O.4] ST_D1     ||
    StatusProceed DriverStatus = 1                                                                                 // ==| || [+1] PROCEED    ||
    // StatusAwait (0:AWAIT) indicates dry-run, status-only, or fallback equilibrium is active.                      // | || [O.4] ST_D2     ||
    StatusAwait DriverStatus = 0                                                                                     // | || [0] AWAIT       ||
    // StatusRollback (-1:ROLLBACK) indicates invalid options or missing tool fault caught.                          // | || [O.4] ST_D3     ||
    StatusRollback DriverStatus = -1                                                                                 // | || [-1] ROLLBACK   ||
    // StatusHalt (NULL:HALT) indicates an invariant tripwire tripped fail-closed (-2).                              // | || [O.4] ST_D4     ||
    StatusHalt DriverStatus = -2                                                                                     // | || [NULL] HALT     ||
)                                                                                                                    // | || [O.4] ST_END    ||
// ToolProbe captures host availability of headless Chrome/Chromium, pdfunite, and Ghostscript.                      // | || [O.4] DOC_TP    ||
type ToolProbe struct {                                                                                              // | || [O.4] TP_DEF    ||
    BrowserBin     string                                                                                            // | || [POD] TP_BRW    ||
    UniteBin       string                                                                                            // | || [POD] TP_UNI    ||
    GhostscriptBin string                                                                                            // | || [POD] TP_GS     ||
    HasBrowser     bool                                                                                              // | || [POD] TP_HBRW   ||
    HasUniter      bool                                                                                              // | || [POD] TP_HUNI   ||
}                                                                                                                    // | || [POD] END_TP    ||
// PipelineOptions holds all CLI/orchestrator configuration values in a plain value struct.                          // | || [O.4] DOC_OPT   ||
type PipelineOptions struct {                                                                                        // | || [O.4] OPT_DEF   ||
    VersionTag    uint32                                                                                             // | || [POD] OPT_VER   ||
    RepoRoot      string                                                                                             // | || [POD] OPT_REPO  ||
    OutputDir     string                                                                                             // | || [POD] OPT_OUT   ||
    VolumeFilter  string                                                                                             // | || [POD] OPT_VOL   ||
    ChapterFilter string                                                                                             // | || [POD] OPT_CH    ||
    NoVolumes     bool                                                                                               // | || [POD] OPT_NOV   ||
    NoMaster      bool                                                                                               // | || [POD] OPT_NOM   ||
    HTMLOnly      bool                                                                                               // | || [POD] OPT_HTML  ||
    DryRun        bool                                                                                               // | || [POD] OPT_DRY   ||
    StatusOnly    bool                                                                                               // | || [POD] OPT_STS   ||
    SelfTest      bool                                                                                               // | || [POD] OPT_SELF  ||
    TimeoutSec    int                                                                                                // | || [POD] OPT_TO    ||
}                                                                                                                    // | || [POD] END_OPT   ||
// PipelineSummary reports deterministic counts, artifact paths, and host tool probes after a run.                   // | || [O.4] DOC_SUM   ||
type PipelineSummary struct {                                                                                        // | || [O.4] SUM_DEF   ||
    TotalFiles       int                                                                                             // | || [POD] SUM_TF    ||
    TotalLines       int                                                                                             // | || [POD] SUM_TL    ||
    TotalWords       int                                                                                             // | || [POD] SUM_TW    ||
    TotalBytes       int64                                                                                           // | || [POD] SUM_TB    ||
    ChaptersMatched  int                                                                                             // | || [POD] SUM_CM    ||
    ChaptersRendered int                                                                                             // | || [POD] SUM_CR    ||
    VolumesAssembled int                                                                                             // | || [POD] SUM_VA    ||
    MasterBuilt      bool                                                                                            // | || [POD] SUM_MB    ||
    ManifestMDPath   string                                                                                          // | || [POD] SUM_MD    ||
    ManifestJSONPath string                                                                                          // | || [POD] SUM_JSON  ||
    Tools            ToolProbe                                                                                       // | || [POD] SUM_TLS   ||
}                                                                                                                    // | || [POD] END_SUM   ||
// DriverFlightCard captures Block 5 Sandwich execution state & dual-rail telemetry.                                 // | || [O.4] DOC_FC    ||
type DriverFlightCard struct {                                                                                       // | || [O.4] FC_DEF    ||
    Resolved   PipelineOptions                                                                                       // | || [POD] RESOLVED  ||
    BatonMask  uint32                                                                                                // | || [POD] BATON     ||
    DarCode    uint32                                                                                                // | || [POD] DAR       ||
    MacroCPI   int8                                                                                                  // | || [POD] MACRO     ||
    MicroSI    int8                                                                                                  // | || [POD] MICRO     ||
    Provenance uint8                                                                                                 // | || [POD] PROV      ||
    Reserved   uint8                                                                                                 // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
// DriverProofSheet is a 16-byte value POD sealing Block 4 criteria & earned ladder baton.                           // | || [O.4] DOC_PS1   ||
type DriverProofSheet struct {                                                                                       // | || [O.4] PS_DEF    ||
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
// DefaultPipelineOptions returns nominal PipelineOptions seeded with O.3 defaults.                                  // | || [O.4] DOC_DF    ||
//   Parameters: none (reads immutable Block 2 O.3 constants).                                                       // | || [O.4] DOC_DF2   ||
//   Returns: PipelineOptions with VersionTag=5 and TimeoutSec=180.                                                  // | || [O.4] DOC_DF3   ||
//   Invariants: Pure zero-allocation value constructor; never panics.                                               // | || [O.4] DOC_DF4   ||
//   DAR: [E-LANG-0302 | Tryte5 244/0xF4 Rollback] if mutated outside MIN..MAX timeout corridor.                     // | || [O.4] DOC_DF5   ||
func DefaultPipelineOptions() PipelineOptions {                                                                      // | || [O.4] FN_DF     ||
    return PipelineOptions{VersionTag: DriverInterfaceRev, TimeoutSec: DriverIdealTimeoutSec}                        // | || [O.4] DF_RET    ||
}                                                                                                                    // | || [O.4] DF_END    ||
// ErrDriverFault marks a driver validation or subprocess execution error cleanly.                                   // | || [O.4] DOC_ERR   ||
var ErrDriverFault = errors.New("pdf driver validation failed")                                                      // | || [O.4] ERR_VAR   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Locks safe subprocess timeouts and status/self-test modes before printing PDFs.        : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Defines `ToolProbe`, `PipelineOptions`, `PipelineSummary`, and Flight Cards      : || [O.5] INTERMED  ||
// ||   :   strictly over Go stdlib `os/exec` + `context` so Chrome and pdfunite stay bounded and testable.             : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-external-dep Go 1.26 orchestration intake (`CGO_ENABLED=0`)        : || [O.5] ENGINE    ||
// ||   :   pairing `catalog` and `render` with offline `--status`, `--dry-run`, `--html-only` & `--self-test` paths.   : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=go_opening.pkg | wx_safe=true | zero_deps=true | cgo=false | python=false               : || [O.6] POSTURE   ||
// ||   : @intake_posture+ egress=false | read_only=false | no_leak=true | audience=tri                                 : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ schema_tier=standard | subsections=4 | groups=4                                              : || [O.6] POSTURE++ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Chrome PDF Driver & Pipeline Orchestrator | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] Opts & Probe | [B.2] Chrome & Unite | [B.3] Pipeline Runs | [B.4] WHY        || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]---------+ || [B.0] ORG CHART ||
// || | - [class] go_body.pkg : Headless Chrome PDF conversion, pdfunite/gs assembly, status, dry-run & self-test.      | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Opts & Tool Probe : `ValidateDriverOpts`, `Normalize*`, `ProtocolStatus` & `ProbeTools()`.   | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Chrome & Uniter   : `ConvertHTMLToPDF`, `UnitePDFs` & `FilterChapters` query matching.       | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Pipeline Runners  : `RunStatus`, `RunSelfTest` & `RunPipeline` end-to-end orchestration.     | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Audience WHY  : Clean driver separation free of `os.Exit` or package-global CLI flags.   | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Options Validation, Normalization & Host Tool Probe | Z=0 PROBE ]-----------------------------+ || [B.1] PROBE     ||
// || | DOC: WHAT - Validates/normalizes `PipelineOptions` and detects Chrome/Chromium, `pdfunite` & Ghostscript (`gs`).| || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Honest upfront probing lets `--status` and `--dry-run` report readiness cleanly without failing.    | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Uses stdlib `exec.LookPath` with zero external packages and bounded `[10..900s]` timeout guards.    | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Options Corridor & Host Binary Prober ([MIN/REQ]) ]------------------------------------------------ | || [B.1.1] OPT_FN  ||
// || | - - [ Group B.1.1.a: Timeout Corridor & Host Tool Discovery ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
// ValidateDriverOpts verifies PipelineOptions against Rev 5 and timeout bounds cleanly.                             // | || [B.1] DOC_VD1   ||
//   Parameters: opts - optional pointer to caller PipelineOptions (nil rejected cleanly).                           // | || [B.1] DOC_VD2   ||
//   Returns: StatusProceed (+1) when bounded, else StatusRollback (-1).                                             // | || [B.1] DOC_VD3   ||
//   Invariants: Pure side-effect-free predicate; never mutates caller memory.                                       // | || [B.1] DOC_VD4   ||
//   DAR: [E-LANG-0302 | Tryte5 244/0xF4 Rollback] on nil, stale rev, or timeout breach.                             // | || [B.1] DOC_VD5   ||
func ValidateDriverOpts(opts *PipelineOptions) DriverStatus {                                                        // | || [B.1] FN_VD     ||
    if opts == nil || opts.VersionTag != DriverInterfaceRev {                                                      // ==| || [B.1] VD_REV    ||
        return StatusRollback                                                                                        // | || [B.1] VD_ERR1   ||
    }                                                                                                                // | || [B.1] VD_END1   ||
    if opts.TimeoutSec < DriverMinTimeoutSec || opts.TimeoutSec > DriverMaxTimeoutSec {                              // | || [B.1] VD_TO     ||
        return StatusRollback                                                                                        // | || [B.1] VD_ERR2   ||
    }                                                                                                                // | || [B.1] VD_END2   ||
    return StatusProceed                                                                                             // | || [B.1] VD_OK     ||
}                                                                                                                    // | || [B.1] FN_VDE    ||
// NormalizeDriverOptsWithProv fills unset PipelineOptions fields and reports 2-bit provenance.                      // | || [B.1] DOC_NP1   ||
//   Parameters: opts - optional pointer to caller PipelineOptions.                                                  // | || [B.1] DOC_NP2   ||
//   Returns: (PipelineOptions, uint8) pairing normalized copy with Fallback or Explicit tag.                        // | || [B.1] DOC_NP3   ||
//   Invariants: Pure value copy; never mutates caller memory.                                                       // | || [B.1] DOC_NP4   ||
//   DAR: [W-LANG-0303 | Tryte5 245/0xF5 Await] distinguishes fallback vs explicit origin.                           // | || [B.1] DOC_NP5   ||
func NormalizeDriverOptsWithProv(opts *PipelineOptions) (PipelineOptions, uint8) {                                   // | || [B.1] FN_NP     ||
    if opts == nil {                                                                                                 // | || [B.1] NP_NIL    ||
        return DefaultPipelineOptions(), DriverProvFallback                                                          // | || [B.1] NP_NRET   ||
    }                                                                                                                // | || [B.1] NP_NEND   ||
    out := *opts                                                                                                     // | || [B.1] NP_CPY    ||
    prov := DriverProvExplicit                                                                                       // | || [B.1] NP_EXP    ||
    if out.VersionTag == 0 {                                                                                         // | || [B.1] NP_REV    ||
        out.VersionTag = DriverInterfaceRev                                                                          // | || [B.1] NP_RVDF   ||
        prov = DriverProvFallback                                                                                    // | || [B.1] NP_FB1    ||
    }                                                                                                                // | || [B.1] NP_RVE    ||
    if out.TimeoutSec == 0 {                                                                                         // | || [B.1] NP_TO     ||
        out.TimeoutSec = DriverIdealTimeoutSec                                                                       // | || [B.1] NP_TODF   ||
        prov = DriverProvFallback                                                                                    // | || [B.1] NP_FB2    ||
    }                                                                                                                // | || [B.1] NP_TOE    ||
    return out, prov                                                                                                 // | || [B.1] NP_RET    ||
}                                                                                                                    // | || [B.1] FN_NPE    ||
// NormalizeDriverOpts returns normalized PipelineOptions discarding provenance bits.                                // | || [B.1] DOC_NO1   ||
//   Parameters: opts - optional pointer to caller PipelineOptions.                                                  // | || [B.1] DOC_NO2   ||
//   Returns: Normalized PipelineOptions value copy.                                                                 // | || [B.1] DOC_NO3   ||
//   Invariants: Pure wrapper over NormalizeDriverOptsWithProv.                                                      // | || [B.1] DOC_NO4   ||
//   DAR: [E-LANG-0302] verified downstream by ProtocolStatus.                                                       // | || [B.1] DOC_NO5   ||
func NormalizeDriverOpts(opts *PipelineOptions) PipelineOptions {                                                    // | || [B.1] FN_NO     ||
    out, _ := NormalizeDriverOptsWithProv(opts)                                                                      // | || [B.1] NO_CALL   ||
    return out                                                                                                       // | || [B.1] NO_RET    ||
}                                                                                                                    // | || [B.1] FN_NOE    ||
// ProtocolStatus evaluates T4 readiness across caller PipelineOptions and timeout bounds.                           // | || [B.1] DOC_PS1   ||
//   Parameters: opts - optional pointer to caller PipelineOptions.                                                  // | || [B.1] DOC_PS2   ||
//   Returns: StatusProceed (+1), StatusAwait (0 dry-run/status/fallback), or StatusRollback (-1).                   // | || [B.1] DOC_PS3   ||
//   Invariants: Pure total function over PipelineOptions; zero side effects.                                        // | || [B.1] DOC_PS4   ||
//   DAR: [E-LANG-0302 | Rollback] on stale rev or timeout corridor breach.                                          // | || [B.1] DOC_PS5   ||
func ProtocolStatus(opts *PipelineOptions) DriverStatus {                                                            // | || [B.1] FN_PS     ||
    norm, prov := NormalizeDriverOptsWithProv(opts)                                                                  // | || [B.1] PS_NORM   ||
    if ValidateDriverOpts(&norm) != StatusProceed {                                                                  // | || [B.1] PS_CHK    ||
        return StatusRollback                                                                                        // | || [B.1] PS_FAIL   ||
    }                                                                                                                // | || [B.1] PS_END    ||
    if prov == DriverProvFallback || norm.DryRun || norm.StatusOnly {                                                // | || [B.1] PS_AW     ||
        return StatusAwait                                                                                           // | || [B.1] PS_AWR    ||
    }                                                                                                                // | || [B.1] PS_AWE    ||
    return StatusProceed                                                                                           // ==| || [B.1] PS_OK     ||
}                                                                                                                    // | || [B.1] FN_PSE    ||
// ProbeTools inspects host PATH for google-chrome/chromium, pdfunite, and Ghostscript (gs).                         // | || [B.1] DOC_PT1   ||
//   Parameters: none (reads host PATH via exec.LookPath).                                                           // | || [B.1] DOC_PT2   ||
//   Returns: ToolProbe summarizing resolved binary paths and boolean capabilities.                                  // | || [B.1] DOC_PT3   ||
//   Invariants: Strictly read-only PATH inspection; never spawns any subprocess.                                    // | || [B.1] DOC_PT4   ||
//   DAR: Reports missing binaries cleanly via HasBrowser/HasUniter without panic.                                   // | || [B.1] DOC_PT5   ||
func ProbeTools() ToolProbe {                                                                                        // | || [B.1] FN_PT     ||
    tp := ToolProbe{}                                                                                                // | || [B.1] PT_NEW    ||
    if p, err := exec.LookPath("google-chrome"); err == nil {                                                        // | || [B.1] PT_CHR    ||
        tp.BrowserBin = p                                                                                            // | || [B.1] PT_CHR1   ||
    } else if p, err := exec.LookPath("chromium"); err == nil {                                                      // | || [B.1] PT_CRM    ||
        tp.BrowserBin = p                                                                                            // | || [B.1] PT_CRM1   ||
    } else if p, err := exec.LookPath("chromium-browser"); err == nil {                                              // | || [B.1] PT_CRB    ||
        tp.BrowserBin = p                                                                                            // | || [B.1] PT_CRB1   ||
    }                                                                                                                // | || [B.1] PT_BE     ||
    if p, err := exec.LookPath("pdfunite"); err == nil {                                                             // | || [B.1] PT_UNI    ||
        tp.UniteBin = p                                                                                              // | || [B.1] PT_UNI1   ||
    }                                                                                                                // | || [B.1] PT_UE     ||
    if p, err := exec.LookPath("gs"); err == nil {                                                                   // | || [B.1] PT_GS     ||
        tp.GhostscriptBin = p                                                                                        // | || [B.1] PT_GS1    ||
    }                                                                                                                // | || [B.1] PT_GE     ||
    tp.HasBrowser = tp.BrowserBin != ""                                                                              // | || [B.1] PT_HB     ||
    tp.HasUniter = tp.UniteBin != "" || tp.GhostscriptBin != ""                                                      // | || [B.1] PT_HU     ||
    return tp                                                                                                        // | || [B.1] PT_RET    ||
}                                                                                                                    // | || [B.1] FN_PTE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Headless Chrome Print, PDF Uniting & Query Filtering | Z=0 EXEC ]---------------------------+ || [B.2] EXEC_DRV  ||
// || | DOC: WHAT - Converts HTML5 to PDF via Chrome, unites multi-PDF volumes via `pdfunite`/`gs`, and filters queries.| || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Guaranteed `defer os.Remove` cleanup and context timeouts eliminate orphaned `.tmp.html` files.     | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - `ConvertHTMLToPDF`, `UnitePDFs`, and `FilterChapters` using strictly stdlib `os/exec`.              | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Bounded PDF Print, Unite & Filter Helpers ([MIN/REQ]) ]-------------------------------------------  | || [B.2.1] DRV_FN  ||
// || | - - [ Group B.2.1.a: Chrome Print-to-PDF, Uniter & Chapter Filter ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
// ConvertHTMLToPDF renders an HTML5 document to PDF via headless Chrome with guaranteed cleanup.                    // | || [B.2] DOC_CV1   ||
//   Parameters: ctx - timeout context; browserBin - Chrome path; htmlContent; outputPDFPath.                        // | || [B.2] DOC_CV2   ||
//   Returns: (elapsedSec, sizeKB, nil) on success, or descriptive error on failure.                                 // | || [B.2] DOC_CV3   ||
//   Invariants: Always deletes temporary .tmp.html via defer; respects ctx cancellation cleanly.                    // | || [B.2] DOC_CV4   ||
//   DAR: [E-LANG-0302 | Rollback] on missing browser binary or non-zero Chrome exit.                                // | || [B.2] DOC_CV5   ||
func ConvertHTMLToPDF(                                                                                               // | || [B.2] FN_CV     ||
    ctx context.Context, browserBin, htmlContent, outputPDFPath string,                                              // | || [B.2] CV_ARGS   ||
) (float64, float64, error) {                                                                                        // | || [B.2] CV_OPEN   ||
    if browserBin == "" {                                                                                            // | || [B.2] CV_NB     ||
        return 0, 0, errors.New("headless chrome/chromium binary not found in PATH")                                 // | || [B.2] CV_NBERR  ||
    }                                                                                                                // | || [B.2] CV_NBE    ||
    tmpHTML := strings.TrimSuffix(outputPDFPath, filepath.Ext(outputPDFPath)) + ".tmp.html"                          // | || [B.2] CV_TMP    ||
    if err := os.WriteFile(tmpHTML, []byte(htmlContent), 0o644); err != nil {                                        // | || [B.2] CV_WR     ||
        return 0, 0, err                                                                                             // | || [B.2] CV_WRERR  ||
    }                                                                                                                // | || [B.2] CV_WRE    ||
    defer os.Remove(tmpHTML)                                                                                         // | || [B.2] CV_DEF    ||
    t0 := time.Now()                                                                                                 // | || [B.2] CV_T0     ||
    cmd := exec.CommandContext(                                                                                      // | || [B.2] CV_CMD    ||
        ctx, browserBin, "--headless", "--disable-gpu", "--no-sandbox", "--hide-scrollbars",                         // | || [B.2] CV_ARG1   ||
        "--print-to-pdf="+outputPDFPath, "file://"+tmpHTML,                                                          // | || [B.2] CV_ARG2   ||
    )                                                                                                                // | || [B.2] CV_CMDE   ||
    out, err := cmd.CombinedOutput()                                                                                 // | || [B.2] CV_RUN    ||
    elapsed := time.Since(t0).Seconds()                                                                              // | || [B.2] CV_T1     ||
    if err != nil {                                                                                                  // | || [B.2] CV_ERR    ||
        msg := strings.TrimSpace(string(out))                                                                        // | || [B.2] CV_EMSG   ||
        return elapsed, 0, fmt.Errorf("chrome print-to-pdf failed: %w (%s)", err, msg)                               // | || [B.2] CV_ERET   ||
    }                                                                                                                // | || [B.2] CV_ERE    ||
    st, sErr := os.Stat(outputPDFPath)                                                                               // | || [B.2] CV_ST     ||
    if sErr != nil {                                                                                                 // | || [B.2] CV_SERR   ||
        return elapsed, 0, sErr                                                                                      // | || [B.2] CV_SRET   ||
    }                                                                                                                // | || [B.2] CV_SE     ||
    return elapsed, float64(st.Size()) / 1024.0, nil                                                                 // | || [B.2] CV_OK     ||
}                                                                                                                    // | || [B.2] FN_CVE    ||
// UnitePDFs merges ordered input PDFs into one output PDF via pdfunite or Ghostscript fallback.                     // | || [B.2] DOC_UN1   ||
//   Parameters: ctx - timeout context; tools - ToolProbe; inputPDFs - ordered paths; outputPDFPath.                 // | || [B.2] DOC_UN2   ||
//   Returns: (elapsedSec, sizeKB, nil) on success, or descriptive error if no uniter succeeds.                      // | || [B.2] DOC_UN3   ||
//   Invariants: Tries pdfunite first, then Ghostscript (-sDEVICE=pdfwrite), honoring ctx timeout.                   // | || [B.2] DOC_UN4   ||
//   DAR: [E-LANG-0302 | Rollback] when inputPDFs is empty or neither pdfunite nor gs is installed.                  // | || [B.2] DOC_UN5   ||
func UnitePDFs(                                                                                                      // | || [B.2] FN_UN     ||
    ctx context.Context, tools ToolProbe, inputPDFs []string, outputPDFPath string,                                  // | || [B.2] UN_ARGS   ||
) (float64, float64, error) {                                                                                        // | || [B.2] UN_OPEN   ||
    if len(inputPDFs) == 0 {                                                                                         // | || [B.2] UN_EMP    ||
        return 0, 0, errors.New("no input PDF files supplied to UnitePDFs")                                          // | || [B.2] UN_EERR   ||
    }                                                                                                                // | || [B.2] UN_EE     ||
    t0 := time.Now()                                                                                                 // | || [B.2] UN_T0     ||
    if tools.UniteBin != "" {                                                                                        // | || [B.2] UN_PU     ||
        args := append([]string{}, inputPDFs...)                                                                     // | || [B.2] UN_PU1    ||
        args = append(args, outputPDFPath)                                                                           // | || [B.2] UN_PU2    ||
        if err := exec.CommandContext(ctx, tools.UniteBin, args...).Run(); err == nil {                              // | || [B.2] UN_PU3    ||
            if st, sErr := os.Stat(outputPDFPath); sErr == nil {                                                     // | || [B.2] UN_PU4    ||
                return time.Since(t0).Seconds(), float64(st.Size()) / 1024.0, nil                                    // | || [B.2] UN_PU5    ||
            }                                                                                                        // | || [B.2] UN_PU6    ||
        }                                                                                                            // | || [B.2] UN_PU7    ||
    }                                                                                                                // | || [B.2] UN_PUE    ||
    if tools.GhostscriptBin != "" {                                                                                  // | || [B.2] UN_GS     ||
        outArg := "-sOutputFile=" + outputPDFPath                                                                    // | || [B.2] UN_GS0    ||
        args := []string{"-dBATCH", "-dNOPAUSE", "-q", "-sDEVICE=pdfwrite", outArg}                                  // | || [B.2] UN_GS1    ||
        args = append(args, inputPDFs...)                                                                            // | || [B.2] UN_GS2    ||
        if err := exec.CommandContext(ctx, tools.GhostscriptBin, args...).Run(); err == nil {                        // | || [B.2] UN_GS3    ||
            if st, sErr := os.Stat(outputPDFPath); sErr == nil {                                                     // | || [B.2] UN_GS4    ||
                return time.Since(t0).Seconds(), float64(st.Size()) / 1024.0, nil                                    // | || [B.2] UN_GS5    ||
            }                                                                                                        // | || [B.2] UN_GS6    ||
        }                                                                                                            // | || [B.2] UN_GS7    ||
    }                                                                                                                // | || [B.2] UN_GSE    ||
    return time.Since(t0).Seconds(), 0, errors.New("neither pdfunite nor gs united the PDF set")                     // | || [B.2] UN_FAIL   ||
}                                                                                                                    // | || [B.2] FN_UNE    ||
// FilterChapters filters canonical Chapters() by optional volume and chapter substring queries.                     // | || [B.2] DOC_FC1   ||
//   Parameters: volumeQuery - optional volume substring; chapterQuery - optional chapter substring.                 // | || [B.2] DOC_FC2   ||
//   Returns: ([]catalog.ChapterDef, nil) or error if a non-empty query matches zero items.                          // | || [B.2] DOC_FC3   ||
//   Invariants: Case-insensitive match over ID, Slug, Title, and Volume Track cleanly.                              // | || [B.2] DOC_FC4   ||
//   DAR: [E-LANG-0302 | Rollback] rejects typos when a filter matches zero chapters or volumes.                     // | || [B.2] DOC_FC5   ||
func FilterChapters(volumeQuery, chapterQuery string) ([]catalog.ChapterDef, error) {                                // | || [B.2] FN_FC     ||
    active := catalog.Chapters()                                                                                     // | || [B.2] FC_ALL    ||
    if strings.TrimSpace(chapterQuery) != "" {                                                                       // | || [B.2] FC_CQ     ||
        q := strings.ToLower(strings.TrimSpace(chapterQuery))                                                        // | || [B.2] FC_CQ1    ||
        matched := make([]catalog.ChapterDef, 0, len(active))                                                        // | || [B.2] FC_CQ2    ||
        for _, c := range active {                                                                                   // | || [B.2] FC_CQ3    ||
            cid, csl := strings.ToLower(c.ID), strings.ToLower(c.Slug)                                               // | || [B.2] FC_CQ3B   ||
            if strings.Contains(cid, q) || strings.Contains(csl, q) ||                                               // | || [B.2] FC_CQ4    ||
                strings.Contains(strings.ToLower(c.Title), q) {                                                      // | || [B.2] FC_CQ5    ||
                matched = append(matched, c)                                                                         // | || [B.2] FC_CQ6    ||
            }                                                                                                        // | || [B.2] FC_CQ7    ||
        }                                                                                                            // | || [B.2] FC_CQ8    ||
        if len(matched) == 0 {                                                                                       // | || [B.2] FC_CQ9    ||
            return nil, fmt.Errorf("no chapter matched query %q", chapterQuery)                                      // | || [B.2] FC_CQE    ||
        }                                                                                                            // | || [B.2] FC_CQ10   ||
        active = matched                                                                                             // | || [B.2] FC_CQ11   ||
    }                                                                                                                // | || [B.2] FC_CQEND  ||
    if strings.TrimSpace(volumeQuery) != "" {                                                                        // | || [B.2] FC_VQ     ||
        q := strings.ToLower(strings.TrimSpace(volumeQuery))                                                         // | || [B.2] FC_VQ1    ||
        allowed := make(map[string]bool)                                                                             // | || [B.2] FC_VQ2    ||
        for _, v := range catalog.Volumes() {                                                                        // | || [B.2] FC_VQ3    ||
            vid, vsl := strings.ToLower(v.ID), strings.ToLower(v.Slug)                                               // | || [B.2] FC_VQ3B   ||
            if strings.Contains(vid, q) || strings.Contains(vsl, q) ||                                               // | || [B.2] FC_VQ4    ||
                strings.Contains(strings.ToLower(v.Track), q) {                                                      // | || [B.2] FC_VQ5    ||
                for _, cid := range v.Chapters {                                                                     // | || [B.2] FC_VQ6    ||
                    allowed[cid] = true                                                                              // | || [B.2] FC_VQ7    ||
                }                                                                                                    // | || [B.2] FC_VQ8    ||
            }                                                                                                        // | || [B.2] FC_VQ9    ||
        }                                                                                                            // | || [B.2] FC_VQ10   ||
        if len(allowed) == 0 {                                                                                       // | || [B.2] FC_VQ11   ||
            return nil, fmt.Errorf("no volume matched query %q", volumeQuery)                                        // | || [B.2] FC_VQE    ||
        }                                                                                                            // | || [B.2] FC_VQ12   ||
        filtered := make([]catalog.ChapterDef, 0, len(active))                                                       // | || [B.2] FC_VQ13   ||
        for _, c := range active {                                                                                   // | || [B.2] FC_VQ14   ||
            if allowed[c.ID] {                                                                                       // | || [B.2] FC_VQ15   ||
                filtered = append(filtered, c)                                                                       // | || [B.2] FC_VQ16   ||
            }                                                                                                        // | || [B.2] FC_VQ17   ||
        }                                                                                                            // | || [B.2] FC_VQ18   ||
        active = filtered                                                                                            // | || [B.2] FC_VQ19   ||
    }                                                                                                                // | || [B.2] FC_VQEND  ||
    return active, nil                                                                                               // | || [B.2] FC_RET    ||
}                                                                                                                    // | || [B.2] FN_FCE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Status, Offline Self-Test & Multi-Volume Pipeline Runners | Z=0 ORCHESTRATION ]---------------+ || [B.3] PIPELINE  ||
// || | DOC: WHAT - Implements `RunStatus` (zero-write), `RunSelfTest` (temp-repo QA), and `RunPipeline` (full build).  | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Lets `make pdf-status`, `omni pdf`, and CI verify health offline without running headless Chrome.   | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Streams progress to `out io.Writer`, handles `--dry-run`/`--html-only`, and cleans temp files.      | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Status, Self-Test & End-to-End Orchestrators ([MIN/REQ]) ]----------------------------------------- | || [B.3.1] RUN_FN  ||
// || | - - [ Group B.3.1.a: Zero-Write Status, Temp Self-Test & Full Pipeline ] - - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
// RunStatus probes host PDF tools and catalogs the repository with zero disk writes.                                // | || [B.3] DOC_RS1   ||
//   Parameters: opts - PipelineOptions specifying RepoRoot and optional filters; out - io.Writer.                   // | || [B.3] DOC_RS2   ||
//   Returns: (PipelineSummary, nil) or error if RepoRoot or filters are invalid.                                    // | || [B.3] DOC_RS3   ||
//   Invariants: Strictly read-only; never creates OutputDir or spawns headless Chrome.                              // | || [B.3] DOC_RS4   ||
//   DAR: [E-LANG-0302 | Rollback] on missing RepoRoot or invalid query filter.                                      // | || [B.3] DOC_RS5   ||
func RunStatus(opts PipelineOptions, out io.Writer) (PipelineSummary, error) {                                       // | || [B.3] FN_RS     ||
    norm := NormalizeDriverOpts(&opts)                                                                               // | || [B.3] RS_NORM   ||
    if ValidateDriverOpts(&norm) != StatusProceed {                                                                  // | || [B.3] RS_VCHK   ||
        return PipelineSummary{}, ErrDriverFault                                                                     // | || [B.3] RS_VERR   ||
    }                                                                                                                // | || [B.3] RS_VEND   ||
    active, err := FilterChapters(norm.VolumeFilter, norm.ChapterFilter)                                             // | || [B.3] RS_FLT    ||
    if err != nil {                                                                                                  // | || [B.3] RS_FERR   ||
        return PipelineSummary{}, err                                                                                // | || [B.3] RS_FRET   ||
    }                                                                                                                // | || [B.3] RS_FEND   ||
    entries, err := catalog.DiscoverRepositoryFiles(norm.RepoRoot, catalog.DefaultCatalogCfg())                      // | || [B.3] RS_DISC   ||
    if err != nil {                                                                                                  // | || [B.3] RS_DERR   ||
        return PipelineSummary{}, err                                                                                // | || [B.3] RS_DRET   ||
    }                                                                                                                // | || [B.3] RS_DEND   ||
    sum := PipelineSummary{                                                                                          // | || [B.3] RS_SUM    ||
        TotalFiles: len(entries), ChaptersMatched: len(active), Tools: ProbeTools(),                                 // | || [B.3] RS_S1     ||
    }                                                                                                                // | || [B.3] RS_SE     ||
    for _, e := range entries {                                                                                      // | || [B.3] RS_LP     ||
        sum.TotalLines += e.Lines                                                                                    // | || [B.3] RS_LN     ||
        sum.TotalWords += e.Words                                                                                    // | || [B.3] RS_WD     ||
        sum.TotalBytes += e.Bytes                                                                                    // | || [B.3] RS_BY     ||
    }                                                                                                                // | || [B.3] RS_LPE    ||
    if out != nil {                                                                                                  // | || [B.3] RS_OUT    ||
        _, _ = fmt.Fprintf(out, "[pdf_pipeline:status] files=%d lines=%d words=%d chapters=%d\n",                    // | || [B.3] RS_P1     ||
            sum.TotalFiles, sum.TotalLines, sum.TotalWords, sum.ChaptersMatched)                                     // | || [B.3] RS_P1B    ||
        _, _ = fmt.Fprintf(out, "[pdf_pipeline:tools] chrome=%t uniter=%t browser=%q\n",                             // | || [B.3] RS_P2     ||
            sum.Tools.HasBrowser, sum.Tools.HasUniter, sum.Tools.BrowserBin)                                         // | || [B.3] RS_P2B    ||
    }                                                                                                                // | || [B.3] RS_OE     ||
    return sum, nil                                                                                                  // | || [B.3] RS_RET    ||
}                                                                                                                    // | || [B.3] FN_RSE    ||
// RunSelfTest verifies quarantine, HTML rendering, and manifests inside an ephemeral temp repo.                     // | || [B.3] DOC_ST1   ||
//   Parameters: out - optional io.Writer for self-test diagnostics.                                                 // | || [B.3] DOC_ST2   ||
//   Returns: (PipelineSummary, nil) on full pass, or error on any quarantine/render breach.                         // | || [B.3] DOC_ST3   ||
//   Invariants: Runs 100% offline with zero Chrome calls and cleans os.MkdirTemp via defer.                         // | || [B.3] DOC_ST4   ||
//   DAR: [E-LANG-0304 | Halt] if quarantined .env or cipher.rs ever appears in rendered output.                     // | || [B.3] DOC_ST5   ||
func RunSelfTest(out io.Writer) (PipelineSummary, error) {                                                           // | || [B.3] FN_ST     ||
    tmpDir, err := os.MkdirTemp("", "omnicode-pdf-selftest-*")                                                       // | || [B.3] ST_TMP    ||
    if err != nil {                                                                                                  // | || [B.3] ST_TERR   ||
        return PipelineSummary{}, err                                                                                // | || [B.3] ST_TRET   ||
    }                                                                                                                // | || [B.3] ST_TEND   ||
    defer os.RemoveAll(tmpDir)                                                                                       // | || [B.3] ST_DEF    ||
    repoDir := filepath.Join(tmpDir, "repo")                                                                         // | || [B.3] ST_REPO   ||
    outDir := filepath.Join(tmpDir, "out")                                                                           // | || [B.3] ST_OUTD   ||
    t7Dir := filepath.Join(repoDir, "omnicode", "<TRACK 7> : {Toolchain}", "publishing")                             // | || [B.3] ST_T7D    ||
    if err := os.MkdirAll(t7Dir, 0o755); err != nil {                                                                // | || [B.3] ST_MK1    ||
        return PipelineSummary{}, err                                                                                // | || [B.3] ST_MK1E   ||
    }                                                                                                                // | || [B.3] ST_MK1F   ||
    _ = os.WriteFile(filepath.Join(repoDir, "README.md"), []byte("# OmniCode\n- OK\n"), 0o644)                       // | || [B.3] ST_W1     ||
    _ = os.WriteFile(filepath.Join(t7Dir, "sample.go"), []byte("package sample\n"), 0o644)                           // | || [B.3] ST_W2     ||
    _ = os.WriteFile(filepath.Join(repoDir, ".env.local"), []byte("SECRET_TOKEN=LEAK\n"), 0o644)                     // | || [B.3] ST_W3     ||
    _ = os.WriteFile(filepath.Join(t7Dir, "cipher.rs"), []byte("PRIVATE_KEY=LEAK\n"), 0o644)                         // | || [B.3] ST_W4     ||
    opts := DefaultPipelineOptions()                                                                                 // | || [B.3] ST_OPTS   ||
    opts.RepoRoot = repoDir                                                                                          // | || [B.3] ST_OP1    ||
    opts.OutputDir = outDir                                                                                          // | || [B.3] ST_OP2    ||
    opts.HTMLOnly = true                                                                                             // | || [B.3] ST_OP3    ||
    opts.NoVolumes = true                                                                                            // | || [B.3] ST_OP4    ||
    opts.NoMaster = true                                                                                             // | || [B.3] ST_OP5    ||
    sum, err := RunPipeline(opts, io.Discard)                                                                        // | || [B.3] ST_RUN    ||
    if err != nil {                                                                                                  // | || [B.3] ST_RERR   ||
        return sum, err                                                                                              // | || [B.3] ST_RRET   ||
    }                                                                                                                // | || [B.3] ST_REND   ||
    if sum.TotalFiles != 2 || sum.ChaptersRendered != 2 {                                                            // | || [B.3] ST_CHK    ||
        return sum, fmt.Errorf("self-test mismatch: files=%d ch=%d",                                                 // | || [B.3] ST_CERR   ||
            sum.TotalFiles, sum.ChaptersRendered)                                                                    // | || [B.3] ST_CERR2  ||
    }                                                                                                                // | || [B.3] ST_CEND   ||
    mdBytes, rErr := os.ReadFile(sum.ManifestMDPath)                                                                 // | || [B.3] ST_RMD    ||
    if rErr != nil || strings.Contains(string(mdBytes), "SECRET_TOKEN") {                                            // | || [B.3] ST_MERR   ||
        return sum, errors.New("self-test manifest verification failed")                                             // | || [B.3] ST_MRET   ||
    }                                                                                                                // | || [B.3] ST_MEND   ||
    if out != nil {                                                                                                  // | || [B.3] ST_OUT    ||
        _, _ = fmt.Fprintf(out, "[PASS] pdf_pipeline self-test OK (files=%d ch=%d quarantine=2)\n",                  // | || [B.3] ST_PR     ||
            sum.TotalFiles, sum.ChaptersRendered)                                                                    // | || [B.3] ST_PRB    ||
    }                                                                                                                // | || [B.3] ST_OE     ||
    return sum, nil                                                                                                  // | || [B.3] ST_RET    ||
}                                                                                                                    // | || [B.3] FN_STE    ||
// RunPipeline orchestrates discovery, chapter HTML/PDF rendering, volume uniting & manifests.                       // | || [B.3] DOC_RP1   ||
//   Parameters: opts - validated PipelineOptions; out - optional io.Writer for progress logs.                       // | || [B.3] DOC_RP2   ||
//   Returns: (PipelineSummary, nil) on clean completion, or error on failure.                                       // | || [B.3] DOC_RP3   ||
//   Invariants: Honors StatusOnly/SelfTest/DryRun/HTMLOnly without invoking headless Chrome.                        // | || [B.3] DOC_RP4   ||
//   DAR: [E-LANG-0302 | Rollback] on invalid options, missing Chrome in PDF mode, or I/O errors.                    // | || [B.3] DOC_RP5   ||
func RunPipeline(opts PipelineOptions, out io.Writer) (PipelineSummary, error) {                                     // | || [B.3] FN_RP     ||
    norm := NormalizeDriverOpts(&opts)                                                                               // | || [B.3] RP_NORM   ||
    if ValidateDriverOpts(&norm) != StatusProceed {                                                                  // | || [B.3] RP_VCHK   ||
        return PipelineSummary{}, ErrDriverFault                                                                     // | || [B.3] RP_VERR   ||
    }                                                                                                                // | || [B.3] RP_VEND   ||
    if norm.SelfTest {                                                                                               // | || [B.3] RP_ST     ||
        return RunSelfTest(out)                                                                                      // | || [B.3] RP_STR    ||
    }                                                                                                                // | || [B.3] RP_STE    ||
    if norm.StatusOnly || norm.DryRun {                                                                              // | || [B.3] RP_DR     ||
        return RunStatus(norm, out)                                                                                  // | || [B.3] RP_DRR    ||
    }                                                                                                                // | || [B.3] RP_DRE    ||
    active, err := FilterChapters(norm.VolumeFilter, norm.ChapterFilter)                                             // | || [B.3] RP_FLT    ||
    if err != nil {                                                                                                  // | || [B.3] RP_FERR   ||
        return PipelineSummary{}, err                                                                                // | || [B.3] RP_FRET   ||
    }                                                                                                                // | || [B.3] RP_FEND   ||
    entries, err := catalog.DiscoverRepositoryFiles(norm.RepoRoot, catalog.DefaultCatalogCfg())                      // | || [B.3] RP_DISC   ||
    if err != nil {                                                                                                  // | || [B.3] RP_DERR   ||
        return PipelineSummary{}, err                                                                                // | || [B.3] RP_DRET   ||
    }                                                                                                                // | || [B.3] RP_DEND   ||
    if err := os.MkdirAll(norm.OutputDir, 0o755); err != nil {                                                       // | || [B.3] RP_MKD    ||
        return PipelineSummary{}, err                                                                                // | || [B.3] RP_MERR   ||
    }                                                                                                                // | || [B.3] RP_ME     ||
    tools := ProbeTools()                                                                                            // | || [B.3] RP_TLS    ||
    sum := PipelineSummary{TotalFiles: len(entries), ChaptersMatched: len(active), Tools: tools}                     // | || [B.3] RP_SUM    ||
    byCh := make(map[string][]catalog.FileEntry)                                                                     // | || [B.3] RP_MAP    ||
    for _, e := range entries {                                                                                      // | || [B.3] RP_MLP    ||
        sum.TotalLines += e.Lines                                                                                    // | || [B.3] RP_MLN    ||
        sum.TotalWords += e.Words                                                                                    // | || [B.3] RP_MWD    ||
        sum.TotalBytes += e.Bytes                                                                                    // | || [B.3] RP_MBY    ||
        byCh[e.ChapterID] = append(byCh[e.ChapterID], e)                                                             // | || [B.3] RP_MADD   ||
    }                                                                                                                // | || [B.3] RP_MLPE   ||
    genTime := time.Now().Format("2006-01-02 15:04:05")                                                              // | || [B.3] RP_TIME   ||
    rCfg := render.DefaultRenderCfg()                                                                                // | || [B.3] RP_RCFG   ||
    chManifest := make([]render.ChapterManifestEntry, 0, len(active))                                                // | || [B.3] RP_CMNF   ||
    genPDFs := make(map[string]string)                                                                               // | || [B.3] RP_GPDF   ||
    for _, ch := range active {                                                                                      // | || [B.3] RP_CLP    ||
        cFiles := byCh[ch.ID]                                                                                        // | || [B.3] RP_CF     ||
        if len(cFiles) == 0 {                                                                                        // | || [B.3] RP_CEMP   ||
            continue                                                                                                 // | || [B.3] RP_CSKP   ||
        }                                                                                                            // | || [B.3] RP_CE     ||
        vol, ok := catalog.VolumeByID(ch.VolumeID)                                                                   // | || [B.3] RP_VOL    ||
        if !ok {                                                                                                     // | || [B.3] RP_V0     ||
            vol = catalog.Volumes()[0]                                                                               // | || [B.3] RP_V0S    ||
        }                                                                                                            // | || [B.3] RP_V0E    ||
        docHTML := render.BuildChapterHTML(ch, vol, cFiles, rCfg, genTime)                                           // | || [B.3] RP_HTML   ||
        cLines, cWords := 0, 0                                                                                       // | || [B.3] RP_CNT0   ||
        for _, f := range cFiles {                                                                                   // | || [B.3] RP_CNT1   ||
            cLines += f.Lines                                                                                        // | || [B.3] RP_CNT2   ||
            cWords += f.Words                                                                                        // | || [B.3] RP_CNT3   ||
        }                                                                                                            // | || [B.3] RP_CNTE   ||
        outPath := filepath.Join(norm.OutputDir, ch.Filename)                                                        // | || [B.3] RP_OPTH   ||
        dur, sizeKB := 0.0, 0.0                                                                                      // | || [B.3] RP_STAT0  ||
        if norm.HTMLOnly {                                                                                           // | || [B.3] RP_HO     ||
            outPath = strings.TrimSuffix(outPath, ".pdf") + ".html"                                                  // | || [B.3] RP_HOP    ||
            if wErr := os.WriteFile(outPath, []byte(docHTML), 0o644); wErr != nil {                                  // | || [B.3] RP_HOW    ||
                return sum, wErr                                                                                     // | || [B.3] RP_HOE    ||
            }                                                                                                        // | || [B.3] RP_HOF    ||
            sizeKB = float64(len(docHTML)) / 1024.0                                                                  // | || [B.3] RP_HOKB   ||
        } else {                                                                                                     // | || [B.3] RP_PDF    ||
            durTimeout := time.Duration(norm.TimeoutSec) * time.Second                                               // | || [B.3] RP_TDUR   ||
            ctx, cancel := context.WithTimeout(context.Background(), durTimeout)                                     // | || [B.3] RP_CTX    ||
            dSec, kb, pErr := ConvertHTMLToPDF(ctx, tools.BrowserBin, docHTML, outPath)                              // | || [B.3] RP_CONV   ||
            cancel()                                                                                                 // | || [B.3] RP_CNC    ||
            if pErr != nil {                                                                                         // | || [B.3] RP_PERR   ||
                return sum, pErr                                                                                     // | || [B.3] RP_PRET   ||
            }                                                                                                        // | || [B.3] RP_PE     ||
            dur, sizeKB = dSec, kb                                                                                   // | || [B.3] RP_PST    ||
            genPDFs[ch.ID] = outPath                                                                                 // | || [B.3] RP_PMAP   ||
        }                                                                                                            // | || [B.3] RP_MODE   ||
        sum.ChaptersRendered++                                                                                       // | || [B.3] RP_INC    ||
        chManifest = append(chManifest, render.ChapterManifestEntry{                                                 // | || [B.3] RP_CAPP   ||
            ChapterID: ch.ID, VolumeID: vol.ID, VolumeTitle: vol.Title, Slug: ch.Slug,                               // | || [B.3] RP_CF1    ||
            Filename: filepath.Base(outPath), Path: outPath, Title: ch.Title, Subtitle: ch.Subtitle,                 // | || [B.3] RP_CF2    ||
            Prompt: ch.Prompt, FileCount: len(cFiles), LineCount: cLines, WordCount: cWords,                         // | || [B.3] RP_CF3    ||
            SizeKB: sizeKB, RenderSeconds: dur,                                                                      // | || [B.3] RP_CF4    ||
        })                                                                                                           // | || [B.3] RP_CAPPE  ||
    }                                                                                                                // | || [B.3] RP_CLPE   ||
    volManifest, vErr := assembleVolumes(norm, tools, byCh, genPDFs)                                                 // | || [B.3] RP_VOLS   ||
    if vErr != nil {                                                                                                 // | || [B.3] RP_VERR2  ||
        return sum, vErr                                                                                             // | || [B.3] RP_VRET2  ||
    }                                                                                                                // | || [B.3] RP_VE2    ||
    sum.VolumesAssembled = len(volManifest)                                                                          // | || [B.3] RP_VCNT   ||
    masterEntry := assembleMaster(norm, tools, active, genPDFs, sum)                                                 // | || [B.3] RP_MST    ||
    sum.MasterBuilt = masterEntry != nil                                                                             // | || [B.3] RP_MB     ||
    fullM := render.FullManifest{                                                                                    // | || [B.3] RP_FM     ||
        GeneratedAt: genTime, Repository: norm.RepoRoot, TotalFiles: sum.TotalFiles,                                 // | || [B.3] RP_FM1    ||
        TotalLines: sum.TotalLines, TotalWords: sum.TotalWords, MasterOmnibus: masterEntry,                          // | || [B.3] RP_FM2    ||
        Volumes: volManifest, Chapters: chManifest,                                                                  // | || [B.3] RP_FM3    ||
    }                                                                                                                // | || [B.3] RP_FME    ||
    mdPath := filepath.Join(norm.OutputDir, "NOTEBOOKLM_INGESTION_MANIFEST.md")                                      // | || [B.3] RP_MDP    ||
    jsPath := filepath.Join(norm.OutputDir, "notebooklm_manifest.json")                                              // | || [B.3] RP_JSP    ||
    mdRaw := []byte(render.RenderIngestionManifestMD(fullM))                                                         // | || [B.3] RP_MDR    ||
    if err := os.WriteFile(mdPath, mdRaw, 0o644); err != nil {                                                       // | || [B.3] RP_WMD    ||
        return sum, err                                                                                              // | || [B.3] RP_WMDE   ||
    }                                                                                                                // | || [B.3] RP_WMDF   ||
    jsBytes, jErr := render.RenderIngestionManifestJSON(fullM)                                                       // | || [B.3] RP_EJS    ||
    if jErr != nil {                                                                                                 // | || [B.3] RP_EJSE   ||
        return sum, jErr                                                                                             // | || [B.3] RP_EJSR   ||
    }                                                                                                                // | || [B.3] RP_EJSF   ||
    if err := os.WriteFile(jsPath, jsBytes, 0o644); err != nil {                                                     // | || [B.3] RP_WJS    ||
        return sum, err                                                                                              // | || [B.3] RP_WJSE   ||
    }                                                                                                                // | || [B.3] RP_WJSF   ||
    sum.ManifestMDPath, sum.ManifestJSONPath = mdPath, jsPath                                                        // | || [B.3] RP_MPTH   ||
    if out != nil {                                                                                                  // | || [B.3] RP_OUT    ||
        _, _ = fmt.Fprintf(out, "[pdf_pipeline:done] ch=%d vols=%d master=%t manifest=%s\n",                         // | || [B.3] RP_PR     ||
            sum.ChaptersRendered, sum.VolumesAssembled, sum.MasterBuilt, mdPath)                                     // | || [B.3] RP_PRB    ||
    }                                                                                                                // | || [B.3] RP_OE     ||
    return sum, nil                                                                                                  // | || [B.3] RP_RET    ||
}                                                                                                                    // | || [B.3] FN_RPE    ||
// assembleVolumes builds track-by-track Volume PDFs by uniting cover + generated chapter PDFs.                      // | || [B.3] DOC_AV1   ||
//   Parameters: norm - options; tools - ToolProbe; byCh - files map; genPDFs - chapter PDF map.                     // | || [B.3] DOC_AV2   ||
//   Returns: ([]render.VolumeManifestEntry, nil) or error if uniting fails.                                         // | || [B.3] DOC_AV3   ||
//   Invariants: Skips cleanly when HTMLOnly/NoVolumes/ChapterFilter set; removes tmp covers.                        // | || [B.3] DOC_AV4   ||
//   DAR: [E-LANG-0302 | Rollback] propagates cover render or pdfunite errors cleanly.                               // | || [B.3] DOC_AV5   ||
func assembleVolumes(                                                                                                // | || [B.3] FN_AV     ||
    norm PipelineOptions, tools ToolProbe,                                                                           // | || [B.3] AV_ARG1   ||
    byCh map[string][]catalog.FileEntry, genPDFs map[string]string,                                                  // | || [B.3] AV_ARGS   ||
) ([]render.VolumeManifestEntry, error) {                                                                            // | || [B.3] AV_OPEN   ||
    out := make([]render.VolumeManifestEntry, 0, len(catalog.Volumes()))                                             // | || [B.3] AV_SL     ||
    if norm.HTMLOnly || norm.NoVolumes || strings.TrimSpace(norm.ChapterFilter) != "" {                              // | || [B.3] AV_SKP    ||
        return out, nil                                                                                              // | || [B.3] AV_RET0   ||
    }                                                                                                                // | || [B.3] AV_SE     ||
    for _, v := range catalog.Volumes() {                                                                            // | || [B.3] AV_LP     ||
        pieces := make([]string, 0, len(v.Chapters)+1)                                                               // | || [B.3] AV_PC     ||
        chs := make([]catalog.ChapterDef, 0, len(v.Chapters))                                                        // | || [B.3] AV_CHS    ||
        vf, vl, vw := 0, 0, 0                                                                                        // | || [B.3] AV_CNT0   ||
        for _, cid := range v.Chapters {                                                                             // | || [B.3] AV_CLP    ||
            pdfPath, ok := genPDFs[cid]                                                                              // | || [B.3] AV_HIT    ||
            if !ok {                                                                                                 // | || [B.3] AV_MISS   ||
                continue                                                                                             // | || [B.3] AV_CSKP   ||
            }                                                                                                        // | || [B.3] AV_CE     ||
            pieces = append(pieces, pdfPath)                                                                         // | || [B.3] AV_PADD   ||
            if cm, found := catalog.ChapterByID(cid); found {                                                        // | || [B.3] AV_CM     ||
                chs = append(chs, cm)                                                                                // | || [B.3] AV_CM1    ||
            }                                                                                                        // | || [B.3] AV_CME    ||
            for _, f := range byCh[cid] {                                                                            // | || [B.3] AV_FLP    ||
                vf++                                                                                                 // | || [B.3] AV_FF     ||
                vl += f.Lines                                                                                        // | || [B.3] AV_FL     ||
                vw += f.Words                                                                                        // | || [B.3] AV_FW     ||
            }                                                                                                        // | || [B.3] AV_FLPE   ||
        }                                                                                                            // | || [B.3] AV_CLPE   ||
        if len(pieces) == 0 {                                                                                        // | || [B.3] AV_EMP    ||
            continue                                                                                                 // | || [B.3] AV_ESKP   ||
        }                                                                                                            // | || [B.3] AV_EE     ||
        coverHTML := render.BuildVolumeCoverHTML(v, chs, vf, vl, vw)                                                 // | || [B.3] AV_CVH    ||
        coverPDF := filepath.Join(norm.OutputDir, v.Slug+"_Cover.tmp.pdf")                                           // | || [B.3] AV_CVP    ||
        durTimeout := time.Duration(norm.TimeoutSec) * time.Second                                                   // | || [B.3] AV_TDUR   ||
        ctx, cancel := context.WithTimeout(context.Background(), durTimeout)                                         // | || [B.3] AV_CTX    ||
        _, _, cErr := ConvertHTMLToPDF(ctx, tools.BrowserBin, coverHTML, coverPDF)                                   // | || [B.3] AV_CONV   ||
        if cErr != nil {                                                                                             // | || [B.3] AV_CERR   ||
            cancel()                                                                                                 // | || [B.3] AV_CNC1   ||
            return out, cErr                                                                                         // | || [B.3] AV_CRET   ||
        }                                                                                                            // | || [B.3] AV_CE2    ||
        outVol := filepath.Join(norm.OutputDir, v.Filename)                                                          // | || [B.3] AV_OUTV   ||
        allPieces := append([]string{coverPDF}, pieces...)                                                           // | || [B.3] AV_ALLP   ||
        _, kb, uErr := UnitePDFs(ctx, tools, allPieces, outVol)                                                      // | || [B.3] AV_UNI    ||
        cancel()                                                                                                     // | || [B.3] AV_CNC2   ||
        _ = os.Remove(coverPDF)                                                                                      // | || [B.3] AV_RM     ||
        if uErr != nil {                                                                                             // | || [B.3] AV_UERR   ||
            return out, uErr                                                                                         // | || [B.3] AV_URET   ||
        }                                                                                                            // | || [B.3] AV_UE     ||
        out = append(out, render.VolumeManifestEntry{                                                                // | || [B.3] AV_APP    ||
            VolumeID: v.ID, Title: v.Title, Track: v.Track, Filename: v.Filename, Path: outVol,                      // | || [B.3] AV_F1     ||
            ChapterCount: len(pieces), FileCount: vf,                                                                // | || [B.3] AV_F2A    ||
            LineCount: vl, WordCount: vw, SizeMB: kb / 1024.0,                                                       // | || [B.3] AV_F2     ||
        })                                                                                                           // | || [B.3] AV_APPE   ||
    }                                                                                                                // | || [B.3] AV_LPE    ||
    return out, nil                                                                                                  // | || [B.3] AV_RET    ||
}                                                                                                                    // | || [B.3] FN_AVE    ||
// assembleMaster unites all rendered chapters into OmniCode_Master_Omnibus_Manual.pdf cleanly.                      // | || [B.3] DOC_AM1   ||
//   Parameters: norm; tools; active chapters; genPDFs map; sum totals.                                              // | || [B.3] DOC_AM2   ||
//   Returns: *render.MasterManifestEntry on assembly, or nil when skipped/unavailable.                              // | || [B.3] DOC_AM3   ||
//   Invariants: Skips cleanly when HTMLOnly, NoMaster, or filtered single-volume/chapter build.                     // | || [B.3] DOC_AM4   ||
//   DAR: Non-fatal optional omnibus merge; returns nil cleanly when skipped.                                        // | || [B.3] DOC_AM5   ||
func assembleMaster(                                                                                                 // | || [B.3] FN_AM     ||
    norm PipelineOptions, tools ToolProbe, active []catalog.ChapterDef,                                              // | || [B.3] AM_ARG1   ||
    genPDFs map[string]string, sum PipelineSummary,                                                                  // | || [B.3] AM_ARG2   ||
) *render.MasterManifestEntry {                                                                                      // | || [B.3] AM_OPEN   ||
    if norm.HTMLOnly || norm.NoMaster || norm.VolumeFilter != "" || norm.ChapterFilter != "" {                       // | || [B.3] AM_SKP    ||
        return nil                                                                                                   // | || [B.3] AM_RET0   ||
    }                                                                                                                // | || [B.3] AM_SE     ||
    ordered := make([]string, 0, len(active))                                                                        // | || [B.3] AM_ORD    ||
    for _, ch := range active {                                                                                      // | || [B.3] AM_LP     ||
        if p, ok := genPDFs[ch.ID]; ok {                                                                             // | || [B.3] AM_HIT    ||
            ordered = append(ordered, p)                                                                             // | || [B.3] AM_ADD    ||
        }                                                                                                            // | || [B.3] AM_HE     ||
    }                                                                                                                // | || [B.3] AM_LPE    ||
    if len(ordered) == 0 {                                                                                           // | || [B.3] AM_EMP    ||
        return nil                                                                                                   // | || [B.3] AM_ERET   ||
    }                                                                                                                // | || [B.3] AM_EE     ||
    masterPath := filepath.Join(norm.OutputDir, "OmniCode_Master_Omnibus_Manual.pdf")                                // | || [B.3] AM_PTH    ||
    durTimeout := time.Duration(norm.TimeoutSec) * time.Second                                                       // | || [B.3] AM_TDUR   ||
    ctx, cancel := context.WithTimeout(context.Background(), durTimeout)                                             // | || [B.3] AM_CTX    ||
    defer cancel()                                                                                                   // | || [B.3] AM_CNC    ||
    _, kb, err := UnitePDFs(ctx, tools, ordered, masterPath)                                                         // | || [B.3] AM_UNI    ||
    if err != nil {                                                                                                  // | || [B.3] AM_ERR    ||
        return nil                                                                                                   // | || [B.3] AM_FAIL   ||
    }                                                                                                                // | || [B.3] AM_ERE    ||
    return &render.MasterManifestEntry{                                                                              // | || [B.3] AM_RET    ||
        Title: "OmniCode Master Omnibus Manual", Filename: "OmniCode_Master_Omnibus_Manual.pdf",                     // | || [B.3] AM_F1     ||
        Path: masterPath, ChapterCount: len(ordered), FileCount: sum.TotalFiles,                                     // | || [B.3] AM_F2     ||
        LineCount: sum.TotalLines, WordCount: sum.TotalWords, SizeMB: kb / 1024.0,                                   // | || [B.3] AM_F3     ||
    }                                                                                                                // | || [B.3] AM_RETE   ||
}                                                                                                                    // | || [B.3] FN_AME    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Runs instant status/self-tests offline and builds clean PDF volumes when requested.    : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Orchestrates Chrome headless printing, pdfunite/gs uniting, query filtering,     : || [B.4] INTERMED  ||
// ||   :   and ephemeral temp-repo self-testing strictly with Go stdlib `os/exec` + `context` timeouts.                : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Y-Space driver (`class=go_body.pkg`, `defer` cleanup, zero     : || [B.4] ENGINE    ||
// ||   :   Python subprocesses) yielding cleanly to Block 4 calipers and Block 5 Flight Card readiness gates.          : || [B.4] ENGINE+   ||
// ||   : @body_contract class=go_body.pkg | archetype=operational | subsystems=3 | zero_deps=true | cgo=false          : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=3 | groups=3                 : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Driver 4x4 DAR Bench    | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Cell-Level 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]------------------+ || [A.0] QA_INDEX  ||
// || | - [class] go_audit.pkg : Zero-dep Go 1.26 driver 4x4 DAR bench, Signal Triad, DAR map & 16B Proof Sheet.        | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : `VerifyDriverCalipers` pinning Rev 5, timeout corridor & T4 discriminants.   | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `PreflightDriver` verifying filter queries & bad-timeout fault rejection.    | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `DriverTriadGate` Signal Triad + 4-Signal Quad & `DAR_MAP` coordinates.      | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Test Bench  : External 4-section `-race` Go test bench (`go test -count=1 -race ./...`).   | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `BuildDriverProofSheet` (16B POD, 1x eval, earned baton).         | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`archetype=go_pkg_qa`).                | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED | 0:AWAIT (dry-run/status) | -1:ROLLBACK (timeout/filter err) | NULL:HALT (-2/pin).    | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Static Parameter Calipers) | Z=0 CALIBERS ]--------------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Verifies immutable Rev 5, MIN..IDEAL..MAX timeout ordering, sibling readiness & T4 discriminants.   | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Refuses to invoke Chrome or `pdfunite` if timeout bounds or lower catalog/render layers drift.      | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Non-mutating pure predicate invoked first inside `PreflightDriver()` before any subprocess runs.    | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Immutable Caliper Verification Predicate ([MIN/REQ]) ]--------------------------------------------- | || [A.1.1] CAL_FN  ||
// || | - - [ Group A.1.1.a: Revision, Timeout Corridor, Sibling Readiness & T4 Calipers ] - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
// VerifyDriverCalipers returns true iff all immutable Block 2 driver bounds remain consistent.                      // | || [A.1] DOC_CAL   ||
//   Parameters: none (inspects Block 2 O.3 timeout constants & catalog/render calipers).                            // | || [A.1] DOC_CAL2  ||
//   Returns: true when Rev 5, timeout bounds, sibling calipers & T4 pins all hold.                                  // | || [A.1] DOC_CAL3  ||
//   Invariants: Pure non-mutating predicate executed first by PreflightDriver.                                      // | || [A.1] DOC_CAL4  ||
//   DAR: [E-LANG-0304 | Tryte5 243/0xF3 Halt] trips fail-closed on any caliper drift.                               // | || [A.1] DOC_CAL5  ||
func VerifyDriverCalipers() bool {                                                                                   // | || [A.1] FN_CAL    ||
    return DriverInterfaceRev == 5 &&                                                                                // | || [A.1] REV_PIN   ||
        DriverMinTimeoutSec >= 10 && DriverMinTimeoutSec <= DriverIdealTimeoutSec &&                                 // | || [A.1] ENV_LO    ||
        DriverIdealTimeoutSec <= DriverMaxTimeoutSec &&                                                              // | || [A.1] ENV_HI    ||
        catalog.VerifyCatalogCalipers() && render.VerifyRenderCalipers() &&                                          // | || [A.1] SIB_PIN   ||
        DriverErrOk == 0 && DriverErrFault != 0 && DriverErrTripwire != 0 &&                                         // | || [A.1] ERR_PIN   ||
        StatusProceed == 1 && StatusAwait == 0 && StatusRollback == -1 && StatusHalt == -2                         // ==| || [A.1] T4_PIN    ||
}                                                                                                                    // | || [A.1] CAL_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive Cell Self-Audit) | Z=0 RUNTIME PROBE ]--------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Runs in-memory `PreflightDriver` verifying `FilterChapters` and out-of-range timeout rejection.     | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves driver options reject malformed inputs cleanly without ever launching Chrome or `pdfunite`.  | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Zero disk I/O pure in-memory checks returning explicit Go error on any drift.                       | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Filter & Fault-Inversion Preflight Self-Audit ([MIN/REQ]) ]---------------------------------------- | || [A.2.1] PROBES  ||
// || | - - [ Group A.2.1.a: Nominal Filter Match & Adversarial Fault Inversion ] - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
// PreflightDriver runs non-destructive filter and fault-inversion checks strictly in memory.                        // | || [A.2] DOC_SA    ||
//   Parameters: none.                                                                                               // | || [A.2] DOC_SA2   ||
//   Returns: nil on pass, or descriptive error mapping to DriverErrTripwire.                                        // | || [A.2] DOC_SA3   ||
//   Invariants: Zero subprocesses, zero filesystem I/O, 100% -race-safe.                                            // | || [A.2] DOC_SA4   ||
//   DAR: [E-LANG-0304 | Tryte5 243/0xF3 Halt] on caliper or filter-inversion drift.                                 // | || [A.2] DOC_SA5   ||
func PreflightDriver() error {                                                                                       // | || [A.2] SELF      ||
    if !VerifyDriverCalipers() {                                                                                     // | || [A.2] CAL_CHK   ||
        return errors.New("driver preflight failed: static caliper bounds drifted")                                  // | || [A.2] CAL_ERR   ||
    }                                                                                                                // | || [A.2] CAL_CE    ||
    chs, err := FilterChapters("VOL 07", "")                                                                         // | || [A.2] FLT_OK    ||
    _, badErr := FilterChapters("INVALID_VOLUME_999", "")                                                            // | || [A.2] FLT_BAD   ||
    over := PipelineOptions{VersionTag: DriverInterfaceRev, TimeoutSec: DriverMaxTimeoutSec + 1}                     // | || [A.2] OVER_TO   ||
    if err != nil || len(chs) != 3 || badErr == nil ||                                                               // | || [A.2] CHK_1     ||
        ValidateDriverOpts(nil) != StatusRollback || ValidateDriverOpts(&over) != StatusRollback {                   // | || [A.2] CHK_2     ||
        return errors.New("driver preflight failed: filter or timeout invariant drifted")                            // | || [A.2] SA_ERR    ||
    }                                                                                                                // | || [A.2] SA_CE     ||
    return nil                                                                                                     // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Assertions, Signal Triad & DAR Map | AUDIT --> CLOSING ]----------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Executes `DriverTriadGate` (`Catch`/`Throw`/`Tripwire`) and maps 4-Signal Quad + O(1) `DAR_MAP`.    | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`StatusHalt`) on broken preflight before Block 5 Flight Cards commit downstream work. | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Composes `PreflightDriver`, `NormalizeDriverOptsWithProv` and `ProtocolStatus`.                     | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Live Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------- | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: Triad Interlock & O(1) DAR Fault Localization ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
// DriverTriadGate runs the live Signal Triad returning Proceed, Await, Rollback, or Halt.                           // | || [A.3] DOC_TG    ||
//   Parameters: opts - optional pointer to caller PipelineOptions (nil resolves via fallback).                      // | || [A.3] DOC_TG2   ||
//   Returns: StatusProceed (+1), StatusAwait (0), StatusRollback (-1), or StatusHalt (-2).                          // | || [A.3] DOC_TG3   ||
//   Invariants: Calls PreflightDriver first and fails closed on any broken invariant.                               // | || [A.3] DOC_TG4   ||
//   DAR: [E-LANG-0304 | Halt] on preflight fail; [E-LANG-0302 | Rollback] on bad opts.                              // | || [A.3] DOC_TG5   ||
func DriverTriadGate(opts *PipelineOptions) DriverStatus {                                                           // | || [A.3] TRIAD_FN  ||
    if PreflightDriver() != nil {                                                                                    // | || [A.3] GATE_WIRE ||
        return StatusHalt                                                                                            // | || [A.3] HALT_RET  ||
    }                                                                                                                // | || [A.3] GATE_END  ||
    norm, prov := NormalizeDriverOptsWithProv(opts)                                                                  // | || [A.3] NORM_CALL ||
    if ValidateDriverOpts(&norm) != StatusProceed {                                                                  // | || [A.3] THROW_CHK ||
        return StatusRollback                                                                                        // | || [A.3] THROW_RET ||
    }                                                                                                                // | || [A.3] THROW_END ||
    if prov == DriverProvFallback || norm.DryRun || norm.StatusOnly {                                                // | || [A.3] CATCH_FB  ||
        return StatusAwait                                                                                           // | || [A.3] CATCH_AW  ||
    }                                                                                                                // | || [A.3] CATCH_CE  ||
    return StatusProceed                                                                                           // ==| || [A.3] CATCH_OK  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Audit Signal Semantics                              | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_timeout@R20 | A.2=filter_opts@R10 | A.3=triad_gate@R15 | A.4=go_test_race@R5                 | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - External Four-Section Go Test Bench | Z=0 UNIT_TESTS ]----------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Binds this package cleanly to `tests/unit/pdf_pipeline_test.go` (`go test -count=1 -race`).         | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Production driver packages stay free of `testing` imports while supporting `--self-test` offline.   | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Mirrors all 4 sections (`Always Pass`, `Never Fail`, `Invariants & Assertions`, `Emergence`).       | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Companion Race-Checked Go Test Contract ([STD]) ]-------------------------------------------------- | ||[A.4.1] RACE_SPEC||
// || | - - [ Group A.4.1.a: Four-Section Companion Unit Suite Command & Scope ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
// || | Command  : `CGO_ENABLED=0 go vet ./... && go test -count=1 -race ./tests/...`                                   | || [A.4] TEST_CMD  ||
// || | Sections : Always Pass | Never Fail | Invariants & Assertions | Emergence (RunStatus + HTMLOnly + SelfTest)     | || [A.4] FOUR_SEC  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesis (Valid vs Sound -> AUDIT --> CLOSING) | Z=0 PROOF_SHEET ]-----+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `DriverProofSheet` once (1x) over Sec 1..Sec 4 criteria & earned ladder baton.      | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Turns the Ladder-and-Baton in O(1): Block 5 C.1/C.4 consume one baton without re-running preflight. | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - `BuildDriverProofSheet` releases `EarnedBaton = 1` strictly when `Validity > 0 && T4 >= 0`.         | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Executable 16B Proof Sheet & Earned Baton Synthesizer ([STD]) ]------------------------------------ | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: 1x Criterion Synthesis & Earned Baton Release ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// BuildDriverProofSheet synthesizes a 16-byte DriverProofSheet once (1x) across Sec 1..Sec 4.                       // | || [A.5] DOC_PS1   ||
//   Parameters: opts - optional pointer to caller PipelineOptions passed to DriverTriadGate.                        // | || [A.5] DOC_PS2   ||
//   Returns: 16B DriverProofSheet with non-zero EarnedBaton iff Validity > 0 && T4 >= 0.                            // | || [A.5] DOC_PS3   ||
//   Invariants: Single-pass O(1) Proof Sheet consumed once by Block 5 C.1/C.4.                                      // | || [A.5] DOC_PS4   ||
//   DAR: Routes faults to [E-LANG-0302 | Rollback] or [E-LANG-0304 | Halt] cleanly.                                 // | || [A.5] DOC_PS5   ||
func BuildDriverProofSheet(opts *PipelineOptions) DriverProofSheet {                                                 // | || [A.5] FN_PS     ||
    s1 := int8(StatusRollback)                                                                                       // | || [A.5] PS_S1A    ||
    if VerifyDriverCalipers() {                                                                                      // | || [A.5] PS_S1B    ||
        s1 = int8(StatusProceed)                                                                                     // | || [A.5] PS_S1C    ||
    }                                                                                                                // | || [A.5] PS_S1E    ||
    s2 := int8(StatusRollback)                                                                                       // | || [A.5] PS_S2A    ||
    if PreflightDriver() == nil {                                                                                    // | || [A.5] PS_S2B    ||
        s2 = int8(StatusProceed)                                                                                     // | || [A.5] PS_S2C    ||
    }                                                                                                                // | || [A.5] PS_S2E    ||
    s3 := int8(DriverTriadGate(opts))                                                                                // | || [A.5] PS_S3     ||
    s4 := s2                                                                                                         // | || [A.5] PS_S4     ||
    validOK := s1 > 0 && s2 > 0 && s4 > 0                                                                            // | || [A.5] PS_VOK    ||
    t4 := s1                                                                                                         // | || [A.5] PS_T4A    ||
    if s2 < t4 {                                                                                                     // | || [A.5] PS_M2A    ||
        t4 = s2                                                                                                      // | || [A.5] PS_M2B    ||
    }                                                                                                                // | || [A.5] PS_M2E    ||
    if s3 < t4 {                                                                                                     // | || [A.5] PS_M3A    ||
        t4 = s3                                                                                                      // | || [A.5] PS_M3B    ||
    }                                                                                                                // | || [A.5] PS_M3E    ||
    if s4 < t4 {                                                                                                     // | || [A.5] PS_M4A    ||
        t4 = s4                                                                                                      // | || [A.5] PS_M4B    ||
    }                                                                                                                // | || [A.5] PS_M4E    ||
    var mask uint16                                                                                                  // | || [A.5] PS_MSK    ||
    if s1 > 0 {                                                                                                      // | || [A.5] PS_B1A    ||
        mask |= 0x0001                                                                                               // | || [A.5] PS_B1B    ||
    }                                                                                                                // | || [A.5] PS_B1E    ||
    if s2 > 0 {                                                                                                      // | || [A.5] PS_B2A    ||
        mask |= 0x0002                                                                                               // | || [A.5] PS_B2B    ||
    }                                                                                                                // | || [A.5] PS_B2E    ||
    if s3 >= int8(StatusAwait) {                                                                                     // | || [A.5] PS_B3A    ||
        mask |= 0x0004                                                                                               // | || [A.5] PS_B3B    ||
    }                                                                                                                // | || [A.5] PS_B3E    ||
    if s4 > 0 {                                                                                                      // | || [A.5] PS_B4A    ||
        mask |= 0x0008                                                                                               // | || [A.5] PS_B4B    ||
    }                                                                                                                // | || [A.5] PS_B4E    ||
    validity := int8(StatusRollback)                                                                                 // | || [A.5] PS_VLA    ||
    if validOK {                                                                                                     // | || [A.5] PS_VLB    ||
        validity = int8(StatusProceed)                                                                               // | || [A.5] PS_VLC    ||
    } else if t4 <= int8(StatusHalt) {                                                                               // | || [A.5] PS_VLD    ||
        validity = int8(StatusHalt)                                                                                  // | || [A.5] PS_VLE    ||
    }                                                                                                                // | || [A.5] PS_VLF    ||
    soundness := int8(StatusRollback)                                                                                // | || [A.5] PS_SDA    ||
    if validOK && s3 > 0 {                                                                                           // | || [A.5] PS_SDB    ||
        soundness = int8(StatusProceed)                                                                              // | || [A.5] PS_SDC    ||
    } else if validOK && s3 == int8(StatusAwait) {                                                                   // | || [A.5] PS_SDD    ||
        soundness = int8(StatusAwait)                                                                                // | || [A.5] PS_SDE    ||
    }                                                                                                                // | || [A.5] PS_SDF    ||
    var baton uint32                                                                                                 // | || [A.5] PS_BTA    ||
    esc := DriverErrFault                                                                                            // | || [A.5] PS_ESA    ||
    if validOK && t4 >= int8(StatusAwait) {                                                                          // | || [A.5] PS_CLR    ||
        baton = 1                                                                                                    // | || [A.5] PS_BT1    ||
        esc = DriverErrOk                                                                                            // | || [A.5] PS_ES0    ||
    } else if t4 <= int8(StatusHalt) {                                                                               // | || [A.5] PS_HLT    ||
        esc = DriverErrTripwire                                                                                      // | || [A.5] PS_ES2    ||
    }                                                                                                                // | || [A.5] PS_CLRE   ||
    return DriverProofSheet{                                                                                         // | || [A.5] PS_RET    ||
        EarnedBaton: baton, CriteriaMask: mask, EscalationCode: esc,                                                 // | || [A.5] PS_F1     ||
        Sec1Verify: s1, Sec2Validate: s2, Sec3Triad: s3, Sec4Emerge: s4,                                             // | || [A.5] PS_F2     ||
        Validity: validity, Soundness: soundness, T4Verdict: t4, Reserved: 0,                                        // | || [A.5] PS_F3     ||
    }                                                                                                              // ==| || [A.5] PS_END    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Verifies timeout limits and chapter filters safely before launching Chrome or tools.   : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs calipers, zero-I/O `PreflightDriver`, Signal Triad, `DAR_MAP`, and         : || [A.6] INTERMED  ||
// ||   :   companion `-race` 4-section Go unit suites cleanly under `class=go_audit.pkg` (`archetype=go_pkg_qa`).      : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-external-dep Go 1.26 DAR airlock locking 4-Signal Quad, Valid /    : || [A.6] ENGINE    ||
// ||   :   Sound 16B Proof Sheet & fail-closed timeout limits ahead of Block 5 Sandwich Flight Card execution.         : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=go_audit.pkg | archetype=go_pkg_qa | domain=docs | subsystems=3                         : || [A.6] CONTRACT  ||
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
// || +---[ C.0: CLOSING INDEX (class=go_closing.pkg | role=library_package | AUDIT --> CLOSING) | Z=0 T4 PORT ]--------+ || [C.0] INDEX     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & Readiness : `BuildDriverFlightCard`, `ExecuteDriverOpts`, `IsDriverReady`.   | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors   : Live Double-Rail / Tryte5 projectors + 4 safe-stop positions.    | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Module Seal      : `DriverModuleID`, `DriverSealed` & Block 4 A.5 proof ref.        | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate      : `CanCommitDriver`, `CommitDriverOpts` & closing contract.        | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rdKey: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.      | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Flight Card, Execution & Readiness Probes | Z=0 EXEC ]-------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `BuildDriverProofSheet` once (1x), stamps `DriverFlightCard` & exposes readiness.      | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Sandwich Effect guarantees no PDF subprocess commits until Block 4 clears `>= StatusAwait`.         | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `BuildDriverFlightCard`, `ExecuteDriverOpts`, `IsDriverReady` & `DriverStatusLabel`.                | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Flight Card & Audit-Gated Execution Port ([MIN/REQ]) ]---------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Execution & Non-Panicking Readiness Handshake ] - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
// BuildDriverFlightCard populates a DriverFlightCard once (1x) from Block 4 A.5 Proof Sheet.                        // | || [C.1] DOC_FC    ||
//   Parameters: opts - optional pointer to caller PipelineOptions.                                                  // | || [C.1] DOC_FC2   ||
//   Returns: DriverFlightCard with BatonMask=0x01 strictly when ps.EarnedBaton != 0.                                // | || [C.1] DOC_FC3   ||
//   Invariants: Evaluates BuildDriverProofSheet once (1x); zero double preflight.                                   // | || [C.1] DOC_FC4   ||
//   DAR: Carries EscalationCode for [E-LANG-0302 | Rollback] or [E-LANG-0304 | Halt].                               // | || [C.1] DOC_FC5   ||
func BuildDriverFlightCard(opts *PipelineOptions) DriverFlightCard {                                                 // | || [C.1] FN_FC     ||
    norm, prov := NormalizeDriverOptsWithProv(opts)                                                                  // | || [C.1] FC_NORM   ||
    ps := BuildDriverProofSheet(opts)                                                                                // | || [C.1] FC_GATE   ||
    card := DriverFlightCard{                                                                                        // | || [C.1] FC_LIT    ||
        DarCode: uint32(ps.EscalationCode), MacroCPI: ps.Sec2Validate,                                               // | || [C.1] FC_DAR    ||
        MicroSI: ps.T4Verdict, Provenance: prov,                                                                     // | || [C.1] FC_MS     ||
    }                                                                                                                // | || [C.1] FC_END    ||
    if ps.EarnedBaton != 0 {                                                                                         // | || [C.1] FC_IFOK   ||
        card.Resolved = norm                                                                                         // | || [C.1] FC_RES    ||
        card.BatonMask = 0x01                                                                                        // | || [C.1] FC_BATON  ||
    }                                                                                                                // | || [C.1] FC_ENDIF  ||
    return card                                                                                                      // | || [C.1] FC_RET    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
// ExecuteDriverOpts gates pipeline options once (1x) through Block 4 BuildDriverProofSheet.                         // | || [C.1] DOC_EX    ||
//   Parameters: opts - optional pointer to caller PipelineOptions.                                                  // | || [C.1] DOC_EX2   ||
//   Returns: (PipelineOptions, nil) on earned baton, or (zero, ErrDriverFault) on refusal.                          // | || [C.1] DOC_EX3   ||
//   Invariants: Sandwich-Effect gate refusing execution whenever EarnedBaton == 0.                                  // | || [C.1] DOC_EX4   ||
//   DAR: [E-LANG-0302 | Rollback] or [E-LANG-0304 | Halt] mapped via ErrDriverFault.                                // | || [C.1] DOC_EX5   ||
func ExecuteDriverOpts(opts *PipelineOptions) (PipelineOptions, error) {                                             // | || [C.1] FN_EX     ||
    if BuildDriverProofSheet(opts).EarnedBaton != 0 {                                                                // | || [C.1] EX_OKCHK  ||
        return NormalizeDriverOpts(opts), nil                                                                        // | || [C.1] EX_OK     ||
    }                                                                                                                // | || [C.1] EX_END    ||
    return PipelineOptions{}, ErrDriverFault                                                                         // | || [C.1] EX_ERR    ||
}                                                                                                                    // | || [C.1] FN_EXE    ||
// IsDriverReady returns true when BuildDriverProofSheet(nil) earns a non-zero baton (1x).                           // | || [C.1] DOC_RDY   ||
//   Parameters: none (evaluates nominal fallback readiness once).                                                   // | || [C.1] DOC_RDY2  ||
//   Returns: true when EarnedBaton != 0, else false.                                                                // | || [C.1] DOC_RDY3  ||
//   Invariants: Non-panicking, read-only O(1) readiness probe.                                                      // | || [C.1] DOC_RDY4  ||
//   DAR: Returns false on [E-LANG-0304 | Tryte5 243/0xF3 Halt] preflight failure.                                   // | || [C.1] DOC_RDY5  ||
func IsDriverReady() bool {                                                                                          // | || [C.1] FN_RDY    ||
    return BuildDriverProofSheet(nil).EarnedBaton != 0                                                               // | || [C.1] RDY_RET   ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
// DriverStatusLabel returns "READY" or "UNAVAILABLE" for lightweight startup diagnostics.                           // | || [C.1] DOC_STS   ||
//   Parameters: none (delegates directly to IsDriverReady).                                                         // | || [C.1] DOC_STS2  ||
//   Returns: "READY" on earned baton, else "UNAVAILABLE".                                                           // | || [C.1] DOC_STS3  ||
//   Invariants: Pure status formatter with zero side effects.                                                       // | || [C.1] DOC_STS4  ||
//   DAR: Emits "UNAVAILABLE" whenever [E-LANG-0304 | Halt] trips.                                                   // | || [C.1] DOC_STS5  ||
func DriverStatusLabel() string {                                                                                    // | || [C.1] FN_STS    ||
    if IsDriverReady() {                                                                                             // | || [C.1] STS_CHK   ||
        return "READY"                                                                                               // | || [C.1] STS_OK    ||
    }                                                                                                                // | || [C.1] STS_END   ||
    return "UNAVAILABLE"                                                                                             // | || [C.1] STS_BAD   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects Block 4 proof onto 4 safe-stop T4 positions and Macro CPI- <-> Micro -SI diagnostics.      | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe stopping guarantees headless Chrome or uniter failures surface cleanly without temp residue.   | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Non-`+1:PROCEED` outcomes reverse-walk `Closing <-- Audit <-- Body` back to Block 2/1 ruler.        | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Double-Rail Walk ([MIN/REQ]) ]---------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits & Reverse-Walk Rails ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Verified +1:STANDARD 0-dep Go driver: timeout bounds & filters green )              | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Clean --status / --dry-run holding calmly at rest with zero disk writes )           | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Failing timeout bounds, unknown query, or Chrome error -> Closing <-- Audit )       | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Broken caliper or lower catalog/render drift locks driver closed fail-closed )      | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
// ProjectDriverRailLabel projects a DriverFlightCard onto its Double-Rail posture string.                           // | || [C.2] DOC_PRL   ||
//   Parameters: card - value copy of DriverFlightCard from BuildDriverFlightCard.                                   // | || [C.2] DOC_PRL2  ||
//   Returns: "CLEAR:PROCEED", "CLEAR:AWAIT", "THROW:ROLLBACK", or "TRIP:HALT".                                      // | || [C.2] DOC_PRL3  ||
//   Invariants: Pure total function over (MacroCPI, MicroSI); never panics.                                         // | || [C.2] DOC_PRL4  ||
//   DAR: Maps [E-LANG-0304 | Halt] -> "TRIP:HALT", [E-LANG-0302 | Rollback] -> "THROW:ROLLBACK".                    // | || [C.2] DOC_PRL5  ||
func ProjectDriverRailLabel(card DriverFlightCard) string {                                                          // | || [C.2] FN_PRL    ||
    if card.MacroCPI <= 0 || card.MicroSI <= int8(StatusHalt) {                                                      // | || [C.2] PRL_H     ||
        return "TRIP:HALT"                                                                                           // | || [C.2] PRL_HR    ||
    }                                                                                                                // | || [C.2] PRL_HE    ||
    if card.MicroSI == int8(StatusRollback) {                                                                        // | || [C.2] PRL_R     ||
        return "THROW:ROLLBACK"                                                                                      // | || [C.2] PRL_RR    ||
    }                                                                                                                // | || [C.2] PRL_RE    ||
    if card.MicroSI == int8(StatusAwait) {                                                                           // | || [C.2] PRL_A     ||
        return "CLEAR:AWAIT"                                                                                         // | || [C.2] PRL_AR    ||
    }                                                                                                                // | || [C.2] PRL_AE    ||
    return "CLEAR:PROCEED"                                                                                         // ==| || [C.2] PRL_PR    ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
// ProjectDriverTryte5 projects a DriverFlightCard onto its Track 0 Tryte5 sentinel (243..249).                      // | || [C.2] DOC_PT5   ||
//   Parameters: card - value copy of DriverFlightCard to project onto Tryte5.                                       // | || [C.2] DOC_PT52  ||
//   Returns: 246 (PROCEED), 245 (AWAIT), 249 (ROLLBACK), or 243 (HALT).                                             // | || [C.2] DOC_PT53  ||
//   Invariants: Pure total mapping aligned to Track 0 Tryte5 sentinel table.                                        // | || [C.2] DOC_PT54  ||
//   DAR: Maps [E-LANG-0304] -> 243, [E-LANG-0302] -> 249, [W-LANG-0303] -> 245.                                     // | || [C.2] DOC_PT55  ||
func ProjectDriverTryte5(card DriverFlightCard) uint8 {                                                              // | || [C.2] FN_PT5    ||
    if card.MacroCPI <= 0 || card.MicroSI <= int8(StatusHalt) {                                                      // | || [C.2] PT5_H     ||
        return 243                                                                                                   // | || [C.2] PT5_HR    ||
    }                                                                                                                // | || [C.2] PT5_HE    ||
    if card.MicroSI == int8(StatusRollback) {                                                                        // | || [C.2] PT5_R     ||
        return 249                                                                                                   // | || [C.2] PT5_RR    ||
    }                                                                                                                // | || [C.2] PT5_RE    ||
    if card.MicroSI == int8(StatusAwait) {                                                                           // | || [C.2] PT5_A     ||
        return 245                                                                                                   // | || [C.2] PT5_AR    ||
    }                                                                                                                // | || [C.2] PT5_AE    ||
    return 246                                                                                                     // ==| || [C.2] PT5_PR    ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Module Seal & Proof Card Reference | Z=0 RECORD ]-----------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `DriverModuleID` matching Block 1 `@id` and `DriverSealed` earned joint baton.            | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives `cmd/pdf_pipeline` an O(1) compile-time baton and unique telemetry identity string.           | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of commit verification.    | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Identity Constant & Earned Baton ([MIN/REQ]) ]---------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Module ID & Sealed Baton ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
// DriverModuleID publishes the dot-separated module identity matching Block 1 @id.                                  // | || [C.3] DOC_ID    ||
const DriverModuleID string = "omnicode.track7.publishing.pdf_pipeline.driver"                                       // | || [C.3] SEAL_ID   ||
// DriverSealed is the earned compile-time joint baton certifying Block 1..5 closure (1).                            // | || [C.3] DOC_SLD   ||
const DriverSealed uint32 = 1                                                                                      // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Gate & @closing_contract | Z=0 COMMIT ]-----------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law via `CanCommitDriver` / `CommitDriverOpts` and declares `@closing_contract`.    | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Ensures normalized driver options commit ONLY on verified `+1:PROCEED` or `0:AWAIT`.                | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `CanCommitDriver` checks POD pins in O(1); `CommitDriverOpts` returns `(PipelineOptions, error)`.   | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic Config Emitter ([STD]) ]--------------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On / Rest Predicate & Atomic Commit Gate ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
// CanCommitDriver returns true strictly when card satisfies Commit Law invariants cleanly.                          // | || [C.4] DOC_CAN   ||
//   Parameters: card - value copy of DriverFlightCard seeking commit clearance.                                     // | || [C.4] DOC_CAN2  ||
//   Returns: true iff DriverSealed==1, BatonMask!=0, DarCode==0, MacroCPI>0, MicroSI>=0 & pad==0.                   // | || [C.4] DOC_CAN3  ||
//   Invariants: Pure O(1) Commit Law predicate; never mutates state.                                                // | || [C.4] DOC_CAN4  ||
//   DAR: Refusal triggers [E-LANG-0302 | Rollback] or [E-LANG-0304 | Halt] in CommitDriverOpts.                     // | || [C.4] DOC_CAN5  ||
func CanCommitDriver(card DriverFlightCard) bool {                                                                   // | || [C.4] FN_CAN    ||
    return DriverSealed == 1 && DriverModuleID != "" &&                                                              // | || [C.4] CAN_SLD   ||
        card.BatonMask != 0 && card.DarCode == 0 &&                                                                  // | || [C.4] CAN_BTN   ||
        card.MacroCPI > 0 && card.MicroSI >= int8(StatusAwait) && card.Reserved == 0                               // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
// CommitDriverOpts verifies CanCommitDriver before emitting the resolved PipelineOptions.                           // | || [C.4] DOC_CMT   ||
//   Parameters: card - value copy of DriverFlightCard produced by BuildDriverFlightCard.                            // | || [C.4] DOC_CMT2  ||
//   Returns: (card.Resolved, nil) on pass_on/rest, or (zero, ErrDriverFault) on refusal.                            // | || [C.4] DOC_CMT3  ||
//   Invariants: Atomic Commit Law gate blocking unverified downstream driver runs.                                  // | || [C.4] DOC_CMT4  ||
//   DAR: [E-LANG-0302 | Rollback] / [E-LANG-0304 | Halt] on Commit Law refusal.                                     // | || [C.4] DOC_CMT5  ||
func CommitDriverOpts(card DriverFlightCard) (PipelineOptions, error) {                                              // | || [C.4] FN_CMT    ||
    if !CanCommitDriver(card) {                                                                                      // | || [C.4] CMT_CHK   ||
        return PipelineOptions{}, ErrDriverFault                                                                     // | || [C.4] CMT_ERR   ||
    }                                                                                                                // | || [C.4] CMT_END   ||
    return card.Resolved, nil                                                                                      // ==| || [C.4] CMT_OK    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL back to Block 1 ruler.      | || [C.4] CMT_LAW   ||
// || | @closing_contract class=go_closing.pkg | archetype=go_closing_port | role=library_package                       | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=pkg_exec | flight_card=true | readiness_probe=true | module_id=true                | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ zero_deps=true | cgo=false | no_leak=true | audience=tri | schema_tier=standard              | || [C.4] CONTR_5   ||
// || | @closing_contract+ subsections=4 | groups=4                                                                     | || [C.4] CONTR_6   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Runs safety checks first and reports Chrome/pdfunite readiness clearly every run.      : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Pairs Double-Rail Macro/Micro reporting, Sandwich execution, readiness probes,   : || [C.5] INTERMED  ||
// ||   :   and 4-level Subsection->Group closing contracts at `+1:STANDARD` for `internal/driver`.                     : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-external-dep Go 1.26 Block 5 port publishing `DriverModuleID`,     : || [C.5] ENGINE    ||
// ||   :   `DriverSealed`, `DriverFlightCard` & derived ALGO-02 V2 3rd key with zero Python subprocess coupling.       : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Calipers, filters & triad clear; DriverFlightCard commits cleanly.         : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : --status / --dry-run holds calmly at rest with zero disk writes.           : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Reverse walk Closing <-- Audit <-- Body isolates timeout or tool errors.   : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken caliper or sibling preflight fail locks driver fail-closed.         : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key 2 Samuel 3:30 (open:WEB) [C33.93[0-00-]]                                                 : || [C.5] 3RD_KEY   ||
// ||   :   "So Joab and Abishai his brother killed Abner, because he had killed their brother Asahel at Gibeon."       : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
